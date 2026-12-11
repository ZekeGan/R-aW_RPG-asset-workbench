//! Writing to the game: apply selections and restore originals, with durable recovery.
//! Port of `src/main/core/operations.ts`.
//!
//! The protocol, in order:
//! 1. Check every target first: the game file must still hold the expected bytes
//!    (original or previously deployed). Any external change blocks the whole operation.
//! 2. Record the operation (`preparing`) and back up every before/after file.
//! 3. Mark `applying` (the durable intent), then replace files one by one, each through a
//!    temporary file and an atomic rename, re-checking the target right before.
//! 4. Commit the new deployment and `committed` in one transaction.
//!
//! If anything fails after step 2, recovery puts back the before-bytes, refusing to
//! overwrite a file that a third party changed meanwhile. A process killed mid-way leaves
//! an unfinished operation that blocks edits until [`Operations::recover`] succeeds.

use crate::catalog;
use crate::error::{Result, bail};
use crate::fs::{confined, sha256_hex, stable_read, write_new_verified};
use crate::model::ProjectStatus;
use crate::png::MAX_BYTES;
use crate::store::Store;
use crate::versions::Versions;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Operation statuses that need no recovery.
pub const SETTLED: [&str; 3] = ["committed", "recovered", "cancelled"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OperationKind {
    /// Deploy each asset's active selection.
    Apply,
    /// Put the fixed original back for the selected assets.
    Restore,
}

impl OperationKind {
    fn as_str(self) -> &'static str {
        match self {
            OperationKind::Apply => "apply",
            OperationKind::Restore => "restore",
        }
    }
}

/// One target file. Serialized exactly like the TypeScript object (same keys, same order),
/// so either implementation can recover an operation the other one started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OperationItem {
    pub asset_id: String,
    pub path: String,
    /// SHA-256 of the game file before the operation.
    pub before: String,
    /// SHA-256 the game file has after the operation.
    pub after: String,
    /// Deployed version before (`None` = original).
    pub previous: Option<String>,
    /// Deployed version after (`None` = original).
    pub next: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Operation {
    pub id: String,
    pub project_id: String,
    pub kind: String,
    pub status: String,
    pub items: Vec<OperationItem>,
    pub error: Option<String>,
}

/// Whether the project has an operation that is not settled (needs recovery).
pub fn has_unfinished(conn: &Connection, project_id: &str) -> Result<bool> {
    let n: i64 = conn.query_row(
        "SELECT count(*) FROM operations WHERE project_id=? AND status NOT IN (?,?,?)",
        [project_id, SETTLED[0], SETTLED[1], SETTLED[2]],
        |r| r.get(0),
    )?;
    Ok(n > 0)
}

/// Refuse edits while a deletion or an unfinished operation is pending.
///
/// TypeScript also checks an in-memory `busy` flag. In Rust the shell holds the core behind
/// one lock, so two writes can never interleave; the type system enforces that instead.
pub fn assert_editable(conn: &Connection, project_id: &str) -> Result<()> {
    match catalog::find_project(conn, project_id)?.map(|p| p.status) {
        Some(ProjectStatus::Deleting) => bail!("專案刪除未完成，請返回首頁重試刪除"),
        Some(ProjectStatus::Trashed) => bail!("專案在最近刪除裡，請先還原"),
        _ => {}
    }
    if has_unfinished(conn, project_id)? {
        bail!("專案有未完成操作，請先恢復");
    }
    Ok(())
}

type Fault<'a> = Box<dyn Fn(&str, i64) -> Result<()> + 'a>;

pub struct Operations<'a> {
    store: &'a Store,
    data_root: &'a Path,
    fault: Option<Fault<'a>>,
}

struct Staged {
    item: OperationItem,
    before: Vec<u8>,
    after: Vec<u8>,
}

impl<'a> Operations<'a> {
    pub fn new(store: &'a Store, data_root: &'a Path) -> Self {
        Operations {
            store,
            data_root,
            fault: None,
        }
    }

    /// Test hook: `fault(point, index)` runs at each checkpoint; `Err` simulates a failure
    /// there. Points: `prepared`, `intent`, `before-write`, `after-write`, `before-commit`,
    /// `recovery-write` (index -1 when not per file).
    #[doc(hidden)]
    pub fn with_fault(mut self, fault: impl Fn(&str, i64) -> Result<()> + 'a) -> Self {
        self.fault = Some(Box::new(fault));
        self
    }

    fn checkpoint(&self, point: &str, index: i64) -> Result<()> {
        self.fault.as_ref().map_or(Ok(()), |f| f(point, index))
    }

    fn conn(&self) -> &Connection {
        &self.store.conn
    }

    fn versions(&self) -> Versions<'_> {
        Versions::new(self.store, self.data_root)
    }

    fn managed(&self) -> Result<PathBuf> {
        Ok(fs::canonicalize(self.data_root)?)
    }

    /// Operations of a project, newest first.
    pub fn list(&self, project_id: &str) -> Result<Vec<Operation>> {
        let mut stmt = self.conn().prepare(
            "SELECT id,project_id,kind,status,items,error FROM operations WHERE project_id=? ORDER BY rowid DESC",
        )?;
        let rows = stmt.query_map([project_id], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get::<_, String>(4)?,
                r.get(5)?,
            ))
        })?;
        rows.map(|row| {
            let (id, project_id, kind, status, items, error) = row?;
            let items = serde_json::from_str(&items)
                .map_err(|e| crate::error::rule(format!("操作紀錄損壞：{e}")))?;
            Ok(Operation {
                id,
                project_id,
                kind,
                status,
                items,
                error,
            })
        })
        .collect()
    }

    fn find(&self, project_id: &str, id: &str) -> Result<Option<Operation>> {
        Ok(self.list(project_id)?.into_iter().find(|o| o.id == id))
    }

    /// Assets whose active selection differs from what is deployed.
    pub fn pending(&self, project_id: &str) -> Result<Vec<String>> {
        let versions = self.versions();
        let mut ids = vec![];
        for a in catalog::assets(self.conn(), project_id)?
            .into_iter()
            .filter(|a| a.error.is_none())
        {
            let s = versions.state(&a.id)?;
            if s.active != s.deployed {
                ids.push(a.id);
            }
        }
        Ok(ids)
    }

    fn update(&self, id: &str, status: &str, error: Option<&str>) -> Result<()> {
        self.conn().execute(
            "UPDATE operations SET status=?,error=? WHERE id=?",
            rusqlite::params![status, error, id],
        )?;
        Ok(())
    }

    /// Replace one game file atomically, only if it still holds `expected`.
    fn replace(&self, root: &Path, path: &str, expected: &str, bytes: &[u8]) -> Result<()> {
        let target = confined(root, path)?;
        if sha256_hex(&stable_read(&target, MAX_BYTES)?) != expected {
            bail!("偵測外部變更，禁止覆蓋");
        }
        let dir = target.parent().expect("a file has a parent");
        let temp = dir.join(format!(".rpg-tool-{}", crate::new_id()));
        let result = (|| -> Result<()> {
            write_new_verified(&temp, bytes, "備份寫入驗證失敗")?;
            let checked = confined(root, path)?;
            if sha256_hex(&stable_read(&checked, MAX_BYTES)?) != expected {
                bail!("寫入前偵測外部變更");
            }
            // On Windows `rename` replaces an existing file atomically (MoveFileEx).
            fs::rename(&temp, &checked)?;
            if sha256_hex(&stable_read(&confined(root, path)?, MAX_BYTES)?) != sha256_hex(bytes) {
                bail!("寫入後驗證失敗");
            }
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result
    }

    /// Apply pending selections (all of them, or only `selected` when it is not empty), or
    /// restore originals for `selected` assets.
    pub fn execute(
        &self,
        project_id: &str,
        kind: OperationKind,
        selected: &[String],
    ) -> Result<Operation> {
        assert_editable(self.conn(), project_id)?;
        let Some(project) = catalog::find_project(self.conn(), project_id)? else {
            bail!("專案不存在");
        };
        if kind == OperationKind::Apply && !project.status.is_complete() {
            bail!("第一次掃描沒有完成，請刪除專案後重新建立；目前無法套用到遊戲");
        }
        catalog::validate_game(self.conn(), project_id)?;
        let ids = match kind {
            OperationKind::Apply if selected.is_empty() => self.pending(project_id)?,
            OperationKind::Apply => {
                let pending = self.pending(project_id)?;
                if selected.iter().any(|id| !pending.contains(id)) {
                    bail!("選取的素材沒有待套用變更");
                }
                selected.to_vec()
            }
            OperationKind::Restore => selected.to_vec(),
        };
        let mut unique = ids.clone();
        unique.sort_unstable();
        unique.dedup();
        if ids.is_empty() || unique.len() != ids.len() {
            bail!("沒有可操作項目或選擇重複");
        }
        let root = PathBuf::from(&project.root);
        let versions = self.versions();
        let mut staged = vec![];
        for id in &ids {
            let a = versions.asset(id)?;
            if a.project_id != project_id {
                bail!("跨專案操作遭拒");
            }
            let state = versions.state(id)?;
            if kind == OperationKind::Restore && state.deployed.is_none() {
                bail!("素材沒有已部署替換");
            }
            versions.bytes(id, None)?;
            let previous = state.deployed.clone();
            let next = match kind {
                OperationKind::Apply => state.active.clone(),
                OperationKind::Restore => None,
            };
            let before = versions.game_bytes(id, previous.as_deref())?;
            let after = versions.game_bytes(id, next.as_deref())?;
            let current = stable_read(&confined(&root, &a.path)?, MAX_BYTES)?;
            if sha256_hex(&current) != sha256_hex(&before) {
                bail!("遊戲檔案已被外部修改：{}", a.path);
            }
            let item = OperationItem {
                asset_id: id.clone(),
                path: a.path.clone(),
                before: sha256_hex(&before),
                after: sha256_hex(&after),
                previous,
                next,
            };
            staged.push(Staged {
                item,
                before,
                after,
            });
        }
        let id = crate::new_id();
        let base = confined(&self.managed()?, &format!("projects/{project_id}"))?;
        fs::create_dir_all(base.join("operations"))?;
        let parent = confined(
            &self.managed()?,
            &format!("projects/{project_id}/operations"),
        )?;
        let dir = parent.join(&id);
        fs::create_dir(&dir)?;
        let op = Operation {
            id: id.clone(),
            project_id: project_id.to_string(),
            kind: kind.as_str().to_string(),
            status: "preparing".to_string(),
            items: staged.iter().map(|s| s.item.clone()).collect(),
            error: None,
        };
        self.conn().execute(
            "INSERT INTO operations VALUES(?,?,?,?,?,NULL)",
            rusqlite::params![
                id,
                project_id,
                op.kind,
                "preparing",
                serde_json::to_string(&op.items).expect("serializable")
            ],
        )?;
        let written = (|| -> Result<()> {
            for (i, s) in staged.iter().enumerate() {
                write_new_verified(
                    &dir.join(format!("{i}.before")),
                    &s.before,
                    "備份寫入驗證失敗",
                )?;
                write_new_verified(
                    &dir.join(format!("{i}.after")),
                    &s.after,
                    "備份寫入驗證失敗",
                )?;
            }
            self.update(&id, "prepared", None)?;
            self.checkpoint("prepared", -1)?;
            self.update(&id, "applying", None)?;
            self.checkpoint("intent", -1)?;
            for (i, s) in staged.iter().enumerate() {
                self.checkpoint("before-write", i as i64)?;
                self.replace(&root, &s.item.path, &s.item.before, &s.after)?;
                self.checkpoint("after-write", i as i64)?;
            }
            self.checkpoint("before-commit", -1)?;
            let tx = self.conn().unchecked_transaction()?;
            for s in &staged {
                tx.execute(
                    "INSERT OR IGNORE INTO selections(asset_id) VALUES(?)",
                    [&s.item.asset_id],
                )?;
                tx.execute(
                    "UPDATE selections SET deployed=? WHERE asset_id=?",
                    rusqlite::params![s.item.next, s.item.asset_id],
                )?;
            }
            tx.execute(
                "UPDATE operations SET status='committed',error=NULL WHERE id=?",
                [&id],
            )?;
            tx.commit()?;
            Ok(())
        })();
        if let Err(e) = written {
            if let Err(recovery) = self.recover_inner(&op) {
                self.update(&id, "recovery_failed", Some(&recovery.to_string()))?;
                bail!("操作失敗且恢復未完成：{recovery}");
            }
            return Err(e);
        }
        Ok(self.find(project_id, &id)?.expect("just committed"))
    }

    /// Recover an unfinished operation (after a failure or a crash).
    pub fn recover(&self, project_id: &str, id: &str) -> Result<Operation> {
        match catalog::find_project(self.conn(), project_id)?.map(|p| p.status) {
            Some(ProjectStatus::Deleting) => bail!("專案刪除未完成，禁止恢復；請返回首頁重試刪除"),
            Some(ProjectStatus::Trashed) => bail!("專案在最近刪除裡，請先還原"),
            _ => {}
        }
        let op = match self.find(project_id, id)? {
            Some(op) if !SETTLED.contains(&op.status.as_str()) => op,
            _ => bail!("操作無需恢復"),
        };
        if let Err(e) = self.recover_inner(&op) {
            self.update(id, "recovery_failed", Some(&e.to_string()))?;
            return Err(e);
        }
        Ok(self.find(project_id, id)?.expect("still recorded"))
    }

    fn recover_inner(&self, op: &Operation) -> Result<()> {
        let actual = self
            .find(&op.project_id, &op.id)?
            .expect("operation row exists");
        if matches!(actual.status.as_str(), "preparing" | "prepared") {
            // Nothing was written to the game yet.
            return self.update(&op.id, "cancelled", None);
        }
        let Some(project) = catalog::find_project(self.conn(), &op.project_id)? else {
            bail!("專案不存在");
        };
        catalog::validate_game(self.conn(), &op.project_id)?;
        self.update(&op.id, "recovering", None)?;
        let root = PathBuf::from(&project.root);
        // Validate every backup and target before the first recovery write.
        let mut restore = vec![];
        for (i, item) in op.items.iter().enumerate() {
            let backup = confined(
                &self.managed()?,
                &format!("projects/{}/operations/{}/{i}.before", op.project_id, op.id),
            )?;
            let b = stable_read(&backup, MAX_BYTES)?;
            if sha256_hex(&b) != item.before {
                bail!("操作前備份損壞");
            }
            let current = sha256_hex(&stable_read(&confined(&root, &item.path)?, MAX_BYTES)?);
            if current != item.before && current != item.after {
                bail!("恢復遭外部變更阻擋：{}", item.path);
            }
            restore.push(b);
        }
        for (i, item) in op.items.iter().enumerate() {
            let current = sha256_hex(&stable_read(&confined(&root, &item.path)?, MAX_BYTES)?);
            if current != item.before {
                self.replace(&root, &item.path, &item.after, &restore[i])?;
            }
            self.checkpoint("recovery-write", i as i64)?;
        }
        let tx = self.conn().unchecked_transaction()?;
        for item in &op.items {
            tx.execute(
                "INSERT OR IGNORE INTO selections(asset_id) VALUES(?)",
                [&item.asset_id],
            )?;
            tx.execute(
                "UPDATE selections SET deployed=? WHERE asset_id=?",
                rusqlite::params![item.previous, item.asset_id],
            )?;
        }
        tx.execute(
            "UPDATE operations SET status='recovered',error=NULL WHERE id=?",
            [&op.id],
        )?;
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Fixture;

    #[test]
    fn editable_only_without_deletion_or_unfinished_work() {
        let f = Fixture::new();
        let c = &f.store.conn;
        assert!(assert_editable(c, &f.project).is_ok());
        c.execute(
            "INSERT INTO operations VALUES('o',?,'apply','committed','[]',NULL)",
            [&f.project],
        )
        .unwrap();
        assert!(assert_editable(c, &f.project).is_ok());
        c.execute(
            "INSERT INTO operations VALUES('x',?,'apply','applying','[]',NULL)",
            [&f.project],
        )
        .unwrap();
        assert_eq!(
            assert_editable(c, &f.project).unwrap_err().to_string(),
            "專案有未完成操作，請先恢復"
        );
        c.execute("UPDATE projects SET status='deleting'", [])
            .unwrap();
        assert_eq!(
            assert_editable(c, &f.project).unwrap_err().to_string(),
            "專案刪除未完成，請返回首頁重試刪除"
        );
    }

    use crate::testing::{EDIT, PNG, Workspace, read};
    use crate::versions::ImportItem;
    use std::path::PathBuf;

    /// A scanned project with an imported (active, not deployed) version for each asset.
    fn staged() -> (Workspace, String, PathBuf, Vec<String>) {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        let assets = w.assets(&p);
        let items: Vec<ImportItem> = assets
            .iter()
            .map(|a| ImportItem {
                asset_id: a.id.clone(),
                bytes: EDIT.to_vec(),
                name: "e.png".into(),
                accepted: true,
                large_accepted: false,
            })
            .collect();
        w.versions().import_batch(&items).unwrap();
        let paths = assets.iter().map(|a| a.path.clone()).collect();
        (w, p, g, paths)
    }

    #[test]
    fn applies_and_restores() {
        let (w, p, g, paths) = staged();
        let ops = w.operations();
        let op = ops.execute(&p, OperationKind::Apply, &[]).unwrap();
        assert_eq!((op.status.as_str(), op.items.len()), ("committed", 2));
        for path in &paths {
            assert_eq!(read(&g.join(path)), EDIT);
        }
        assert!(ops.pending(&p).unwrap().is_empty());
        assert_eq!(
            ops.execute(&p, OperationKind::Apply, &[])
                .unwrap_err()
                .to_string(),
            "沒有可操作項目或選擇重複"
        );
        let first = op.items[0].asset_id.clone();
        ops.execute(&p, OperationKind::Restore, std::slice::from_ref(&first))
            .unwrap();
        assert_eq!(read(&g.join(&op.items[0].path)), PNG);
        assert_eq!(read(&g.join(&op.items[1].path)), EDIT);
        assert_eq!(w.versions().state(&first).unwrap().deployed, None);
        assert_eq!(
            ops.execute(&p, OperationKind::Restore, &[first])
                .unwrap_err()
                .to_string(),
            "素材沒有已部署替換"
        );
    }

    #[test]
    fn applies_only_the_selected_pending_assets() {
        let (w, p, g, paths) = staged();
        let ops = w.operations();
        let pending = ops.pending(&p).unwrap();
        let first = pending[0].clone();
        let first_path = w.versions().asset(&first).unwrap().path;
        let op = ops
            .execute(&p, OperationKind::Apply, std::slice::from_ref(&first))
            .unwrap();
        assert_eq!((op.status.as_str(), op.items.len()), ("committed", 1));
        for path in &paths {
            assert_eq!(
                read(&g.join(path)),
                if *path == first_path { EDIT } else { PNG }
            );
        }
        assert_eq!(ops.pending(&p).unwrap(), vec![pending[1].clone()]);
        // Already applied, so no longer pending: refused before anything is written.
        let err = ops
            .execute(&p, OperationKind::Apply, &[first, pending[1].clone()])
            .unwrap_err();
        assert_eq!(err.to_string(), "選取的素材沒有待套用變更");
        assert_eq!(ops.list(&p).unwrap().len(), 1);
    }

    #[test]
    fn external_change_blocks_before_any_write() {
        let (w, p, g, paths) = staged();
        fs::write(g.join(&paths[1]), "external").unwrap();
        let err = w
            .operations()
            .execute(&p, OperationKind::Apply, &[])
            .unwrap_err();
        assert!(err.to_string().starts_with("遊戲檔案已被外部修改："));
        assert_eq!(read(&g.join(&paths[0])), PNG);
        assert_eq!(read(&g.join(&paths[1])), b"external");
        assert!(w.operations().list(&p).unwrap().is_empty());
    }

    #[test]
    fn failure_before_commit_rolls_every_file_back() {
        let (w, p, g, paths) = staged();
        let ops = w.operations().with_fault(|at, _| {
            if at == "before-commit" {
                crate::error::bail!("模擬失敗")
            } else {
                Ok(())
            }
        });
        assert_eq!(
            ops.execute(&p, OperationKind::Apply, &[])
                .unwrap_err()
                .to_string(),
            "模擬失敗"
        );
        for path in &paths {
            assert_eq!(read(&g.join(path)), PNG);
        }
        assert_eq!(ops.list(&p).unwrap()[0].status, "recovered");
        assert_eq!(ops.pending(&p).unwrap().len(), 2);
        assert_editable(&w.store.conn, &p).unwrap();
    }

    #[test]
    fn recovery_refuses_third_party_changes_until_resolved() {
        let (w, p, g, paths) = staged();
        let intruded = g.join(&paths[0]);
        let ops = w.operations().with_fault(|at, i| {
            if at == "after-write" && i == 0 {
                fs::write(&intruded, "intruder").unwrap();
                crate::error::bail!("模擬失敗");
            }
            Ok(())
        });
        let err = ops
            .execute(&p, OperationKind::Apply, &[])
            .unwrap_err()
            .to_string();
        assert!(
            err.starts_with("操作失敗且恢復未完成：恢復遭外部變更阻擋："),
            "{err}"
        );
        assert_eq!(read(&intruded), b"intruder");
        let op = ops.list(&p).unwrap().remove(0);
        assert_eq!(op.status, "recovery_failed");
        assert!(assert_editable(&w.store.conn, &p).is_err());
        fs::write(&intruded, EDIT).unwrap();
        let ops = w.operations();
        assert_eq!(ops.recover(&p, &op.id).unwrap().status, "recovered");
        assert_eq!(read(&intruded), PNG);
        assert_eq!(
            ops.recover(&p, &op.id).unwrap_err().to_string(),
            "操作無需恢復"
        );
    }

    /// Child half of the crash test: runs only when the parent sets the variables, then
    /// exits the process at the chosen checkpoint, like a power cut.
    #[test]
    fn crash_child() {
        let (Ok(root), Ok(project), Ok(point)) = (
            std::env::var("RAW_CRASH_ROOT"),
            std::env::var("RAW_CRASH_PROJECT"),
            std::env::var("RAW_CRASH_POINT"),
        ) else {
            return;
        };
        let w = Workspace::open(root.into());
        let (name, index) = point.split_once(':').unwrap();
        let index: i64 = index.parse().unwrap();
        let ops = w.operations().with_fault(move |at, i| {
            if at == name && i == index {
                std::process::exit(77);
            }
            Ok(())
        });
        ops.execute(&project, OperationKind::Apply, &[]).unwrap();
        unreachable!("the fault point exits the process");
    }

    #[test]
    fn recovers_after_the_process_dies_mid_operation() {
        for point in ["intent:-1", "after-write:0", "before-commit:-1"] {
            let (w, p, g, paths) = staged();
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "operations::tests::crash_child",
                    "--test-threads=1",
                ])
                .env("RAW_CRASH_ROOT", &w.dir.0)
                .env("RAW_CRASH_PROJECT", &p)
                .env("RAW_CRASH_POINT", point)
                .output()
                .unwrap()
                .status;
            assert_eq!(status.code(), Some(77), "{point}");
            assert!(has_unfinished(&w.store.conn, &p).unwrap(), "{point}");
            assert!(assert_editable(&w.store.conn, &p).is_err());
            let ops = w.operations();
            let op = ops.list(&p).unwrap().remove(0);
            assert_eq!(op.status, "applying", "{point}");
            assert_eq!(ops.recover(&p, &op.id).unwrap().status, "recovered");
            for path in &paths {
                assert_eq!(read(&g.join(path)), PNG, "{point}");
            }
            assert_eq!(ops.pending(&p).unwrap().len(), 2);
            ops.execute(&p, OperationKind::Apply, &[]).unwrap();
            assert_eq!(read(&g.join(&paths[1])), EDIT);
        }
    }
}
