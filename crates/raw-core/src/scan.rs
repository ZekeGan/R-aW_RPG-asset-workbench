//! Scanning: first scan (fixed originals), confirmed rescans and relinking a moved game.
//! Port of the write half of `src/main/core/catalog.ts`.
//!
//! Originals are game bytes copied once and never replaced. A rescan only *appends* assets
//! found after confirmation; changed or missing paths are reported, never rewritten.

use crate::catalog::{self, Codec};
use crate::codec::{decode_game, encrypted_path, ends_with_ci, png_path};
use crate::detect::{GameInfo, detect_game};
use crate::error::{Result, bail};
use crate::fs::{
    confined, display_path, is_game_image, list_game_images, list_game_images_with, overlaps,
    sha256_hex, stable_read, write_new_verified,
};
use crate::model::{Asset, Engine, Project, ProjectStatus, js_len, js_trim};
use crate::png::{ImageInfo, MAX_BYTES, validate_png};
use crate::store::Store;
use crate::time::now_iso;
use rusqlite::Connection;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

/// Scan progress for the UI (`ScanProgress` in contracts.ts).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScanProgress {
    pub running: bool,
    pub processed: u64,
    /// Files this scan will process; 0 while the folders are still being listed.
    pub total: u64,
    pub errors: u64,
    pub current: String,
}

/// Progress and cancellation shared between the scanning thread and the UI thread.
///
/// Atomics can be read and written through a shared `&` reference from any thread, so the
/// shell can poll progress and request cancellation while a scan holds the core.
#[derive(Debug, Default)]
pub struct ScanControl {
    running: AtomicBool,
    processed: AtomicU64,
    total: AtomicU64,
    errors: AtomicU64,
    cancelled: AtomicBool,
    current: Mutex<String>,
}

impl ScanControl {
    pub fn progress(&self) -> ScanProgress {
        ScanProgress {
            running: self.running.load(Ordering::Relaxed),
            processed: self.processed.load(Ordering::Relaxed),
            total: self.total.load(Ordering::Relaxed),
            errors: self.errors.load(Ordering::Relaxed),
            current: self.current.lock().map(|c| c.clone()).unwrap_or_default(),
        }
    }
    /// Ask a running scan to stop after the current file.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
    fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }
    fn set_current(&self, text: &str) {
        if let Ok(mut c) = self.current.lock() {
            text.clone_into(&mut c);
        }
    }
    /// Reset counters and mark running; the returned guard marks it stopped when dropped,
    /// whether the scan returns normally or with an error (RAII instead of `finally`).
    fn start(&self, current: &str) -> RunningGuard<'_> {
        self.processed.store(0, Ordering::Relaxed);
        self.total.store(0, Ordering::Relaxed);
        self.errors.store(0, Ordering::Relaxed);
        self.cancelled.store(false, Ordering::Relaxed);
        self.set_current(current);
        self.running.store(true, Ordering::Relaxed);
        RunningGuard(self)
    }
}

struct RunningGuard<'c>(&'c ScanControl);

impl Drop for RunningGuard<'_> {
    fn drop(&mut self) {
        self.0.running.store(false, Ordering::Relaxed);
        self.0.set_current("");
    }
}

/// A confirmed-rescan preview (`ScanPlan` in contracts.ts).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScanPlan {
    pub token: String,
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub missing: Vec<String>,
}

struct ScanDraft {
    project_id: String,
    root: String,
    hashes: HashMap<String, String>,
    plan: ScanPlan,
}

/// Long-lived scan state owned by the shell: progress plus the one pending rescan plan.
#[derive(Default)]
pub struct ScanState {
    pub control: Arc<ScanControl>,
    draft: Option<(String, ScanDraft)>,
}

impl ScanState {
    /// Create the state at startup. A first scan never finishes half-way (user decision
    /// 2026-12-11), so a project left `scanning` by a crash is removed with its backups.
    /// One that already holds versions can only come from an older release's resumed scan;
    /// it is kept as `interrupted` so nothing the user imported is lost.
    pub fn open(conn: &Connection, data_root: &Path) -> Result<ScanState> {
        let mut stmt = conn.prepare(
            "SELECT id, EXISTS(SELECT 1 FROM versions v JOIN assets a ON a.id=v.asset_id WHERE a.project_id=p.id)
             FROM projects p WHERE status=?",
        )?;
        let left: Vec<(String, bool)> = stmt
            .query_map([ProjectStatus::Scanning], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        for (id, has_versions) in left {
            if has_versions {
                conn.execute(
                    "UPDATE projects SET status=? WHERE id=?",
                    rusqlite::params![ProjectStatus::Interrupted, id],
                )?;
            } else {
                discard_project(conn, data_root, &id)?;
            }
        }
        sweep_orphans(conn, data_root);
        Ok(ScanState::default())
    }
}

/// Remove a project whose first scan did not finish: its rows, then its backup folder. Only
/// tool data is touched. A folder that cannot be removed now is left for [`sweep_orphans`].
fn discard_project(conn: &Connection, data_root: &Path, id: &str) -> Result<()> {
    let tx = conn.unchecked_transaction()?;
    tx.execute("DELETE FROM assets WHERE project_id=?", [id])?;
    tx.execute("DELETE FROM project_codecs WHERE project_id=?", [id])?;
    tx.execute("DELETE FROM projects WHERE id=?", [id])?;
    tx.commit()?;
    if let Ok(folder) = confined(data_root, &format!("projects/{id}")) {
        let _ = fs::remove_dir_all(folder);
    }
    Ok(())
}

/// Remove project folders left by a discarded first scan: no catalog row, and nothing but
/// original backups inside. A folder holding anything else (versions, say) is never touched,
/// because without its row there would be no other copy.
fn sweep_orphans(conn: &Connection, data_root: &Path) {
    let Ok(entries) = fs::read_dir(data_root.join("projects")) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let known = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM projects WHERE id=?)",
                [&name],
                |r| r.get::<_, bool>(0),
            )
            .unwrap_or(true);
        if known || !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let only_originals = fs::read_dir(entry.path()).is_ok_and(|inner| {
            inner
                .flatten()
                .all(|e| e.file_name() == "originals" && e.file_type().is_ok_and(|t| t.is_dir()))
        });
        if only_originals && let Ok(folder) = confined(data_root, &format!("projects/{name}")) {
            let _ = fs::remove_dir_all(folder);
        }
    }
}

/// `root_key`: Windows paths compare case-insensitively.
pub(crate) fn root_key(root: &str) -> String {
    if cfg!(windows) {
        root.to_lowercase()
    } else {
        root.to_string()
    }
}

fn message(e: &crate::Error) -> String {
    e.to_string()
}

/// Validate one game image (extension, container, PNG) without storing anything. Public so
/// `raw-detect --check` gives exactly the verdict a scan would.
pub fn inspect_image(
    path: &str,
    engine: Engine,
    key: Option<&str>,
    bytes: &[u8],
) -> Result<ImageInfo> {
    if encrypted_path(path) && !ends_with_ci(path, engine.encrypted_extension()) {
        bail!("加密副檔名與引擎不符");
    }
    let name = png_path(path.rsplit('/').next().unwrap_or(path));
    validate_png(&decode_game(bytes, path, key)?, &name, false)
}

/// Where a scan reads from. `expected` holds a confirmed rescan's hashes: a file that no
/// longer matches aborts the scan instead of becoming an asset error.
struct Source<'h> {
    root: PathBuf,
    engine: Engine,
    key: Option<String>,
    expected: Option<&'h HashMap<String, String>>,
}

/// One scanned file, ready to register.
enum Checked {
    Stored {
        path: String,
        asset_id: String,
        hash: String,
        info: ImageInfo,
    },
    Invalid {
        path: String,
        error: String,
    },
}

impl Checked {
    fn path(&self) -> &str {
        match self {
            Checked::Stored { path, .. } | Checked::Invalid { path, .. } => path,
        }
    }
}

/// Read, validate and back up one game image (runs on a scan worker, so no database access).
/// `Err` aborts the scan: storage failures, or a confirmed rescan whose source changed.
fn check_one(source: &Source, folder: &Path, path: &str) -> Result<Checked> {
    let read = || stable_read(&confined(&source.root, path)?, MAX_BYTES);
    let checked = match source.expected {
        // A confirmed rescan: the file must still be what the plan hashed.
        Some(expected) => {
            let bytes = read()?;
            let hash = sha256_hex(&bytes);
            if Some(&hash) != expected.get(path) {
                bail!("新增來源已變更：{path}");
            }
            inspect_image(path, source.engine, source.key.as_deref(), &bytes)
                .map(|info| (bytes, hash, info))
        }
        // A first scan: read it again after decoding, so a file changed meanwhile is not kept.
        None => (|| {
            let bytes = read()?;
            let info = inspect_image(path, source.engine, source.key.as_deref(), &bytes)?;
            if read()? != bytes {
                bail!("掃描時來源變更，未建立基準");
            }
            let hash = sha256_hex(&bytes);
            Ok((bytes, hash, info))
        })(),
    };
    match checked {
        Ok((bytes, hash, info)) => {
            let asset_id = crate::new_id();
            write_new_verified(
                &folder.join(format!("{asset_id}.png")),
                &bytes,
                "原始備份驗證失敗",
            )?;
            Ok(Checked::Stored {
                path: path.to_string(),
                asset_id,
                hash,
                info,
            })
        }
        Err(e) => Ok(Checked::Invalid {
            path: path.to_string(),
            error: message(&e),
        }),
    }
}

pub struct Scanner<'a> {
    store: &'a Store,
    data_root: &'a Path,
    state: &'a mut ScanState,
}

impl<'a> Scanner<'a> {
    pub fn new(store: &'a Store, data_root: &'a Path, state: &'a mut ScanState) -> Self {
        Scanner {
            store,
            data_root,
            state,
        }
    }

    fn conn(&self) -> &Connection {
        &self.store.conn
    }

    fn managed(&self) -> Result<PathBuf> {
        Ok(fs::canonicalize(self.data_root)?)
    }

    fn assert_separate(&self, root: &Path, failure: &str) -> Result<()> {
        if overlaps(&self.managed()?, root) {
            bail!("{failure}");
        }
        Ok(())
    }

    /// Register checked files in one transaction. A synchronous SQLite commit per file was the
    /// slowest part of a scan; every backup listed here is already flushed to disk.
    fn register(&self, project_id: &str, batch: &mut Vec<Checked>) -> Result<()> {
        if batch.is_empty() {
            return Ok(());
        }
        let tx = self.conn().unchecked_transaction()?;
        for c in batch.drain(..) {
            match c {
                Checked::Stored { path, asset_id, hash, info } => tx.execute(
                    "INSERT INTO assets(id,project_id,path,hash,width,height,alpha) VALUES(?,?,?,?,?,?,?)",
                    rusqlite::params![asset_id, project_id, path, hash, info.width, info.height, info.has_alpha as u8],
                )?,
                Checked::Invalid { path, error } => tx.execute(
                    "INSERT INTO assets(id,project_id,path,error) VALUES(?,?,?,?)",
                    [&crate::new_id(), project_id, &path, &error],
                )?,
            };
        }
        tx.commit()?;
        Ok(())
    }

    /// Check and back up `paths` on several threads, registering them in batches.
    ///
    /// Each worker reads, decodes and hashes a file, then writes, flushes and re-reads its
    /// backup before reporting it, so a database row never points at a backup that is not on
    /// disk. Storage failures (and, for a confirmed rescan, a source that changed since the
    /// plan) abort the scan; files already reported are registered, and the caller removes them.
    fn back_up(
        &self,
        project_id: &str,
        source: &Source,
        folder: &Path,
        paths: &[String],
    ) -> Result<()> {
        let control = &self.state.control;
        control.total.store(paths.len() as u64, Ordering::Relaxed);
        let next = AtomicUsize::new(0);
        let stop = AtomicBool::new(false);
        let threads = std::thread::available_parallelism()
            .map_or(2, |n| n.get() * 2)
            .clamp(2, 16);
        std::thread::scope(|scope| {
            let (tx, rx) = mpsc::channel::<Result<Checked>>();
            for _ in 0..threads {
                let tx = tx.clone();
                let (next, stop) = (&next, &stop);
                scope.spawn(move || {
                    while !stop.load(Ordering::Relaxed) && !control.is_cancelled() {
                        let Some(path) = paths.get(next.fetch_add(1, Ordering::Relaxed)) else {
                            break;
                        };
                        let checked = check_one(source, folder, path);
                        let fatal = checked.is_err();
                        if tx.send(checked).is_err() || fatal {
                            stop.store(true, Ordering::Relaxed);
                            break;
                        }
                    }
                });
            }
            drop(tx);
            let mut batch = Vec::new();
            let mut flushed = Instant::now();
            let mut failure = None;
            for checked in rx {
                match checked {
                    Ok(c) => {
                        control.set_current(c.path());
                        if matches!(c, Checked::Invalid { .. }) {
                            control.errors.fetch_add(1, Ordering::Relaxed);
                        }
                        control.processed.fetch_add(1, Ordering::Relaxed);
                        batch.push(c);
                        if batch.len() >= 200 || flushed.elapsed() > Duration::from_secs(2) {
                            if let Err(e) = self.register(project_id, &mut batch) {
                                stop.store(true, Ordering::Relaxed);
                                return Err(e);
                            }
                            flushed = Instant::now();
                        }
                    }
                    Err(e) => {
                        failure.get_or_insert(e);
                    }
                }
            }
            self.register(project_id, &mut batch)?;
            failure.map_or(Ok(()), Err)
        })
    }

    fn set_status(&self, id: &str, status: ProjectStatus) -> Result<()> {
        self.conn().execute(
            "UPDATE projects SET status=? WHERE id=?",
            rusqlite::params![status, id],
        )?;
        Ok(())
    }

    /// Create a project from a game folder and take its first scan.
    pub fn create(&mut self, selected: &Path, name: &str, confirmed: bool) -> Result<Project> {
        if !confirmed {
            bail!("請先確認來源為未修改的測試副本");
        }
        let name = js_trim(name);
        if js_len(name) > 100 {
            bail!("專案名稱最多 100 字");
        }
        let control = Arc::clone(&self.state.control);
        let _running = control.start("辨識遊戲…");
        let mut id = None;
        let result = self.create_inner(selected, name, &mut id);
        // All or nothing: a cancelled or failed first scan leaves no project behind.
        if result.is_err()
            && let Some(id) = &id
        {
            discard_project(self.conn(), &self.managed()?, id)?;
        }
        result
    }

    fn create_inner(
        &self,
        selected: &Path,
        name: &str,
        id_out: &mut Option<String>,
    ) -> Result<Project> {
        let game = detect_game(selected)?;
        self.assert_separate(&game.root, "遊戲位置與工具資料目錄不可重疊")?;
        let root = game.root_string();
        let exists: Option<ProjectStatus> =
            rusqlite::OptionalExtension::optional(self.conn().query_row(
                "SELECT status FROM projects WHERE root_key=?",
                [root_key(&root)],
                |r| r.get(0),
            ))?;
        match exists {
            Some(ProjectStatus::Trashed) => bail!("這個遊戲在最近刪除裡，請先還原或永久刪除"),
            Some(_) => bail!("這個遊戲位置已有專案，請開啟原專案"),
            None => {}
        }
        let id = crate::new_id();
        *id_out = Some(id.clone());
        let folder = self.data_root.join("projects").join(&id).join("originals");
        fs::create_dir_all(&folder)?;
        let display_name = if name.is_empty() {
            game.name.as_str()
        } else {
            name
        };
        self.conn().execute(
            "INSERT INTO projects VALUES(?,?,?,?,?,?,?)",
            rusqlite::params![
                id,
                display_name,
                root,
                root_key(&root),
                game.engine,
                ProjectStatus::Scanning,
                now_iso()
            ],
        )?;
        self.conn().execute(
            "INSERT INTO project_codecs VALUES(?,?,?)",
            rusqlite::params![id, game.encryption_key, game.system_hash],
        )?;
        let (mut paths, mut problems) = (vec![], vec![]);
        self.visit(&game, "img", &mut paths, &mut problems)?;
        let control = &self.state.control;
        control
            .errors
            .fetch_add(problems.len() as u64, Ordering::Relaxed);
        self.register(&id, &mut problems)?;
        let source = Source {
            root: game.root.clone(),
            engine: game.engine,
            key: game.encryption_key.clone(),
            expected: None,
        };
        self.back_up(&id, &source, &folder, &paths)?;
        if control.is_cancelled() {
            bail!("已取消建立專案");
        }
        let status = if control.errors.load(Ordering::Relaxed) > 0 {
            ProjectStatus::Warnings
        } else {
            ProjectStatus::Ready
        };
        self.set_status(&id, status)?;
        catalog::project(self.conn(), &id)
    }

    /// First-scan walk: collect image paths. Unreadable folders and links become asset errors;
    /// the walk goes on.
    fn visit(
        &self,
        game: &GameInfo,
        rel: &str,
        paths: &mut Vec<String>,
        problems: &mut Vec<Checked>,
    ) -> Result<()> {
        let control = &self.state.control;
        if control.is_cancelled() {
            return Ok(());
        }
        let entries = match confined(&game.root, rel).and_then(|dir| Ok(fs::read_dir(dir)?)) {
            Ok(entries) => entries,
            Err(e) => {
                problems.push(Checked::Invalid {
                    path: rel.to_string(),
                    error: message(&e),
                });
                return Ok(());
            }
        };
        for entry in entries {
            let entry = entry?;
            let path = format!("{rel}/{}", entry.file_name().to_string_lossy());
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                problems.push(Checked::Invalid {
                    path,
                    error: "跳過符號連結／接合點".into(),
                });
            } else if kind.is_dir() {
                control.set_current(&path);
                self.visit(game, &path, paths, problems)?;
            } else if is_game_image(&path) {
                paths.push(path);
            }
        }
        Ok(())
    }

    /// Hash the game file is expected to have now: the original, or the deployed version
    /// re-encoded for the game.
    fn expected_hash(&self, a: &Asset) -> Result<String> {
        let (Some(hash), None) = (&a.hash, &a.error) else {
            bail!("素材沒有可驗證基準：{}", a.path);
        };
        let managed = self.managed()?;
        let original = stable_read(
            &confined(
                &managed,
                &format!("projects/{}/originals/{}.png", a.project_id, a.id),
            )?,
            MAX_BYTES,
        )?;
        if &sha256_hex(&original) != hash {
            bail!("原始備份損壞：{}", a.path);
        }
        let deployed: Option<String> =
            rusqlite::OptionalExtension::optional(self.conn().query_row(
                "SELECT deployed FROM selections WHERE asset_id=?",
                [&a.id],
                |r| r.get::<_, Option<String>>(0),
            ))?
            .flatten();
        let Some(deployed) = deployed else {
            return Ok(hash.clone());
        };
        let version: Option<String> =
            rusqlite::OptionalExtension::optional(self.conn().query_row(
                "SELECT hash FROM versions WHERE id=? AND asset_id=?",
                [&deployed, &a.id],
                |r| r.get(0),
            ))?;
        let Some(version) = version else {
            bail!("部署紀錄不完整")
        };
        let bytes = stable_read(
            &confined(
                &managed,
                &format!("projects/{}/versions/{deployed}.png", a.project_id),
            )?,
            MAX_BYTES,
        )?;
        if sha256_hex(&bytes) != version {
            bail!("版本備份損壞");
        }
        Ok(sha256_hex(&catalog::encode(
            self.conn(),
            &a.project_id,
            &a.path,
            &bytes,
        )?))
    }

    /// Compare the game folder with the catalog. Changes nothing; returns a token for
    /// [`Scanner::scan_commit`].
    pub fn scan_plan(&mut self, id: &str) -> Result<ScanPlan> {
        catalog::validate_game(self.conn(), id)?;
        let project = catalog::project(self.conn(), id)?;
        if !project.status.is_complete() {
            bail!("這個專案的第一次掃描沒有完成，請刪除專案後重新建立");
        }
        let assets = catalog::assets(self.conn(), id)?;
        let paths = list_game_images(Path::new(&project.root))?;
        let mut plan = ScanPlan {
            token: crate::new_id(),
            added: vec![],
            changed: vec![],
            missing: vec![],
        };
        let mut hashes = HashMap::new();
        let by_path: HashMap<&str, &Asset> = assets.iter().map(|a| (a.path.as_str(), a)).collect();
        for path in &paths {
            let current = sha256_hex(&stable_read(
                &confined(Path::new(&project.root), path)?,
                MAX_BYTES,
            )?);
            match by_path.get(path.as_str()) {
                None => plan.added.push(path.clone()),
                Some(a) if !a.is_usable() || current != self.expected_hash(a)? => {
                    plan.changed.push(path.clone())
                }
                Some(_) => {}
            }
            hashes.insert(path.clone(), current);
        }
        plan.missing = assets
            .iter()
            .filter(|a| !hashes.contains_key(&a.path))
            .map(|a| a.path.clone())
            .collect();
        let draft = ScanDraft {
            project_id: id.to_string(),
            root: project.root,
            hashes,
            plan: plan.clone(),
        };
        self.state.draft = Some((plan.token.clone(), draft));
        Ok(plan)
    }

    /// Append the assets a confirmed plan added. Fails if anything changed since the plan.
    pub fn scan_commit(&mut self, id: &str, token: &str) -> Result<Project> {
        let draft = match self.state.draft.take() {
            Some((t, d)) if t == token => d,
            _ => bail!("掃描確認已過期"),
        };
        let project = catalog::project(self.conn(), id)?;
        if draft.project_id != id || draft.root != project.root {
            bail!("掃描確認已過期");
        }
        let control = Arc::clone(&self.state.control);
        let _running = control.start("核對來源…");
        let before: HashSet<String> = catalog::assets(self.conn(), id)?
            .into_iter()
            .map(|a| a.id)
            .collect();
        let result = self.commit_inner(id, &draft);
        // All or nothing: a cancelled or failed rescan takes back the assets it added.
        if result.is_err() {
            self.take_back(id, &before)?;
        }
        result
    }

    /// Remove assets added since `before`, with their backups. New assets have no versions.
    fn take_back(&self, id: &str, before: &HashSet<String>) -> Result<()> {
        let added: Vec<Asset> = catalog::assets(self.conn(), id)?
            .into_iter()
            .filter(|a| !before.contains(&a.id))
            .collect();
        let tx = self.conn().unchecked_transaction()?;
        for a in &added {
            tx.execute("DELETE FROM assets WHERE id=?", [&a.id])?;
        }
        tx.commit()?;
        let managed = self.managed()?;
        for a in added.iter().filter(|a| a.hash.is_some()) {
            if let Ok(path) = confined(&managed, &format!("projects/{id}/originals/{}.png", a.id)) {
                let _ = fs::remove_file(path);
            }
        }
        Ok(())
    }

    fn commit_inner(&self, id: &str, draft: &ScanDraft) -> Result<Project> {
        catalog::validate_game(self.conn(), id)?;
        let root = Path::new(&draft.root);
        let paths = list_game_images(root)?;
        for asset in catalog::assets(self.conn(), id)?
            .iter()
            .filter(|a| a.is_usable())
        {
            self.expected_hash(asset)?;
        }
        if paths.len() != draft.hashes.len() || paths.iter().any(|p| !draft.hashes.contains_key(p))
        {
            bail!("來源清單已變更，請重新掃描確認");
        }
        for path in &paths {
            if Some(&sha256_hex(&stable_read(
                &confined(root, path)?,
                MAX_BYTES,
            )?)) != draft.hashes.get(path)
            {
                bail!("來源已變更，請重新確認：{path}");
            }
        }
        let folder = confined(&self.managed()?, &format!("projects/{id}/originals"))?;
        let engine = catalog::project(self.conn(), id)?.engine;
        let key = catalog::codec(self.conn(), id)?.and_then(|c: Codec| c.key);
        let control = &self.state.control;
        let source = Source {
            root: root.to_path_buf(),
            engine,
            key,
            expected: Some(&draft.hashes),
        };
        self.back_up(id, &source, &folder, &draft.plan.added)?;
        if control.is_cancelled() {
            bail!("已取消重新掃描，沒有新增素材");
        }
        let status = if catalog::assets(self.conn(), id)?
            .iter()
            .any(|a| a.error.is_some())
        {
            ProjectStatus::Warnings
        } else {
            ProjectStatus::Ready
        };
        self.set_status(id, status)?;
        catalog::project(self.conn(), id)
    }

    /// Point the project at a moved copy of the same game. Every saved asset must match.
    pub fn relink(&mut self, id: &str, selected: &Path) -> Result<Project> {
        let project = catalog::project(self.conn(), id)?;
        let game = detect_game(selected)?;
        if game.engine != project.engine {
            bail!("引擎與原專案不一致");
        }
        if let Some(c) = catalog::codec(self.conn(), id)?
            && (c.key != game.encryption_key || c.system_hash != game.system_hash)
        {
            bail!("遊戲設定與原專案不一致");
        }
        self.assert_separate(&game.root, "不可連結到工具資料位置")?;
        let root = game.root_string();
        if catalog::projects(self.conn())?
            .iter()
            .any(|p| p.id != id && root_key(&p.root) == root_key(&root))
        {
            bail!("此位置已有其他專案");
        }
        let assets = catalog::assets(self.conn(), id)?;
        if assets.is_empty() || assets.iter().any(|a| !a.is_usable()) {
            bail!("專案掃描不完整，無法安全重新連結");
        }
        let found = list_game_images_with(&game.root, |_| bail!("新位置含連結"))?;
        let found_set: HashSet<&str> = found.iter().map(String::as_str).collect();
        let known: HashSet<&str> = assets.iter().map(|a| a.path.as_str()).collect();
        let missing: Vec<&str> = assets
            .iter()
            .map(|a| a.path.as_str())
            .filter(|p| !found_set.contains(p))
            .collect();
        if !missing.is_empty() {
            let added: Vec<&str> = found
                .iter()
                .map(String::as_str)
                .filter(|p| !known.contains(p))
                .collect();
            let list = |v: &[&str]| {
                if v.is_empty() {
                    "無".to_string()
                } else {
                    v.join("、")
                }
            };
            bail!(
                "素材路徑清單與原專案不一致。缺少：{}；新增：{}",
                list(&missing),
                list(&added)
            );
        }
        for a in &assets {
            let expected = self.expected_hash(a)?;
            if sha256_hex(&stable_read(&confined(&game.root, &a.path)?, MAX_BYTES)?) != expected {
                bail!("素材內容不一致：{}", a.path);
            }
        }
        self.conn().execute(
            "UPDATE projects SET root=?,root_key=? WHERE id=?",
            [&root, &root_key(&root), id],
        )?;
        catalog::project(self.conn(), id)
    }
}

/// Root string of a path as stored for projects; exposed for tests and the shell.
pub fn stored_root(path: &Path) -> Result<String> {
    Ok(display_path(&fs::canonicalize(path)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Engine;
    use crate::testing::{GameSpec, PNG, PNG_B, Workspace, copy_dir, read};

    const SAME: &[(&str, &[u8])] = &[("img/pictures/same.png", PNG), ("img/faces/same.png", PNG)];

    /// Timing of a first scan on a generated game. Not part of the normal run:
    /// `cargo test --release -p raw-core scan_benchmark -- --ignored --nocapture`
    /// (`RAW_BENCH_IMAGES` sets the count, default 1000).
    #[test]
    #[ignore]
    fn scan_benchmark() {
        let count: usize = std::env::var("RAW_BENCH_IMAGES")
            .ok()
            .and_then(|n| n.parse().ok())
            .unwrap_or(1000);
        // A 576×384 RGBA character sheet with noisy pixels (a few bits per channel), so the file
        // is a realistic size and decoding does real work.
        let (w, h) = (576u32, 384u32);
        let mut seed = 0x9e37_79b9u32;
        let pixels: Vec<u8> = (0..w * h * 4)
            .map(|i| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                if i % 4 == 3 { 255 } else { (seed as u8) & 0xe0 }
            })
            .collect();
        let mut sheet = vec![];
        let mut enc = png::Encoder::new(&mut sheet, w, h);
        enc.set_color(png::ColorType::Rgba);
        let mut writer = enc.write_header().unwrap();
        writer.write_image_data(&pixels).unwrap();
        writer.finish().unwrap();
        let names: Vec<String> = (0..count)
            .map(|i| format!("img/{}/s{i:04}.png", ["pictures", "faces"][i % 2]))
            .collect();
        let images: Vec<(&str, &[u8])> = names
            .iter()
            .map(|n| (n.as_str(), sheet.as_slice()))
            .collect();
        let mut w = Workspace::new();
        let game = w.game(
            "bench",
            &GameSpec {
                encrypted: true,
                images: &images,
                ..Default::default()
            },
        );
        let started = std::time::Instant::now();
        let p = w.scanner().create(&game, "", true).unwrap();
        let elapsed = started.elapsed();
        assert_eq!(p.status, ProjectStatus::Ready);
        assert_eq!(w.assets(&p.id).len(), count);
        println!(
            "scan_benchmark: {count} images of {} KiB in {:.2} s ({:.1} ms/image)",
            sheet.len() / 1024,
            elapsed.as_secs_f64(),
            elapsed.as_secs_f64() * 1000.0 / count as f64
        );
    }

    #[test]
    fn registers_every_file_across_batches_and_counts_invalid_ones() {
        // More than one 200-file batch, with invalid images spread among valid ones.
        let names: Vec<String> = (0..450)
            .map(|i| format!("img/pictures/p{i:03}.png"))
            .collect();
        let images: Vec<(&str, &[u8])> = names
            .iter()
            .enumerate()
            .map(|(i, n)| (n.as_str(), if i % 90 == 7 { &b"bad"[..] } else { PNG }))
            .collect();
        let mut w = Workspace::new();
        let game = w.game(
            "many",
            &GameSpec {
                images: &images,
                ..Default::default()
            },
        );
        let p = w.scanner().create(&game, "", true).unwrap();
        assert_eq!(p.status, ProjectStatus::Warnings);
        let assets = w.assets(&p.id);
        assert_eq!(assets.len(), 450);
        assert_eq!(assets.iter().filter(|a| a.error.is_some()).count(), 5);
        assert_eq!(w.scan.control.progress().processed, 450);
        assert_eq!(w.scan.control.progress().total, 450);
        assert_eq!(w.scan.control.progress().errors, 5);
        let mut paths: Vec<&str> = assets.iter().map(|a| a.path.as_str()).collect();
        paths.sort_unstable();
        paths.dedup();
        assert_eq!(paths.len(), 450);
        // Every registered original is a complete backup of the game file.
        for a in assets.iter().filter(|a| a.error.is_none()) {
            assert_eq!(
                catalog::original(&w.store.conn, &w.data, &a.id)
                    .unwrap()
                    .info
                    .sha256,
                sha256_hex(PNG)
            );
        }
    }

    #[test]
    fn identifies_engines_wrapped_or_not_without_running_code() {
        for (engine, wrapped) in [
            (Engine::MV, false),
            (Engine::MV, true),
            (Engine::MZ, false),
            (Engine::MZ, true),
        ] {
            let mut w = Workspace::new();
            let selected = w.game(
                "game",
                &GameSpec {
                    engine,
                    wrapped,
                    images: SAME,
                    ..Default::default()
                },
            );
            assert_eq!(detect_game(&selected).unwrap().engine, engine);
            let p = w.scanner().create(&selected, "專案", true).unwrap();
            assert_eq!(p.status, ProjectStatus::Ready);
            let rows = w.assets(&p.id);
            assert_eq!(
                rows.iter().map(|a| a.path.as_str()).collect::<Vec<_>>(),
                ["img/faces/same.png", "img/pictures/same.png"]
            );
            let root = if wrapped {
                selected.join("www")
            } else {
                selected.clone()
            };
            assert_eq!(p.root, stored_root(&root).unwrap());
            assert!(
                !p.root.starts_with(r"\\?\"),
                "stored root must not be a verbatim path"
            );
            for a in &rows {
                assert_eq!(read(&root.join(&a.path)), PNG);
                assert_eq!(read(&w.original_path(&p.id, &a.id)), PNG);
            }
        }
    }

    #[test]
    fn blocks_duplicate_location_and_keeps_original_after_external_change() {
        let mut w = Workspace::new();
        let selected = w.game(
            "game",
            &GameSpec {
                engine: Engine::MV,
                wrapped: true,
                ..Default::default()
            },
        );
        let p = w.scanner().create(&selected, "", true).unwrap();
        assert_eq!(p.name, "測試遊戲");
        let err = w
            .scanner()
            .create(&selected.join("www"), "dup", true)
            .unwrap_err();
        assert_eq!(err.to_string(), "這個遊戲位置已有專案，請開啟原專案");
        let a = &w.assets(&p.id)[0];
        fs::write(selected.join("www").join(&a.path), "external change").unwrap();
        assert_eq!(
            Some(
                catalog::original(&w.store.conn, &w.data, &a.id)
                    .unwrap()
                    .info
                    .sha256
            ),
            a.hash
        );
    }

    #[test]
    fn uses_the_entry_point_when_both_cores_remain() {
        for engine in [Engine::MV, Engine::MZ] {
            let mut w = Workspace::new();
            let g = w.game(
                "game",
                &GameSpec {
                    engine,
                    ..Default::default()
                },
            );
            let (other_file, other) = if engine == Engine::MV {
                ("rmmz_core.js", "MZ")
            } else {
                ("rpg_core.js", "MV")
            };
            fs::write(
                g.join("js").join(other_file),
                format!("Utils.RPGMAKER_NAME = '{other}';"),
            )
            .unwrap();
            let html = if engine == Engine::MV {
                r#"<script src="js/rpg_core.js"></script><script src="js/main.js"></script>"#
            } else {
                r#"<script type="text/javascript" src="js/main.js"></script>"#
            };
            fs::write(g.join("index.html"), html).unwrap();
            let main = if engine == Engine::MZ {
                r#"const scriptUrls = ["js/rmmz_core.js", "js/plugins.js"]; throw Error("never execute");"#
            } else {
                r#"throw Error("never execute");"#
            };
            fs::write(g.join("js/main.js"), main).unwrap();
            assert_eq!(detect_game(&g).unwrap().engine, engine);
            let p = w.scanner().create(&g, "", true).unwrap();
            assert_eq!((p.status, w.assets(&p.id).len()), (ProjectStatus::Ready, 2));
            catalog::validate_game(&w.store.conn, &p.id).unwrap();
        }
    }

    #[test]
    fn keeps_rejecting_ambiguous_cores() {
        let w = Workspace::new();
        let g = w.game(
            "game",
            &GameSpec {
                engine: Engine::MV,
                ..Default::default()
            },
        );
        fs::write(g.join("js/rmmz_core.js"), r#"Utils.RPGMAKER_NAME = "MZ";"#).unwrap();
        assert!(
            detect_game(&g)
                .unwrap_err()
                .to_string()
                .contains("多個引擎")
        );
        fs::write(
            g.join("index.html"),
            r#"<script src="js/rpg_core.js"></script><script src="js/rmmz_core.js"></script>"#,
        )
        .unwrap();
        assert!(
            detect_game(&g)
                .unwrap_err()
                .to_string()
                .contains("多個引擎")
        );
    }

    #[test]
    fn records_invalid_png_individually() {
        let mut w = Workspace::new();
        let g = w.game(
            "game",
            &GameSpec {
                engine: Engine::MV,
                images: SAME,
                ..Default::default()
            },
        );
        fs::write(g.join("img/pictures/bad.png"), "broken").unwrap();
        let p = w.scanner().create(&g, "", true).unwrap();
        assert_eq!(p.status, ProjectStatus::Warnings);
        let rows = w.assets(&p.id);
        assert_eq!(rows.iter().filter(|a| a.error.is_some()).count(), 1);
        assert_eq!(rows.iter().filter(|a| a.hash.is_some()).count(), 2);
    }

    #[test]
    fn rejects_unconfirmed_sources_and_keyless_encryption() {
        let mut w = Workspace::new();
        let g = w.game("game", &GameSpec::default());
        assert!(
            w.scanner()
                .create(&g, "", false)
                .unwrap_err()
                .to_string()
                .contains("確認")
        );
        fs::write(g.join("data/System.json"), r#"{"hasEncryptedImages":true}"#).unwrap();
        assert!(
            w.scanner()
                .create(&g, "", true)
                .unwrap_err()
                .to_string()
                .contains("加密")
        );
        assert!(catalog::projects(&w.store.conn).unwrap().is_empty());
    }

    #[test]
    #[cfg(windows)]
    fn skips_links_to_external_assets() {
        let mut w = Workspace::new();
        let g = w.game(
            "game",
            &GameSpec {
                images: SAME,
                ..Default::default()
            },
        );
        crate::testing::junction(&g.join("img/link"), &g.join("img/faces"));
        let p = w.scanner().create(&g, "", true).unwrap();
        let rows = w.assets(&p.id);
        assert!(
            rows.iter()
                .find(|a| a.path == "img/link")
                .unwrap()
                .error
                .as_ref()
                .unwrap()
                .contains("連結")
        );
        assert_eq!(rows.iter().filter(|a| a.hash.is_some()).count(), 2);
        fs::remove_dir(g.join("img/link")).unwrap();
    }

    #[test]
    fn detects_backup_tampering() {
        let mut w = Workspace::new();
        let (p, _) = w.ready("game");
        let a = &w.assets(&p)[0];
        fs::write(w.original_path(&p, &a.id), "tampered").unwrap();
        assert!(
            catalog::original(&w.store.conn, &w.data, &a.id)
                .unwrap_err()
                .to_string()
                .contains("備份損壞")
        );
    }

    #[test]
    fn reopening_discards_an_unfinished_first_scan_with_its_backups() {
        let mut w = Workspace::new();
        let (p, _) = w.ready("game");
        w.store
            .conn
            .execute("UPDATE projects SET status='scanning'", [])
            .unwrap();
        ScanState::open(&w.store.conn, &w.data).unwrap();
        assert!(catalog::projects(&w.store.conn).unwrap().is_empty());
        assert_eq!(count_assets(&w), 0);
        assert!(!w.data.join("projects").join(&p).exists());
    }

    #[test]
    fn reopening_keeps_an_unfinished_project_that_already_has_versions() {
        let mut w = Workspace::new();
        let (p, _) = w.ready("game");
        let a = w.assets(&p)[0].id.clone();
        w.versions()
            .import_batch(&[crate::versions::ImportItem {
                asset_id: a,
                bytes: crate::testing::EDIT.to_vec(),
                name: "e.png".into(),
                accepted: true,
                large_accepted: false,
            }])
            .unwrap();
        w.store
            .conn
            .execute("UPDATE projects SET status='scanning'", [])
            .unwrap();
        ScanState::open(&w.store.conn, &w.data).unwrap();
        assert_eq!(
            catalog::project(&w.store.conn, &p).unwrap().status,
            ProjectStatus::Interrupted
        );
        assert_eq!(w.assets(&p).len(), 2);
    }

    #[test]
    fn reopening_sweeps_orphan_backup_folders_but_never_versions() {
        let w = Workspace::new();
        let orphan = w.data.join("projects/orphan");
        fs::create_dir_all(orphan.join("originals")).unwrap();
        fs::write(orphan.join("originals/x.png"), PNG).unwrap();
        let kept = w.data.join("projects/kept");
        fs::create_dir_all(kept.join("originals")).unwrap();
        fs::create_dir_all(kept.join("versions")).unwrap();
        ScanState::open(&w.store.conn, &w.data).unwrap();
        assert!(!orphan.exists());
        assert!(kept.join("versions").exists());
    }

    fn count_assets(w: &Workspace) -> i64 {
        w.store
            .conn
            .query_row("SELECT COUNT(*) FROM assets", [], |r| r.get(0))
            .unwrap()
    }

    /// Cancel from another thread once the scan has made progress, as the UI would.
    fn cancel_after_first_file(w: &Workspace) -> std::thread::JoinHandle<()> {
        let control = Arc::clone(&w.scan.control);
        std::thread::spawn(move || {
            // Wait for this scan to start: counters still hold the previous run until then.
            while !control.progress().running || control.progress().processed < 1 {
                std::thread::yield_now();
            }
            control.cancel();
        })
    }

    #[test]
    fn a_cancelled_first_scan_leaves_no_project() {
        let mut w = Workspace::new();
        let g = w.game("game", &GameSpec::default());
        for i in 0..150 {
            fs::write(g.join(format!("img/pictures/{i}.png")), PNG).unwrap();
        }
        let canceller = cancel_after_first_file(&w);
        let err = w.scanner().create(&g, "", true).unwrap_err();
        canceller.join().unwrap();
        assert!(err.to_string().contains("已取消"));
        assert!(catalog::projects(&w.store.conn).unwrap().is_empty());
        assert_eq!(count_assets(&w), 0);
        assert_eq!(
            fs::read_dir(w.data.join("projects")).map_or(0, |d| d.count()),
            0
        );
        assert!(!w.scan.control.progress().running);
        // The same folder can be scanned again from scratch.
        assert_eq!(
            w.scanner().create(&g, "", true).unwrap().status,
            ProjectStatus::Ready
        );
    }

    #[test]
    fn a_failed_first_scan_leaves_no_project() {
        let mut w = Workspace::new();
        let g = w.game("game", &GameSpec::default());
        // Backups cannot be stored: the projects folder is a file.
        fs::write(w.data.join("projects"), "").unwrap();
        assert!(w.scanner().create(&g, "", true).is_err());
        assert!(catalog::projects(&w.store.conn).unwrap().is_empty());
        assert_eq!(count_assets(&w), 0);
    }

    #[test]
    fn a_cancelled_rescan_takes_back_what_it_added() {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        let before = w.assets(&p);
        for i in 0..150 {
            fs::write(g.join(format!("img/pictures/n{i}.png")), PNG).unwrap();
        }
        let token = w.scanner().scan_plan(&p).unwrap().token;
        let canceller = cancel_after_first_file(&w);
        let err = w.scanner().scan_commit(&p, &token).unwrap_err();
        canceller.join().unwrap();
        assert!(err.to_string().contains("已取消"));
        assert_eq!(w.assets(&p), before);
        let backups = fs::read_dir(w.data.join("projects").join(&p).join("originals"))
            .unwrap()
            .count();
        assert_eq!(backups, before.len());
        assert_eq!(
            catalog::project(&w.store.conn, &p).unwrap().status,
            ProjectStatus::Ready
        );
    }

    #[test]
    fn a_rescan_whose_source_changed_takes_back_what_it_added() {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        let before = w.assets(&p);
        fs::write(g.join("img/pictures/n1.png"), PNG).unwrap();
        fs::write(g.join("img/pictures/n2.png"), PNG).unwrap();
        let token = w.scanner().scan_plan(&p).unwrap().token;
        fs::write(g.join("img/pictures/n2.png"), PNG_B).unwrap();
        assert!(w.scanner().scan_commit(&p, &token).is_err());
        assert_eq!(w.assets(&p), before);
    }

    #[test]
    fn plan_separates_added_changed_missing_and_never_replaces_a_baseline() {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        let before = w.assets(&p);
        fs::write(g.join("img/pictures/new.png"), PNG).unwrap();
        fs::write(g.join(&before[0].path), "external").unwrap();
        fs::remove_file(g.join(&before[1].path)).unwrap();
        let plan = w.scanner().scan_plan(&p).unwrap();
        assert_eq!(plan.added, ["img/pictures/new.png"]);
        assert_eq!(plan.changed, [before[0].path.clone()]);
        assert_eq!(plan.missing, [before[1].path.clone()]);
        assert_eq!(w.assets(&p), before);
        w.scanner().scan_commit(&p, &plan.token).unwrap();
        let after = w.assets(&p);
        assert_eq!(after.len(), 3);
        for a in &before {
            assert_eq!(after.iter().find(|x| x.id == a.id), Some(a));
            assert_eq!(read(&w.original_path(&p, &a.id)), PNG);
        }
        assert!(
            w.scanner()
                .scan_commit(&p, &plan.token)
                .unwrap_err()
                .to_string()
                .contains("過期")
        );
    }

    #[test]
    fn refuses_a_stale_confirmation_and_does_not_duplicate() {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        fs::write(g.join("img/pictures/new.png"), PNG).unwrap();
        let plan = w.scanner().scan_plan(&p).unwrap();
        fs::write(g.join("img/pictures/new.png"), "changed").unwrap();
        assert!(
            w.scanner()
                .scan_commit(&p, &plan.token)
                .unwrap_err()
                .to_string()
                .contains("變更")
        );
        assert_eq!(w.assets(&p).len(), 2);
        fs::write(g.join("img/pictures/new.png"), PNG).unwrap();
        let token = w.scanner().scan_plan(&p).unwrap().token;
        w.scanner().scan_commit(&p, &token).unwrap();
        assert!(w.scanner().scan_plan(&p).unwrap().added.is_empty());
    }

    #[test]
    fn an_unfinished_legacy_project_refuses_rescans_and_apply() {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        w.store
            .conn
            .execute("UPDATE projects SET status='cancelled'", [])
            .unwrap();
        let moved = w.dir.0.join("moved");
        copy_dir(&g, &moved);
        w.scanner().relink(&p, &moved).unwrap();
        let err = w
            .operations()
            .execute(&p, crate::operations::OperationKind::Apply, &[])
            .unwrap_err();
        assert!(err.to_string().contains("第一次掃描沒有完成"));
        let err = w.scanner().scan_plan(&p).unwrap_err();
        assert!(err.to_string().contains("刪除專案後重新建立"));
    }

    #[test]
    fn offline_project_keeps_originals_and_refuses_game_writes() {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        fs::rename(&g, w.dir.0.join("moved")).unwrap();
        assert!(!catalog::availability(&w.store.conn, &p).online);
        let a = &w.assets(&p)[0];
        assert_eq!(
            catalog::original(&w.store.conn, &w.data, &a.id)
                .unwrap()
                .info
                .width,
            8
        );
        assert!(
            w.operations()
                .execute(&p, crate::operations::OperationKind::Apply, &[])
                .is_err()
        );
    }

    #[test]
    fn relinks_an_identical_copy_and_rejects_changed_content() {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        let copy = w.dir.0.join("moved");
        copy_dir(&g, &copy);
        let before = w.assets(&p);
        w.scanner().relink(&p, &copy).unwrap();
        assert_eq!(
            catalog::project(&w.store.conn, &p).unwrap().root,
            stored_root(&copy).unwrap()
        );
        assert_eq!(w.assets(&p), before);
        fs::write(g.join(&before[0].path), "different").unwrap();
        assert!(
            w.scanner()
                .relink(&p, &g)
                .unwrap_err()
                .to_string()
                .contains("不一致")
        );
        assert_eq!(
            catalog::project(&w.store.conn, &p).unwrap().root,
            stored_root(&copy).unwrap()
        );
    }

    #[test]
    fn relink_leaves_extra_assets_for_a_confirmed_scan_and_rejects_taken_locations() {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        let copy = w.dir.0.join("copy");
        copy_dir(&g, &copy);
        fs::write(copy.join("img/pictures/new.png"), PNG).unwrap();
        w.scanner().relink(&p, &copy).unwrap();
        assert_eq!(w.assets(&p).len(), 2);
        assert_eq!(
            w.scanner().scan_plan(&p).unwrap().added,
            ["img/pictures/new.png"]
        );
        w.scanner().create(&g, "another", true).unwrap();
        assert!(
            w.scanner()
                .relink(&p, &g)
                .unwrap_err()
                .to_string()
                .contains("其他專案")
        );
    }

    #[test]
    fn encrypted_game_round_trips_through_scan_import_apply_restore() {
        use crate::testing::{EDIT, fixture_encode};
        for engine in [Engine::MV, Engine::MZ] {
            let mut w = Workspace::new();
            let g = w.game(
                "game",
                &GameSpec {
                    engine,
                    encrypted: true,
                    ..Default::default()
                },
            );
            let wrong = if engine == Engine::MV {
                "img/faces/x.png_"
            } else {
                "img/faces/x.rpgmvp"
            };
            fs::write(g.join(wrong), fixture_encode(PNG)).unwrap();
            let p = w.scanner().create(&g, "", true).unwrap();
            assert_eq!(p.status, ProjectStatus::Warnings);
            let rows = w.assets(&p.id);
            assert_eq!(
                rows.iter()
                    .find(|a| a.path == wrong)
                    .unwrap()
                    .error
                    .as_deref(),
                Some("加密副檔名與引擎不符")
            );
            let a = rows.into_iter().find(|a| a.is_usable()).unwrap();
            assert!(a.path.ends_with(engine.encrypted_extension()));
            assert_eq!(read(&w.original_path(&p.id, &a.id)), fixture_encode(PNG));
            assert_eq!(
                catalog::original(&w.store.conn, &w.data, &a.id)
                    .unwrap()
                    .png,
                PNG
            );
            let item = crate::versions::ImportItem {
                asset_id: a.id.clone(),
                bytes: EDIT.to_vec(),
                name: "e.png".into(),
                accepted: true,
                large_accepted: false,
            };
            w.versions().import_batch(&[item]).unwrap();
            w.operations()
                .execute(&p.id, crate::operations::OperationKind::Apply, &[])
                .unwrap();
            assert_eq!(read(&g.join(&a.path)), fixture_encode(EDIT));
            // Errored assets are always listed as changed; the deployed one must not be.
            assert_eq!(
                w.scanner().scan_plan(&p.id).unwrap().changed,
                [wrong],
                "deployed bytes are expected"
            );
            w.operations()
                .execute(
                    &p.id,
                    crate::operations::OperationKind::Restore,
                    std::slice::from_ref(&a.id),
                )
                .unwrap();
            assert_eq!(read(&g.join(&a.path)), fixture_encode(PNG));
        }
    }
}
