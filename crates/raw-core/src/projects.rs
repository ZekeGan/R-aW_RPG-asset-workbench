//! Project name, cover, "Recently deleted" and permanent deletion. Port of
//! `src/main/core/projects.ts`; the trash is new in 0.7.14.
//!
//! Deletion only cleans data the tool manages (`<data>/projects/<id>` and its rows); the game
//! folder is never traversed, and the game keeps whatever state it is in.

use crate::catalog;
use crate::error::{Error, Result, bail};
use crate::fs::{confined, overlaps, write_new};
use crate::model::{Project, ProjectStatus, js_len, js_trim};
use crate::operations;
use crate::png::validate_png;
use crate::store::{Store, enable_trash, has_table};
use crate::time::iso_from_millis;
use rusqlite::OptionalExtension;
use serde::Serialize;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const COVER_NAME: &str = "專案封面.png";

/// How long a project stays in "Recently deleted" (user decision 2026-12-11: 30 days).
pub const TRASH_DAYS: i64 = 30;
const TRASH_MILLIS: i64 = TRASH_DAYS * 86_400_000;

/// A project in "Recently deleted" (`TrashedProject` in contracts.ts).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TrashedProject {
    pub id: String,
    pub name: String,
    pub root: String,
    /// When it was moved there, and when it will be purged (ISO strings).
    pub deleted: String,
    pub purge: String,
    /// Size of the tool data it still holds.
    pub bytes: u64,
}

fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// Total size of the files under `path` (links are not followed).
fn size_of(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.is_dir() {
        fs::read_dir(path).map_or(0, |entries| {
            entries.flatten().map(|e| size_of(&e.path())).sum()
        })
    } else if meta.is_file() {
        meta.len()
    } else {
        0
    }
}

/// How [`Projects::save`] treats the cover. TypeScript encodes this as
/// `undefined` / `null` / `Buffer`; an enum makes each case explicit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoverChange {
    /// Keep the current custom cover, if any.
    Keep,
    /// Drop the custom cover and fall back to an asset.
    Reset,
    /// Use these PNG bytes as the new custom cover.
    Set(Vec<u8>),
}

/// Where the cover shown on the home page comes from. The shell renders the thumbnail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoverSource {
    /// A validated custom cover image.
    Custom(Vec<u8>),
    /// The original of this asset (title screen first, then pictures, then any).
    Asset(String),
}

/// Checkpoints in [`Projects::remove`] where tests inject failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteStage {
    Files,
    Metadata,
}

type Fault<'a> = Box<dyn Fn(DeleteStage) -> Result<()> + 'a>;

pub struct Projects<'a> {
    store: &'a Store,
    data_root: PathBuf,
    fault: Option<Fault<'a>>,
}

fn uuid_like(id: &str) -> bool {
    id.len() == 36
        && id
            .bytes()
            .all(|b| matches!(b, b'a'..=b'f' | b'0'..=b'9' | b'-'))
}

/// Refuse to delete anything reached through a link or junction.
fn assert_no_links(path: &Path) -> Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() {
        bail!("清理範圍包含連結或接合點，禁止刪除");
    }
    if meta.is_dir() {
        for entry in fs::read_dir(path)? {
            assert_no_links(&entry?.path())?;
        }
    }
    Ok(())
}

impl<'a> Projects<'a> {
    pub fn new(store: &'a Store, data_root: impl Into<PathBuf>) -> Self {
        Projects {
            store,
            data_root: data_root.into(),
            fault: None,
        }
    }

    /// Test hook: run `fault` at each [`DeleteStage`]; an `Err` aborts the deletion there.
    #[cfg(test)]
    pub(crate) fn with_fault(mut self, fault: impl Fn(DeleteStage) -> Result<()> + 'a) -> Self {
        self.fault = Some(Box::new(fault));
        self
    }

    fn checkpoint(&self, stage: DeleteStage) -> Result<()> {
        match &self.fault {
            Some(f) => f(stage),
            None => Ok(()),
        }
    }

    fn project(&self, id: &str) -> Result<Project> {
        match catalog::find_project(&self.store.conn, id)? {
            Some(p) if uuid_like(id) => Ok(p),
            _ => bail!("專案不存在"),
        }
    }

    fn managed_root(&self) -> Result<PathBuf> {
        Ok(fs::canonicalize(&self.data_root)?)
    }

    fn cover_file(&self, id: &str) -> Result<Option<String>> {
        Ok(self
            .store
            .conn
            .query_row(
                "SELECT cover FROM project_profiles WHERE project_id=?",
                [id],
                |r| r.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten())
    }

    /// The project's cover: the custom image if one is saved, otherwise a representative asset.
    pub fn cover(&self, id: &str) -> Result<Option<CoverSource>> {
        self.project(id)?;
        if let Some(file) = self.cover_file(id)? {
            let path = confined(&self.managed_root()?, &format!("projects/{id}/{file}"))?;
            let bytes = fs::read(path)?;
            validate_png(&bytes, COVER_NAME, false)?;
            return Ok(Some(CoverSource::Custom(bytes)));
        }
        let assets: Vec<_> = catalog::assets(&self.store.conn, id)?
            .into_iter()
            .filter(|a| a.error.is_none())
            .collect();
        let pick = assets
            .iter()
            .find(|a| a.path.starts_with("img/titles1/"))
            .or_else(|| assets.iter().find(|a| a.path.starts_with("img/pictures/")))
            .or(assets.first());
        Ok(pick.map(|a| CoverSource::Asset(a.id.clone())))
    }

    /// Rename the project and change its cover in one transaction.
    pub fn save(&self, id: &str, name: &str, cover: CoverChange) -> Result<Project> {
        self.project(id)?;
        operations::assert_editable(&self.store.conn, id)?;
        let name = js_trim(name);
        if name.is_empty() || js_len(name) > 80 {
            bail!("專案名稱需為 1–80 字");
        }
        let old = self.cover_file(id)?;
        let mut created: Option<PathBuf> = None;
        // Run the fallible part in a closure so one place can clean up a new cover file.
        let result = (|| -> Result<Option<String>> {
            let file = match &cover {
                CoverChange::Keep => old.clone(),
                CoverChange::Reset => None,
                CoverChange::Set(bytes) => {
                    let checked = validate_png(bytes, COVER_NAME, false)?;
                    let dir = confined(&self.managed_root()?, &format!("projects/{id}"))?;
                    let file = format!("cover-{}.png", crate::new_id());
                    let path = dir.join(&file);
                    write_new(&path, bytes)?;
                    created = Some(path.clone());
                    if validate_png(&fs::read(&path)?, &file, false)?.sha256 != checked.sha256 {
                        bail!("封面保存驗證失敗");
                    }
                    Some(file)
                }
            };
            let tx = self.store.conn.unchecked_transaction()?;
            tx.execute("UPDATE projects SET name=? WHERE id=?", [name, id])?;
            tx.execute(
                "INSERT INTO project_profiles VALUES(?,?) ON CONFLICT(project_id) DO UPDATE SET cover=excluded.cover",
                rusqlite::params![id, file],
            )?;
            tx.commit()?;
            Ok(file)
        })();
        let file = match result {
            Ok(file) => file,
            Err(e) => {
                if let Some(path) = created {
                    let _ = fs::remove_file(path);
                }
                return Err(e);
            }
        };
        // An unreachable obsolete cover stays owned by the project and goes with its deletion.
        // Rust 2024 `let` chains: both patterns must match for the body to run.
        if let Some(old) = old.filter(|o| Some(o) != file.as_ref())
            && let Ok(path) = confined(&self.managed_root()?, &format!("projects/{id}/{old}"))
        {
            let _ = fs::remove_file(path);
        }
        self.project(id)
    }

    /// Move a project to "Recently deleted". Nothing is removed and the game is untouched;
    /// the project becomes read-only until [`Projects::restore`] or [`Projects::remove`].
    pub fn trash(&self, id: &str) -> Result<()> {
        let project = self.project(id)?;
        if matches!(
            project.status,
            ProjectStatus::Deleting | ProjectStatus::Trashed
        ) {
            bail!("專案已在刪除中");
        }
        let tx = self.store.conn.unchecked_transaction()?;
        enable_trash(&tx)?;
        tx.execute(
            "INSERT INTO project_trash(project_id,deleted,status) VALUES(?,?,?)",
            rusqlite::params![id, now_millis(), project.status],
        )?;
        tx.execute(
            "UPDATE projects SET status=? WHERE id=?",
            rusqlite::params![ProjectStatus::Trashed, id],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Bring a project back from "Recently deleted" with the status it had.
    pub fn restore(&self, id: &str) -> Result<Project> {
        self.project(id)?;
        if !has_table(&self.store.conn, "project_trash")? {
            bail!("專案不在最近刪除裡");
        }
        let status: Option<ProjectStatus> = self
            .store
            .conn
            .query_row(
                "SELECT status FROM project_trash WHERE project_id=?",
                [id],
                |r| r.get(0),
            )
            .optional()?;
        let Some(status) = status else {
            bail!("專案不在最近刪除裡")
        };
        let tx = self.store.conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE projects SET status=? WHERE id=?",
            rusqlite::params![status, id],
        )?;
        tx.execute("DELETE FROM project_trash WHERE project_id=?", [id])?;
        tx.commit()?;
        catalog::project(&self.store.conn, id)
    }

    /// Projects in "Recently deleted", newest first, with their size on disk.
    pub fn trashed(&self) -> Result<Vec<TrashedProject>> {
        if !has_table(&self.store.conn, "project_trash")? {
            return Ok(vec![]);
        }
        let mut stmt = self.store.conn.prepare(
            "SELECT p.id, p.name, p.root, t.deleted FROM project_trash t JOIN projects p ON p.id=t.project_id
             WHERE p.status=? ORDER BY t.deleted DESC",
        )?;
        let rows: Vec<(String, String, String, i64)> = stmt
            .query_map([ProjectStatus::Trashed], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })?
            .collect::<rusqlite::Result<_>>()?;
        let root = self.managed_root()?;
        Ok(rows
            .into_iter()
            .map(|(id, name, game, deleted)| {
                let bytes = confined(&root, &format!("projects/{id}"))
                    .map(|p| size_of(&p))
                    .unwrap_or(0);
                TrashedProject {
                    id,
                    name,
                    root: game,
                    deleted: iso_from_millis(deleted),
                    purge: iso_from_millis(deleted + TRASH_MILLIS),
                    bytes,
                }
            })
            .collect())
    }

    /// Permanently delete projects that have been in "Recently deleted" for 30 days. Run at
    /// startup; one that fails is left for the next start. Returns the ids removed.
    pub fn purge_expired(&self) -> Vec<String> {
        self.purge_older_than(now_millis() - TRASH_MILLIS)
    }

    fn purge_older_than(&self, cutoff: i64) -> Vec<String> {
        let due: Vec<String> = self
            .store
            .conn
            .prepare("SELECT project_id FROM project_trash WHERE deleted <= ?")
            .and_then(|mut s| s.query_map([cutoff], |r| r.get(0))?.collect())
            .unwrap_or_default();
        due.into_iter()
            .filter(|id| self.remove(id, true, true).is_ok())
            .collect()
    }

    /// Permanently delete the project's managed files and records.
    ///
    /// Intent is recorded first (`status = deleting`), so a failure part-way can be retried
    /// after a restart, while edits stay blocked.
    pub fn remove(&self, id: &str, confirmed: bool, abandon_recovery: bool) -> Result<()> {
        self.project(id)?;
        if !confirmed {
            bail!("請確認永久刪除與失去還原能力");
        }
        if operations::has_unfinished(&self.store.conn, id)? && !abandon_recovery {
            bail!("此專案有未完成恢復，必須明確確認放棄恢復");
        }
        let root = self.managed_root()?;
        let rel = format!("projects/{id}");
        let target = match confined(&root, &rel) {
            Ok(path) => Some(path),
            Err(Error::Io(e)) if e.kind() == ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        if let Some(target) = &target {
            assert_no_links(target)?;
            for p in catalog::projects(&self.store.conn)? {
                let game = fs::canonicalize(&p.root).or_else(|_| std::path::absolute(&p.root))?;
                if overlaps(target, &game) {
                    bail!("清理範圍與遊戲位置重疊，禁止刪除");
                }
            }
        }
        self.store.conn.execute(
            "UPDATE projects SET status=? WHERE id=?",
            rusqlite::params![ProjectStatus::Deleting, id],
        )?;
        self.checkpoint(DeleteStage::Files)?;
        if target.is_some() {
            match confined(&root, &rel) {
                Ok(path) => fs::remove_dir_all(path)?,
                Err(Error::Io(e)) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
        }
        self.checkpoint(DeleteStage::Metadata)?;
        let tx = self.store.conn.unchecked_transaction()?;
        for table in [
            "version_deletions",
            "selections",
            "versions",
            "group_members",
        ] {
            tx.execute(
                &format!("DELETE FROM {table} WHERE asset_id IN (SELECT id FROM assets WHERE project_id=?)"),
                [id],
            )?;
        }
        let trash = has_table(&tx, "project_trash")?;
        for table in [
            "groups",
            "operations",
            "project_profiles",
            "project_codecs",
            "project_trash",
        ] {
            if table == "project_trash" && !trash {
                continue;
            }
            tx.execute(&format!("DELETE FROM {table} WHERE project_id=?"), [id])?;
        }
        tx.execute("DELETE FROM projects WHERE id=?", [id])?;
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::groups::{GroupAction, Groups};
    use crate::testing::{Fixture, PNG, PNG_B, read};

    #[test]
    fn saves_name_and_cover_atomically_and_resets() {
        let f = Fixture::new();
        let p = Projects::new(&f.store, &f.data);
        p.save(&f.project, " 新名稱 ", CoverChange::Set(PNG_B.to_vec()))
            .unwrap();
        assert_eq!(
            catalog::project(&f.store.conn, &f.project).unwrap().name,
            "新名稱"
        );
        assert_eq!(
            Projects::new(&f.store, &f.data).cover(&f.project).unwrap(),
            Some(CoverSource::Custom(PNG_B.to_vec()))
        );

        // An invalid cover changes nothing, not even the name, and leaves no stray file.
        let files = || {
            fs::read_dir(f.data.join("projects").join(&f.project))
                .unwrap()
                .count()
        };
        let before = files();
        assert!(
            p.save(&f.project, "不應保存", CoverChange::Set(b"bad".to_vec()))
                .is_err()
        );
        assert_eq!(
            catalog::project(&f.store.conn, &f.project).unwrap().name,
            "新名稱"
        );
        assert_eq!(files(), before);

        p.save(&f.project, "保留封面", CoverChange::Keep).unwrap();
        assert_eq!(
            p.cover(&f.project).unwrap(),
            Some(CoverSource::Custom(PNG_B.to_vec()))
        );
        p.save(&f.project, "預設", CoverChange::Reset).unwrap();
        assert_eq!(
            p.cover(&f.project).unwrap(),
            Some(CoverSource::Asset(f.assets[0].clone()))
        );
        // The replaced custom cover file was removed.
        assert_eq!(files(), before - 1);
        assert_eq!(read(&f.game.join("img/pictures/a.png")), PNG);
        for bad in ["", "   ", &"x".repeat(81)] {
            assert_eq!(
                p.save(&f.project, bad, CoverChange::Keep)
                    .unwrap_err()
                    .to_string(),
                "專案名稱需為 1–80 字"
            );
        }
    }

    #[test]
    fn trash_keeps_everything_blocks_edits_and_restores() {
        let f = Fixture::new();
        let p = Projects::new(&f.store, &f.data);
        let before = catalog::project(&f.store.conn, &f.project).unwrap().status;
        assert!(
            p.trashed().unwrap().is_empty(),
            "a version 1 file has no trash yet"
        );
        p.trash(&f.project).unwrap();
        assert_eq!(
            f.store.user_version().unwrap(),
            2,
            "first use upgrades the file"
        );
        assert_eq!(
            catalog::project(&f.store.conn, &f.project).unwrap().status,
            ProjectStatus::Trashed
        );
        let listed = p.trashed().unwrap();
        assert_eq!(listed.len(), 1);
        assert!(listed[0].bytes > 0, "the originals are still there");
        assert!(listed[0].purge > listed[0].deleted);
        assert!(f.data.join("projects").join(&f.project).exists());
        assert_eq!(read(&f.game.join("img/pictures/a.png")), PNG);
        assert!(
            operations::assert_editable(&f.store.conn, &f.project)
                .unwrap_err()
                .to_string()
                .contains("最近刪除")
        );
        assert!(p.trash(&f.project).is_err());

        let back = p.restore(&f.project).unwrap();
        assert_eq!(back.status, before);
        assert!(p.trashed().unwrap().is_empty());
        operations::assert_editable(&f.store.conn, &f.project).unwrap();
        assert!(p.restore(&f.project).is_err());
    }

    #[test]
    fn purges_only_projects_past_thirty_days() {
        let f = Fixture::new();
        let (other, _, _) = f.add_project("other");
        let p = Projects::new(&f.store, &f.data);
        p.trash(&f.project).unwrap();
        p.trash(&other).unwrap();
        // The first one was deleted 31 days ago; the other just now.
        f.store
            .conn
            .execute(
                "UPDATE project_trash SET deleted=deleted-31*86400000 WHERE project_id=?",
                [&f.project],
            )
            .unwrap();
        assert_eq!(p.purge_expired(), vec![f.project.clone()]);
        assert!(
            catalog::find_project(&f.store.conn, &f.project)
                .unwrap()
                .is_none()
        );
        assert!(!f.data.join("projects").join(&f.project).exists());
        assert_eq!(p.trashed().unwrap().len(), 1);
        assert_eq!(read(&f.game.join("img/pictures/a.png")), PNG);
        // Permanent deletion from the trash clears its trash row too.
        p.remove(&other, true, true).unwrap();
        assert_eq!(f.count("project_trash"), 0);
    }

    #[test]
    fn deletes_only_project_owned_data_and_keeps_games() {
        let f = Fixture::new();
        let (other, other_assets, other_game) = f.add_project("other");
        let g = Groups::new(&f.store);
        let group = g.create(&f.project, "one").unwrap().remove(0);
        g.change(
            &f.project,
            &group.id,
            GroupAction::Add,
            &[f.assets[0].clone()],
        )
        .unwrap();
        let c = &f.store.conn;
        c.execute(
            "INSERT INTO versions VALUES('v',?,1,'h',8,6,1,'v.png','now','[]')",
            [&f.assets[0]],
        )
        .unwrap();
        c.execute("INSERT INTO selections VALUES(?,'v','v',2)", [&f.assets[0]])
            .unwrap();
        c.execute(
            "INSERT INTO operations VALUES('o',?,'apply','committed','[]',NULL)",
            [&f.project],
        )
        .unwrap();
        let p = Projects::new(&f.store, &f.data);
        p.save(&f.project, "saved", CoverChange::Set(PNG_B.to_vec()))
            .unwrap();

        assert_eq!(
            p.remove(&f.project, false, false).unwrap_err().to_string(),
            "請確認永久刪除與失去還原能力"
        );
        p.remove(&f.project, true, false).unwrap();

        let left: Vec<String> = catalog::projects(c)
            .unwrap()
            .into_iter()
            .map(|p| p.id)
            .collect();
        assert_eq!(left, vec![other.clone()]);
        assert_eq!(
            catalog::assets(c, &other).unwrap().len(),
            other_assets.len()
        );
        for table in [
            "versions",
            "selections",
            "groups",
            "group_members",
            "operations",
            "project_profiles",
        ] {
            assert_eq!(f.count(table), 0, "{table}");
        }
        assert!(!f.data.join("projects").join(&f.project).exists());
        assert!(f.data.join("projects").join(&other).exists());
        assert_eq!(read(&f.game.join("img/pictures/a.png")), PNG);
        assert_eq!(read(&other_game.join("img/pictures/a.png")), PNG);
        assert_eq!(f.store.settings().unwrap().foreign_keys, 1);
    }

    #[test]
    fn resumes_after_failure_at_each_stage() {
        for stage in [DeleteStage::Files, DeleteStage::Metadata] {
            let f = Fixture::new();
            let failing = Projects::new(&f.store, &f.data).with_fault(move |s| {
                if s == stage {
                    bail!("injected")
                } else {
                    Ok(())
                }
            });
            assert_eq!(
                failing
                    .remove(&f.project, true, false)
                    .unwrap_err()
                    .to_string(),
                "injected"
            );
            assert_eq!(
                catalog::project(&f.store.conn, &f.project).unwrap().status,
                ProjectStatus::Deleting
            );
            assert_eq!(
                operations::assert_editable(&f.store.conn, &f.project)
                    .unwrap_err()
                    .to_string(),
                "專案刪除未完成，請返回首頁重試刪除"
            );
            Projects::new(&f.store, &f.data)
                .remove(&f.project, true, false)
                .unwrap();
            assert!(
                catalog::projects(&f.store.conn).unwrap().is_empty(),
                "{stage:?}"
            );
            assert_eq!(read(&f.game.join("img/pictures/a.png")), PNG);
        }
    }

    #[test]
    #[cfg(windows)]
    fn requires_abandoning_recovery_and_refuses_junctions() {
        let f = Fixture::new();
        f.store
            .conn
            .execute(
                "INSERT INTO operations VALUES('x',?,'apply','recovery_failed','[]','injected')",
                [&f.project],
            )
            .unwrap();
        let p = Projects::new(&f.store, &f.data);
        assert_eq!(
            p.remove(&f.project, true, false).unwrap_err().to_string(),
            "此專案有未完成恢復，必須明確確認放棄恢復"
        );
        let link = f.data.join("projects").join(&f.project).join("external");
        let made = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(&link)
            .arg(&f.game)
            .output()
            .unwrap();
        assert!(made.status.success());
        assert_eq!(
            p.remove(&f.project, true, true).unwrap_err().to_string(),
            "清理範圍包含連結或接合點，禁止刪除"
        );
        assert_eq!(read(&f.game.join("img/pictures/a.png")), PNG);
        fs::remove_dir(&link).unwrap();
        p.remove(&f.project, true, true).unwrap();
        assert!(catalog::projects(&f.store.conn).unwrap().is_empty());
        assert_eq!(read(&f.game.join("img/pictures/a.png")), PNG);
    }

    #[test]
    fn refuses_cleanup_overlapping_a_registered_game() {
        let f = Fixture::new();
        let managed = f.data.join("projects").join(&f.project);
        f.store
            .conn
            .execute(
                "UPDATE projects SET root=? WHERE id=?",
                [managed.to_string_lossy().as_ref(), &f.project],
            )
            .unwrap();
        let p = Projects::new(&f.store, &f.data);
        assert_eq!(
            p.remove(&f.project, true, false).unwrap_err().to_string(),
            "清理範圍與遊戲位置重疊，禁止刪除"
        );
        assert_ne!(
            catalog::project(&f.store.conn, &f.project).unwrap().status,
            ProjectStatus::Deleting
        );
        assert!(
            managed
                .join("originals")
                .join(format!("{}.png", f.assets[0]))
                .exists()
        );
    }
}
