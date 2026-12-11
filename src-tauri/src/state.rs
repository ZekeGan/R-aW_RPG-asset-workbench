//! Shell state: the core behind one lock, plus what must stay reachable while it is held.
//! Replaces `src/main/services.ts` and the guard part of `src/main/ipc/handlers.ts`.
//!
//! * Every command runs on a blocking worker thread, never on the UI thread.
//! * State-changing commands use `try_lock`: if another write (or a scan) holds the core,
//!   they fail at once with the same "busy" message as the TypeScript `taskBusy` flag.
//!   Reads wait for the lock instead.
//! * Scan progress and cancellation live outside the lock (atomics in `ScanControl`), so
//!   the UI can poll and cancel while a scan is running.
//! * Dialog texts are kept outside the lock too, so dialogs can open during a write.

use crate::scripted;
use raw_core::batch::BatchImports;
use raw_core::drafts::ProjectDrafts;
use raw_core::exporter::ConflictPolicy;
use raw_core::groups::Groups;
use raw_core::operations::Operations;
use raw_core::png::{MAX_PIXELS, image_size};
use raw_core::projects::Projects;
use raw_core::scan::{ScanControl, ScanState, Scanner};
use raw_core::store::Store;
use raw_core::versions::Versions;
use raw_core::write_guard::WriteGuard;
use raw_core::{Error, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, RwLock, TryLockError};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{
    DialogExt, MessageDialogButtons, MessageDialogKind, MessageDialogResult,
};

pub const BUSY: &str = "另有操作正在執行，請稍候";

/// Folder name under `%APPDATA%`. It is the original package name, kept so renaming the
/// package never orphans data; the Electron shell pins the same folder.
pub const DATA_FOLDER: &str = "rpg-image-tool-poc";

/// Shown when another copy already uses the data folder. Startup comes before the renderer
/// sends its locale, so the text carries all four languages.
pub const ALREADY_RUNNING: &str = "R-aW 已在執行，請使用已開啟的視窗。\nR-aW 已在运行，请使用已打开的窗口。\nR-aW is already running. Please use the open window.\nR-aW は既に起動しています。開いているウィンドウを使用してください。";

/// One running copy per data folder: two copies writing the same catalog could interleave
/// operations and backups. Returns `None` when another process holds the lock. The lock lives
/// as long as the returned file, and the system releases it when the process ends, even after
/// a crash, so a stale lock never blocks the next start.
pub fn lock_data(data: &Path) -> Result<Option<std::fs::File>> {
    std::fs::create_dir_all(data)?;
    let file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(data.join("instance.lock"))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(std::fs::TryLockError::Error(e)) => Err(e.into()),
    }
}

/// A replacement image staged on the detail page, waiting for confirmation.
pub struct Replacement {
    pub asset_id: String,
    pub bytes: Vec<u8>,
    pub name: String,
    pub large_accepted: bool,
}

/// Everything that needs exclusive access. Only reachable through [`Shared::core`].
pub struct Core {
    pub store: Store,
    pub data: PathBuf,
    pub scan: ScanState,
    pub guard: WriteGuard,
    pub drafts: ProjectDrafts,
    pub batch: BatchImports,
    pub replacements: HashMap<String, Replacement>,
    /// Cover token → (project id, image bytes).
    pub covers: HashMap<String, (String, Vec<u8>)>,
}

impl Core {
    pub fn versions(&self) -> Versions<'_> {
        Versions::new(&self.store, &self.data)
    }
    pub fn operations(&self) -> Operations<'_> {
        Operations::new(&self.store, &self.data)
    }
    pub fn groups(&self) -> Groups<'_> {
        Groups::new(&self.store)
    }
    pub fn projects(&self) -> Projects<'_> {
        Projects::new(&self.store, self.data.clone())
    }
    /// Borrows the store and data folder shared, and the scan state exclusively.
    pub fn scanner(&mut self) -> Scanner<'_> {
        Scanner::new(&self.store, &self.data, &mut self.scan)
    }
    /// Throws unless the asset's project accepts edits.
    pub fn assert_editable_asset(&self, asset_id: &str) -> Result<()> {
        let project = self.versions().asset(asset_id)?.project_id;
        raw_core::operations::assert_editable(&self.store.conn, &project)
    }
    /// Drop unsaved staged input (detail-page replacements and batch choices).
    pub fn discard_drafts(&mut self) {
        self.replacements.clear();
        self.batch.clear();
    }
}

pub struct Shared {
    core: Mutex<Core>,
    pub scan: Arc<ScanControl>,
    /// Translated dialog texts, keyed by the Traditional Chinese source text.
    texts: RwLock<HashMap<String, String>>,
    app: AppHandle,
    /// Close-guard flags (see `main.rs`).
    pub close_dialog: AtomicBool,
    pub discard_and_close: AtomicBool,
}

fn rule(message: impl Into<String>) -> Error {
    Error::Rule(message.into())
}

impl Shared {
    /// Open the data folder and the database. `consent` for batch imports needs the
    /// dialogs, which need `Shared`, so it is wired through a weak handle.
    pub fn open(app: &AppHandle, data: &Path) -> Result<Arc<Shared>> {
        std::fs::create_dir_all(data)?;
        let store = Store::open(&data.join("catalog.sqlite"))?;
        let scan = ScanState::open(&store.conn, data)?;
        let control = Arc::clone(&scan.control);
        let handle = app.clone();
        let batch = BatchImports::new(Box::new(move |bytes, name| {
            let shared = handle.state::<Arc<Shared>>();
            shared.confirm_large(bytes, name)
        }));
        let core = Core {
            guard: WriteGuard::open(data),
            store,
            data: data.to_path_buf(),
            scan,
            drafts: ProjectDrafts::default(),
            batch,
            replacements: HashMap::new(),
            covers: HashMap::new(),
        };
        // Projects 30 days in "Recently deleted" are purged now; failures wait for next start.
        core.projects().purge_expired();
        Ok(Arc::new(Shared {
            core: Mutex::new(core),
            scan: control,
            texts: RwLock::new(HashMap::new()),
            app: app.clone(),
            close_dialog: AtomicBool::new(false),
            discard_and_close: AtomicBool::new(false),
        }))
    }

    /// Wait for the core (reads).
    pub fn lock(&self) -> MutexGuard<'_, Core> {
        self.core
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Take the core only if nobody holds it (writes); `None` while busy.
    pub fn try_lock(&self) -> Option<MutexGuard<'_, Core>> {
        match self.core.try_lock() {
            Ok(core) => Some(core),
            Err(TryLockError::WouldBlock) => None,
            Err(TryLockError::Poisoned(poisoned)) => Some(poisoned.into_inner()),
        }
    }

    pub fn set_texts(&self, texts: HashMap<String, String>) {
        *self.texts.write().unwrap_or_else(|p| p.into_inner()) = texts;
    }

    /// Translate a dialog text; the source text is the fallback (Traditional Chinese).
    pub fn tr(&self, key: &str) -> String {
        let texts = self.texts.read().unwrap_or_else(|p| p.into_inner());
        texts.get(key).cloned().unwrap_or_else(|| key.to_string())
    }

    /// `tr` plus `{0}`, `{1}`… placeholders.
    pub fn tr_args(&self, key: &str, args: &[&dyn std::fmt::Display]) -> String {
        let mut text = self.tr(key);
        for (i, arg) in args.iter().enumerate() {
            text = text.replace(&format!("{{{i}}}"), &arg.to_string());
        }
        text
    }

    fn window(&self) -> Option<tauri::WebviewWindow> {
        self.app.get_webview_window("main")
    }

    /// Native folder picker; `None` when cancelled.
    pub fn pick_folder(&self, title: Option<&str>, create: bool) -> Option<PathBuf> {
        if let Some(answer) = scripted::answer("pick_folder", title.unwrap_or("")) {
            return (answer != "cancel").then(|| PathBuf::from(answer));
        }
        let mut dialog = self.app.dialog().file().set_can_create_directories(create);
        if let Some(title) = title {
            dialog = dialog.set_title(self.tr(title));
        }
        if let Some(window) = self.window() {
            dialog = dialog.set_parent(&window);
        }
        dialog
            .blocking_pick_folder()
            .and_then(|p| p.into_path().ok())
    }

    /// Native picker for one image (PNG, JPG or WebP); `None` when cancelled.
    pub fn pick_image(&self) -> Option<PathBuf> {
        if let Some(answer) = scripted::answer("pick_image", "") {
            return (answer != "cancel").then(|| PathBuf::from(answer));
        }
        let mut dialog = self.app.dialog().file().add_filter(
            self.tr("圖片（PNG、JPG、WebP）"),
            &["png", "jpg", "jpeg", "webp"],
        );
        if let Some(window) = self.window() {
            dialog = dialog.set_parent(&window);
        }
        dialog.blocking_pick_file().and_then(|p| p.into_path().ok())
    }

    fn message(&self, text: String) -> tauri_plugin_dialog::MessageDialogBuilder<tauri::Wry> {
        let mut dialog = self.app.dialog().message(text);
        if let Some(window) = self.window() {
            dialog = dialog.parent(&window);
        }
        dialog
    }

    /// Ask before decoding an image above the regular pixel limit. `Ok(false)` when it is
    /// within the limit; an error when the user declines.
    pub fn confirm_large(&self, bytes: &[u8], name: &str) -> Result<bool> {
        let size = image_size(bytes)?;
        if size.pixels <= MAX_PIXELS {
            return Ok(false);
        }
        let go = self.tr("繼續處理大圖");
        let detail = self.tr_args(
            "{0}\n{1} × {2}\n大圖處理可能使用較多記憶體與時間，將逐張處理並保留原檔。是否繼續？",
            &[&name, &size.width, &size.height],
        );
        let accepted = match scripted::answer("confirm_large", &detail) {
            Some(answer) => answer == "ok",
            None => {
                self.message(detail)
                    .title(self.tr("確認大圖處理"))
                    .kind(MessageDialogKind::Warning)
                    .buttons(MessageDialogButtons::OkCancelCustom(
                        go.clone(),
                        self.tr("取消"),
                    ))
                    .blocking_show_with_result()
                    == MessageDialogResult::Custom(go)
            }
        };
        if accepted {
            Ok(true)
        } else {
            Err(rule("已取消大圖處理"))
        }
    }

    /// Ask how to treat files that already exist at the export destination.
    pub fn ask_conflicts(&self, conflicts: &[String]) -> ConflictPolicy {
        if conflicts.is_empty() {
            return ConflictPolicy::Skip;
        }
        if let Some(answer) = scripted::answer("ask_conflicts", &conflicts.join("\n")) {
            return match answer.as_str() {
                "overwrite" => ConflictPolicy::Overwrite,
                "skip" => ConflictPolicy::Skip,
                _ => ConflictPolicy::Cancel,
            };
        }
        let (overwrite, skip) = (self.tr("覆蓋清單中的同名檔"), self.tr("略過同名"));
        let answer = self
            .message(conflicts.join("\n"))
            .title(self.tr_args("{0} 個同名檔案", &[&conflicts.len()]))
            .kind(MessageDialogKind::Warning)
            .buttons(MessageDialogButtons::YesNoCancelCustom(
                overwrite.clone(),
                skip.clone(),
                self.tr("取消"),
            ))
            .blocking_show_with_result();
        match answer {
            MessageDialogResult::Custom(label) if label == overwrite => ConflictPolicy::Overwrite,
            MessageDialogResult::Custom(label) if label == skip => ConflictPolicy::Skip,
            _ => ConflictPolicy::Cancel,
        }
    }

    /// Non-blocking dialogs for the close guard (called on the UI thread).
    pub fn notify(&self, text: &str) {
        if scripted::record("notify", text) {
            return;
        }
        self.message(self.tr(text)).show(|_| {});
    }

    pub fn ask_storage_close(&self, then: impl FnOnce(StorageCloseChoice) + Send + 'static) {
        if let Some(answer) = scripted::answer("ask_storage_close", "") {
            return then(match answer.as_str() {
                "retry" => StorageCloseChoice::Retry,
                "discard" => StorageCloseChoice::Discard,
                _ => StorageCloseChoice::Cancel,
            });
        }
        let (retry, discard) = (self.tr("重試"), self.tr("放棄未儲存變更並關閉"));
        self.message(self.tr(
            "重試儲存檢查，或放棄尚未保存的暫存輸入並關閉。未完成遊戲操作紀錄仍保留，關閉不代表已恢復。",
        ))
        .title(self.tr("儲存失敗尚未解除"))
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::YesNoCancelCustom(retry.clone(), discard.clone(), self.tr("取消")))
        .show_with_result(move |answer| {
            then(match answer {
                MessageDialogResult::Custom(label) if label == retry => StorageCloseChoice::Retry,
                MessageDialogResult::Custom(label) if label == discard => StorageCloseChoice::Discard,
                _ => StorageCloseChoice::Cancel,
            })
        });
    }

    pub fn show_error(&self, text: &str) {
        if scripted::record("show_error", text) {
            return;
        }
        self.message(text.to_string())
            .kind(MessageDialogKind::Error)
            .show(|_| {});
    }
}

pub enum StorageCloseChoice {
    Retry,
    Discard,
    Cancel,
}

/// Run a read on a worker thread; waits for the core.
pub async fn read<T, F>(shared: &Arc<Shared>, f: F) -> std::result::Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&Shared, &mut Core) -> Result<T> + Send + 'static,
{
    let shared = Arc::clone(shared);
    tauri::async_runtime::spawn_blocking(move || {
        let mut core = shared.lock();
        f(&shared, &mut core).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Like [`read`], but only `locked` runs under the core lock; `unlocked` then runs with its result
/// after the lock is released, so slow file and image work does not hold up other commands.
pub async fn read_then<S, T, F, G>(
    shared: &Arc<Shared>,
    locked: F,
    unlocked: G,
) -> std::result::Result<T, String>
where
    S: Send + 'static,
    T: Send + 'static,
    F: FnOnce(&Shared, &mut Core) -> Result<S> + Send + 'static,
    G: FnOnce(S) -> Result<T> + Send + 'static,
{
    let shared = Arc::clone(shared);
    tauri::async_runtime::spawn_blocking(move || {
        let found = {
            let mut core = shared.lock();
            locked(&shared, &mut core)
        };
        found.and_then(unlocked).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Run a write on a worker thread: refused while busy or while storage is failing; a
/// storage failure it causes locks later writes.
pub async fn write<T, F>(shared: &Arc<Shared>, f: F) -> std::result::Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&Shared, &mut Core) -> Result<T> + Send + 'static,
{
    let shared = Arc::clone(shared);
    tauri::async_runtime::spawn_blocking(move || {
        let Some(mut core) = shared.try_lock() else {
            return Err(BUSY.to_string());
        };
        core.guard.assert_writable().map_err(|e| e.to_string())?;
        let result = f(&shared, &mut core);
        if let Err(e) = &result {
            core.guard.record(e);
        }
        result.map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

pub fn invalid(message: &str) -> Error {
    rule(message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_folder_lock_admits_one_holder_and_frees_on_drop() {
        let dir = std::env::temp_dir().join(format!("raw-lock-{}", raw_core::new_id()));
        let first = lock_data(&dir).unwrap();
        assert!(first.is_some());
        assert!(
            lock_data(&dir).unwrap().is_none(),
            "a second holder is refused"
        );
        drop(first);
        assert!(
            lock_data(&dir).unwrap().is_some(),
            "free again once the holder is gone"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
