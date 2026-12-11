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
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Scan progress for the UI (`ScanProgress` in contracts.ts).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScanProgress {
    pub running: bool,
    pub processed: u64,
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
    errors: AtomicU64,
    cancelled: AtomicBool,
    current: Mutex<String>,
}

impl ScanControl {
    pub fn progress(&self) -> ScanProgress {
        ScanProgress {
            running: self.running.load(Ordering::Relaxed),
            processed: self.processed.load(Ordering::Relaxed),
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
    /// Create the state at startup. A project left `scanning` by a previous run is marked
    /// `interrupted` so it can be resumed by a confirmed rescan.
    pub fn open(conn: &Connection) -> Result<ScanState> {
        conn.execute(
            "UPDATE projects SET status=? WHERE status=?",
            rusqlite::params![ProjectStatus::Interrupted, ProjectStatus::Scanning],
        )?;
        Ok(ScanState::default())
    }
}

/// `root_key`: Windows paths compare case-insensitively.
fn root_key(root: &str) -> String {
    if cfg!(windows) { root.to_lowercase() } else { root.to_string() }
}

fn message(e: &crate::Error) -> String {
    e.to_string()
}

/// Validate one game image (extension, container, PNG) without storing anything. Public so
/// `raw-detect --check` gives exactly the verdict a scan would.
pub fn inspect_image(path: &str, engine: Engine, key: Option<&str>, bytes: &[u8]) -> Result<ImageInfo> {
    if encrypted_path(path) && !ends_with_ci(path, engine.encrypted_extension()) {
        bail!("加密副檔名與引擎不符");
    }
    let name = png_path(path.rsplit('/').next().unwrap_or(path));
    validate_png(&decode_game(bytes, path, key)?, &name, false)
}

pub struct Scanner<'a> {
    store: &'a Store,
    data_root: &'a Path,
    state: &'a mut ScanState,
}

impl<'a> Scanner<'a> {
    pub fn new(store: &'a Store, data_root: &'a Path, state: &'a mut ScanState) -> Self {
        Scanner { store, data_root, state }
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

    fn record_error(&self, project_id: &str, path: &str, error: &str) -> Result<()> {
        self.conn().execute(
            "INSERT INTO assets(id,project_id,path,error) VALUES(?,?,?,?)",
            [&crate::new_id(), project_id, path, error],
        )?;
        self.state.control.errors.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    /// Keep verified game bytes as the fixed original and register the asset.
    /// Storage failures abort the scan instead of being disguised as invalid images.
    fn store_original(&self, project_id: &str, folder: &Path, path: &str, bytes: &[u8], info: &ImageInfo) -> Result<()> {
        let asset_id = crate::new_id();
        write_new_verified(&folder.join(format!("{asset_id}.png")), bytes, "原始備份驗證失敗")?;
        self.conn().execute(
            "INSERT INTO assets(id,project_id,path,hash,width,height,alpha) VALUES(?,?,?,?,?,?,?)",
            rusqlite::params![asset_id, project_id, path, sha256_hex(bytes), info.width, info.height, info.has_alpha as u8],
        )?;
        self.state.control.processed.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    fn set_status(&self, id: &str, status: ProjectStatus) -> Result<()> {
        self.conn().execute("UPDATE projects SET status=? WHERE id=?", rusqlite::params![status, id])?;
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
        if result.is_err()
            && let Some(id) = &id
        {
            self.set_status(id, ProjectStatus::Failed)?;
        }
        result
    }

    fn create_inner(&self, selected: &Path, name: &str, id_out: &mut Option<String>) -> Result<Project> {
        let game = detect_game(selected)?;
        self.assert_separate(&game.root, "遊戲位置與工具資料目錄不可重疊")?;
        let root = game.root_string();
        let exists: Option<String> = rusqlite::OptionalExtension::optional(self.conn().query_row(
            "SELECT id FROM projects WHERE root_key=?",
            [root_key(&root)],
            |r| r.get(0),
        ))?;
        if exists.is_some() {
            bail!("這個遊戲位置已有專案，請開啟原專案");
        }
        let id = crate::new_id();
        *id_out = Some(id.clone());
        let folder = self.data_root.join("projects").join(&id).join("originals");
        fs::create_dir_all(&folder)?;
        let display_name = if name.is_empty() { game.name.as_str() } else { name };
        self.conn().execute(
            "INSERT INTO projects VALUES(?,?,?,?,?,?,?)",
            rusqlite::params![id, display_name, root, root_key(&root), game.engine, ProjectStatus::Scanning, now_iso()],
        )?;
        self.conn().execute(
            "INSERT INTO project_codecs VALUES(?,?,?)",
            rusqlite::params![id, game.encryption_key, game.system_hash],
        )?;
        self.visit(&game, &id, &folder, "img")?;
        let control = &self.state.control;
        let status = if control.is_cancelled() {
            ProjectStatus::Cancelled
        } else if control.errors.load(Ordering::Relaxed) > 0 {
            ProjectStatus::Warnings
        } else {
            ProjectStatus::Ready
        };
        self.set_status(&id, status)?;
        catalog::project(self.conn(), &id)
    }

    /// First-scan walk. Unreadable folders and links become asset errors; the walk goes on.
    fn visit(&self, game: &GameInfo, id: &str, folder: &Path, rel: &str) -> Result<()> {
        let control = &self.state.control;
        if control.is_cancelled() {
            return Ok(());
        }
        let entries = match confined(&game.root, rel).and_then(|dir| Ok(fs::read_dir(dir)?)) {
            Ok(entries) => entries,
            Err(e) => return self.record_error(id, rel, &message(&e)),
        };
        for entry in entries {
            if control.is_cancelled() {
                return Ok(());
            }
            let entry = entry?;
            let path = format!("{rel}/{}", entry.file_name().to_string_lossy());
            control.set_current(&path);
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                self.record_error(id, &path, "跳過符號連結／接合點")?;
                continue;
            }
            if kind.is_dir() {
                self.visit(game, id, folder, &path)?;
                continue;
            }
            if !is_game_image(&path) {
                continue;
            }
            let checked = (|| -> Result<(Vec<u8>, ImageInfo)> {
                let bytes = stable_read(&confined(&game.root, &path)?, MAX_BYTES)?;
                let info = inspect_image(&path, game.engine, game.encryption_key.as_deref(), &bytes)?;
                let current = stable_read(&confined(&game.root, &path)?, MAX_BYTES)?;
                if sha256_hex(&current) != sha256_hex(&bytes) {
                    bail!("掃描時來源變更，未建立基準");
                }
                Ok((bytes, info))
            })();
            match checked {
                Ok((bytes, info)) => self.store_original(id, folder, &path, &bytes, &info)?,
                Err(e) => {
                    self.record_error(id, &path, &message(&e))?;
                    control.processed.fetch_add(1, Ordering::Relaxed);
                }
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
            &confined(&managed, &format!("projects/{}/originals/{}.png", a.project_id, a.id))?,
            MAX_BYTES,
        )?;
        if &sha256_hex(&original) != hash {
            bail!("原始備份損壞：{}", a.path);
        }
        let deployed: Option<String> = rusqlite::OptionalExtension::optional(self.conn().query_row(
            "SELECT deployed FROM selections WHERE asset_id=?",
            [&a.id],
            |r| r.get::<_, Option<String>>(0),
        ))?
        .flatten();
        let Some(deployed) = deployed else { return Ok(hash.clone()) };
        let version: Option<String> = rusqlite::OptionalExtension::optional(self.conn().query_row(
            "SELECT hash FROM versions WHERE id=? AND asset_id=?",
            [&deployed, &a.id],
            |r| r.get(0),
        ))?;
        let Some(version) = version else { bail!("部署紀錄不完整") };
        let bytes = stable_read(
            &confined(&managed, &format!("projects/{}/versions/{deployed}.png", a.project_id))?,
            MAX_BYTES,
        )?;
        if sha256_hex(&bytes) != version {
            bail!("版本備份損壞");
        }
        Ok(sha256_hex(&catalog::encode(self.conn(), &a.project_id, &a.path, &bytes)?))
    }

    /// Compare the game folder with the catalog. Changes nothing; returns a token for
    /// [`Scanner::scan_commit`].
    pub fn scan_plan(&mut self, id: &str) -> Result<ScanPlan> {
        catalog::validate_game(self.conn(), id)?;
        let project = catalog::project(self.conn(), id)?;
        let assets = catalog::assets(self.conn(), id)?;
        let paths = list_game_images(Path::new(&project.root))?;
        let mut plan = ScanPlan { token: crate::new_id(), added: vec![], changed: vec![], missing: vec![] };
        let mut hashes = HashMap::new();
        let by_path: HashMap<&str, &Asset> = assets.iter().map(|a| (a.path.as_str(), a)).collect();
        for path in &paths {
            let current = sha256_hex(&stable_read(&confined(Path::new(&project.root), path)?, MAX_BYTES)?);
            match by_path.get(path.as_str()) {
                None => plan.added.push(path.clone()),
                Some(a) if !a.is_usable() || current != self.expected_hash(a)? => plan.changed.push(path.clone()),
                Some(_) => {}
            }
            hashes.insert(path.clone(), current);
        }
        plan.missing = assets.iter().filter(|a| !hashes.contains_key(&a.path)).map(|a| a.path.clone()).collect();
        let draft = ScanDraft { project_id: id.to_string(), root: project.root, hashes, plan: plan.clone() };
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
        let resume = !project.status.is_complete();
        if resume && (!draft.plan.changed.is_empty() || !draft.plan.missing.is_empty()) {
            bail!("已保存素材與來源不一致，不能續掃；基準保持不變");
        }
        let control = Arc::clone(&self.state.control);
        let _running = control.start("核對來源…");
        let result = self.commit_inner(id, &draft, resume);
        if result.is_err() && resume {
            self.set_status(id, ProjectStatus::Failed)?;
        }
        result
    }

    fn commit_inner(&self, id: &str, draft: &ScanDraft, resume: bool) -> Result<Project> {
        catalog::validate_game(self.conn(), id)?;
        let root = Path::new(&draft.root);
        let paths = list_game_images(root)?;
        for asset in catalog::assets(self.conn(), id)?.iter().filter(|a| a.is_usable()) {
            self.expected_hash(asset)?;
        }
        if paths.len() != draft.hashes.len() || paths.iter().any(|p| !draft.hashes.contains_key(p)) {
            bail!("來源清單已變更，請重新掃描確認");
        }
        for path in &paths {
            if Some(&sha256_hex(&stable_read(&confined(root, path)?, MAX_BYTES)?)) != draft.hashes.get(path) {
                bail!("來源已變更，請重新確認：{path}");
            }
        }
        if resume {
            self.set_status(id, ProjectStatus::Scanning)?;
        }
        let folder = confined(&self.managed()?, &format!("projects/{id}/originals"))?;
        let engine = catalog::project(self.conn(), id)?.engine;
        let key = catalog::codec(self.conn(), id)?.and_then(|c: Codec| c.key);
        let control = &self.state.control;
        for path in &draft.plan.added {
            if control.is_cancelled() {
                break;
            }
            control.set_current(path);
            let bytes = stable_read(&confined(root, path)?, MAX_BYTES)?;
            if Some(&sha256_hex(&bytes)) != draft.hashes.get(path) {
                bail!("新增來源已變更：{path}");
            }
            match inspect_image(path, engine, key.as_deref(), &bytes) {
                Ok(info) => self.store_original(id, &folder, path, &bytes, &info)?,
                Err(e) => {
                    self.record_error(id, path, &message(&e))?;
                    control.processed.fetch_add(1, Ordering::Relaxed);
                }
            }
        }
        let status = if resume && control.is_cancelled() {
            ProjectStatus::Cancelled
        } else if catalog::assets(self.conn(), id)?.iter().any(|a| a.error.is_some()) {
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
        if catalog::projects(self.conn())?.iter().any(|p| p.id != id && root_key(&p.root) == root_key(&root)) {
            bail!("此位置已有其他專案");
        }
        let assets = catalog::assets(self.conn(), id)?;
        if assets.is_empty() || assets.iter().any(|a| !a.is_usable()) {
            bail!("專案掃描不完整，無法安全重新連結");
        }
        let found = list_game_images_with(&game.root, |_| bail!("新位置含連結"))?;
        let found_set: HashSet<&str> = found.iter().map(String::as_str).collect();
        let known: HashSet<&str> = assets.iter().map(|a| a.path.as_str()).collect();
        let missing: Vec<&str> = assets.iter().map(|a| a.path.as_str()).filter(|p| !found_set.contains(p)).collect();
        if !missing.is_empty() {
            let added: Vec<&str> = found.iter().map(String::as_str).filter(|p| !known.contains(p)).collect();
            let list = |v: &[&str]| if v.is_empty() { "無".to_string() } else { v.join("、") };
            bail!("素材路徑清單與原專案不一致。缺少：{}；新增：{}", list(&missing), list(&added));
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
    use crate::testing::{GameSpec, PNG, Workspace, copy_dir, read};

    const SAME: &[(&str, &[u8])] = &[("img/pictures/same.png", PNG), ("img/faces/same.png", PNG)];

    #[test]
    fn identifies_engines_wrapped_or_not_without_running_code() {
        for (engine, wrapped) in [(Engine::MV, false), (Engine::MV, true), (Engine::MZ, false), (Engine::MZ, true)] {
            let mut w = Workspace::new();
            let selected = w.game("game", &GameSpec { engine, wrapped, images: SAME, ..Default::default() });
            assert_eq!(detect_game(&selected).unwrap().engine, engine);
            let p = w.scanner().create(&selected, "專案", true).unwrap();
            assert_eq!(p.status, ProjectStatus::Ready);
            let rows = w.assets(&p.id);
            assert_eq!(rows.iter().map(|a| a.path.as_str()).collect::<Vec<_>>(), ["img/faces/same.png", "img/pictures/same.png"]);
            let root = if wrapped { selected.join("www") } else { selected.clone() };
            assert_eq!(p.root, stored_root(&root).unwrap());
            assert!(!p.root.starts_with(r"\\?\"), "stored root must not be a verbatim path");
            for a in &rows {
                assert_eq!(read(&root.join(&a.path)), PNG);
                assert_eq!(read(&w.original_path(&p.id, &a.id)), PNG);
            }
        }
    }

    #[test]
    fn blocks_duplicate_location_and_keeps_original_after_external_change() {
        let mut w = Workspace::new();
        let selected = w.game("game", &GameSpec { engine: Engine::MV, wrapped: true, ..Default::default() });
        let p = w.scanner().create(&selected, "", true).unwrap();
        assert_eq!(p.name, "測試遊戲");
        let err = w.scanner().create(&selected.join("www"), "dup", true).unwrap_err();
        assert_eq!(err.to_string(), "這個遊戲位置已有專案，請開啟原專案");
        let a = &w.assets(&p.id)[0];
        fs::write(selected.join("www").join(&a.path), "external change").unwrap();
        assert_eq!(Some(catalog::original(&w.store.conn, &w.data, &a.id).unwrap().info.sha256), a.hash);
    }

    #[test]
    fn uses_the_entry_point_when_both_cores_remain() {
        for engine in [Engine::MV, Engine::MZ] {
            let mut w = Workspace::new();
            let g = w.game("game", &GameSpec { engine, ..Default::default() });
            let (other_file, other) = if engine == Engine::MV { ("rmmz_core.js", "MZ") } else { ("rpg_core.js", "MV") };
            fs::write(g.join("js").join(other_file), format!("Utils.RPGMAKER_NAME = '{other}';")).unwrap();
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
        let g = w.game("game", &GameSpec { engine: Engine::MV, ..Default::default() });
        fs::write(g.join("js/rmmz_core.js"), r#"Utils.RPGMAKER_NAME = "MZ";"#).unwrap();
        assert!(detect_game(&g).unwrap_err().to_string().contains("多個引擎"));
        fs::write(g.join("index.html"), r#"<script src="js/rpg_core.js"></script><script src="js/rmmz_core.js"></script>"#).unwrap();
        assert!(detect_game(&g).unwrap_err().to_string().contains("多個引擎"));
    }

    #[test]
    fn records_invalid_png_individually() {
        let mut w = Workspace::new();
        let g = w.game("game", &GameSpec { engine: Engine::MV, images: SAME, ..Default::default() });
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
        assert!(w.scanner().create(&g, "", false).unwrap_err().to_string().contains("確認"));
        fs::write(g.join("data/System.json"), r#"{"hasEncryptedImages":true}"#).unwrap();
        assert!(w.scanner().create(&g, "", true).unwrap_err().to_string().contains("加密"));
        assert!(catalog::projects(&w.store.conn).unwrap().is_empty());
    }

    #[test]
    #[cfg(windows)]
    fn skips_links_to_external_assets() {
        let mut w = Workspace::new();
        let g = w.game("game", &GameSpec { images: SAME, ..Default::default() });
        crate::testing::junction(&g.join("img/link"), &g.join("img/faces"));
        let p = w.scanner().create(&g, "", true).unwrap();
        let rows = w.assets(&p.id);
        assert!(rows.iter().find(|a| a.path == "img/link").unwrap().error.as_ref().unwrap().contains("連結"));
        assert_eq!(rows.iter().filter(|a| a.hash.is_some()).count(), 2);
        fs::remove_dir(g.join("img/link")).unwrap();
    }

    #[test]
    fn detects_backup_tampering() {
        let mut w = Workspace::new();
        let (p, _) = w.ready("game");
        let a = &w.assets(&p)[0];
        fs::write(w.original_path(&p, &a.id), "tampered").unwrap();
        assert!(catalog::original(&w.store.conn, &w.data, &a.id).unwrap_err().to_string().contains("備份損壞"));
    }

    #[test]
    fn reopening_marks_an_unfinished_scan_interrupted() {
        let mut w = Workspace::new();
        let (p, _) = w.ready("game");
        w.store.conn.execute("UPDATE projects SET status='scanning'", []).unwrap();
        ScanState::open(&w.store.conn).unwrap();
        assert_eq!(catalog::project(&w.store.conn, &p).unwrap().status, ProjectStatus::Interrupted);
        assert_eq!(w.assets(&p).len(), 2);
    }

    #[test]
    fn stops_after_cancellation_and_resumes_with_a_confirmed_scan() {
        let mut w = Workspace::new();
        let g = w.game("game", &GameSpec::default());
        for i in 0..150 {
            fs::write(g.join(format!("img/pictures/{i}.png")), PNG).unwrap();
        }
        // Cancel from another thread once the scan has made progress, as the UI would.
        let control = Arc::clone(&w.scan.control);
        let canceller = std::thread::spawn(move || {
            while control.progress().processed < 1 {
                std::thread::yield_now();
            }
            control.cancel();
        });
        let p = w.scanner().create(&g, "", true).unwrap();
        canceller.join().unwrap();
        assert_eq!(p.status, ProjectStatus::Cancelled);
        let saved = w.assets(&p.id);
        assert!(saved.len() < 152, "cancel should stop early");
        assert!(!w.scan.control.progress().running);
        let plan = w.scanner().scan_plan(&p.id).unwrap();
        assert_eq!(plan.added.len(), 152 - saved.len());
        let resumed = w.scanner().scan_commit(&p.id, &plan.token).unwrap();
        assert_eq!(resumed.status, ProjectStatus::Ready);
        let all = w.assets(&p.id);
        assert_eq!(all.len(), 152);
        for a in &saved {
            assert_eq!(all.iter().find(|x| x.id == a.id), Some(a));
        }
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
        assert!(w.scanner().scan_commit(&p, &plan.token).unwrap_err().to_string().contains("過期"));
    }

    #[test]
    fn refuses_a_stale_confirmation_and_does_not_duplicate() {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        fs::write(g.join("img/pictures/new.png"), PNG).unwrap();
        let plan = w.scanner().scan_plan(&p).unwrap();
        fs::write(g.join("img/pictures/new.png"), "changed").unwrap();
        assert!(w.scanner().scan_commit(&p, &plan.token).unwrap_err().to_string().contains("變更"));
        assert_eq!(w.assets(&p).len(), 2);
        fs::write(g.join("img/pictures/new.png"), PNG).unwrap();
        let token = w.scanner().scan_plan(&p).unwrap().token;
        w.scanner().scan_commit(&p, &token).unwrap();
        assert!(w.scanner().scan_plan(&p).unwrap().added.is_empty());
    }

    #[test]
    fn incomplete_project_resumes_after_move_and_blocks_early_apply() {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        w.store.conn.execute("UPDATE projects SET status='cancelled'", []).unwrap();
        fs::write(g.join("img/pictures/new.png"), PNG).unwrap();
        let moved = w.dir.0.join("moved");
        copy_dir(&g, &moved);
        w.scanner().relink(&p, &moved).unwrap();
        let err = w.operations().execute(&p, crate::operations::OperationKind::Apply, &[]).unwrap_err();
        assert!(err.to_string().contains("掃描尚未完成"));
        let token = w.scanner().scan_plan(&p).unwrap().token;
        assert_eq!(w.scanner().scan_commit(&p, &token).unwrap().status, ProjectStatus::Ready);
        let saved = w.assets(&p);
        assert_eq!(saved.len(), 3);
        fs::write(w.original_path(&p, &saved[0].id), "corrupt").unwrap();
        assert!(w.scanner().scan_plan(&p).unwrap_err().to_string().contains("損壞"));
    }

    #[test]
    fn offline_project_keeps_originals_and_refuses_game_writes() {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        fs::rename(&g, w.dir.0.join("moved")).unwrap();
        assert!(!catalog::availability(&w.store.conn, &p).online);
        let a = &w.assets(&p)[0];
        assert_eq!(catalog::original(&w.store.conn, &w.data, &a.id).unwrap().info.width, 8);
        assert!(w.operations().execute(&p, crate::operations::OperationKind::Apply, &[]).is_err());
    }

    #[test]
    fn relinks_an_identical_copy_and_rejects_changed_content() {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        let copy = w.dir.0.join("moved");
        copy_dir(&g, &copy);
        let before = w.assets(&p);
        w.scanner().relink(&p, &copy).unwrap();
        assert_eq!(catalog::project(&w.store.conn, &p).unwrap().root, stored_root(&copy).unwrap());
        assert_eq!(w.assets(&p), before);
        fs::write(g.join(&before[0].path), "different").unwrap();
        assert!(w.scanner().relink(&p, &g).unwrap_err().to_string().contains("不一致"));
        assert_eq!(catalog::project(&w.store.conn, &p).unwrap().root, stored_root(&copy).unwrap());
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
        assert_eq!(w.scanner().scan_plan(&p).unwrap().added, ["img/pictures/new.png"]);
        w.scanner().create(&g, "another", true).unwrap();
        assert!(w.scanner().relink(&p, &g).unwrap_err().to_string().contains("其他專案"));
    }

    #[test]
    fn encrypted_game_round_trips_through_scan_import_apply_restore() {
        use crate::testing::{EDIT, fixture_encode};
        for engine in [Engine::MV, Engine::MZ] {
            let mut w = Workspace::new();
            let g = w.game("game", &GameSpec { engine, encrypted: true, ..Default::default() });
            let wrong = if engine == Engine::MV { "img/faces/x.png_" } else { "img/faces/x.rpgmvp" };
            fs::write(g.join(wrong), fixture_encode(PNG)).unwrap();
            let p = w.scanner().create(&g, "", true).unwrap();
            assert_eq!(p.status, ProjectStatus::Warnings);
            let rows = w.assets(&p.id);
            assert_eq!(rows.iter().find(|a| a.path == wrong).unwrap().error.as_deref(), Some("加密副檔名與引擎不符"));
            let a = rows.into_iter().find(|a| a.is_usable()).unwrap();
            assert!(a.path.ends_with(engine.encrypted_extension()));
            assert_eq!(read(&w.original_path(&p.id, &a.id)), fixture_encode(PNG));
            assert_eq!(catalog::original(&w.store.conn, &w.data, &a.id).unwrap().png, PNG);
            let item = crate::versions::ImportItem {
                asset_id: a.id.clone(),
                bytes: EDIT.to_vec(),
                name: "e.png".into(),
                accepted: true,
                large_accepted: false,
            };
            w.versions().import_batch(&[item]).unwrap();
            w.operations().execute(&p.id, crate::operations::OperationKind::Apply, &[]).unwrap();
            assert_eq!(read(&g.join(&a.path)), fixture_encode(EDIT));
            // Errored assets are always listed as changed; the deployed one must not be.
            assert_eq!(w.scanner().scan_plan(&p.id).unwrap().changed, [wrong], "deployed bytes are expected");
            w.operations().execute(&p.id, crate::operations::OperationKind::Restore, std::slice::from_ref(&a.id)).unwrap();
            assert_eq!(read(&g.join(&a.path)), fixture_encode(PNG));
        }
    }
}
