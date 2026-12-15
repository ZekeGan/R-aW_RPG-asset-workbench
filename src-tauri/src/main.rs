//! R-aW — RPG Asset Workbench, Tauri shell. Port of `src/main/index.ts`.

// No console window in release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod data_folder;
mod preview;
mod scripted;
mod state;

use state::{Shared, StorageCloseChoice};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use tauri::{Manager, WindowEvent};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

/// Holds the data-folder lock (see `data_folder::lock_data`) for the life of the app.
struct InstanceLock(#[allow(dead_code)] std::fs::File);

/// Closing never interrupts a write; a storage failure must be retried or discarded first.
fn guard_close(shared: &Arc<Shared>, window: &tauri::Window, api: &tauri::CloseRequestApi) {
    if shared.scan.progress().running {
        api.prevent_close();
        shared.scan.cancel();
        return;
    }
    let blocked = match shared.try_lock() {
        None => {
            api.prevent_close();
            shared.notify("操作尚未完成，請等待保存或恢復結束再關閉。");
            return;
        }
        Some(core) => core.guard.status().blocked,
    };
    if !blocked || shared.discard_and_close.load(Ordering::Relaxed) {
        return;
    }
    api.prevent_close();
    if shared.close_dialog.swap(true, Ordering::Relaxed) {
        return;
    }
    let (then_shared, window) = (Arc::clone(shared), window.clone());
    shared.ask_storage_close(move |choice| {
        let s = then_shared;
        match choice {
            StorageCloseChoice::Retry => {
                let failed = match s.try_lock() {
                    Some(mut core) => {
                        let state::Core { guard, store, .. } = &mut *core;
                        guard.retry(store).err().map(|e| e.to_string())
                    }
                    None => Some(state::BUSY.to_string()),
                };
                if let Some(error) = failed {
                    s.show_error(&error);
                }
            }
            StorageCloseChoice::Discard => {
                if let Some(mut core) = s.try_lock() {
                    core.discard_drafts();
                }
                s.discard_and_close.store(true, Ordering::Relaxed);
                let _ = window.close();
            }
            StorageCloseChoice::Cancel => {}
        }
        s.close_dialog.store(false, Ordering::Relaxed);
    });
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // `RAW_DATA_DIR` points tests and acceptance runs at a separate folder.
            let custom = std::env::var_os("RAW_DATA_DIR").map(std::path::PathBuf::from);
            let default_folder = custom.is_none();
            let opened = match custom {
                Some(dir) => data_folder::lock_data(&dir)?.map(|lock| (dir, lock)),
                None => data_folder::open_data(&app.path().data_dir()?)?,
            };
            // The window starts hidden (tauri.conf.json) and is shown only once this copy owns
            // the data folder; a second copy tells the user and quits without touching it.
            let Some((data, lock)) = opened else {
                let handle = app.handle().clone();
                app.dialog()
                    .message(state::ALREADY_RUNNING)
                    .title("R-aW")
                    .kind(MessageDialogKind::Info)
                    .show(move |_| handle.exit(0));
                return Ok(());
            };
            app.manage(InstanceLock(lock));
            if default_folder {
                let data = data.clone();
                std::thread::spawn(move || data_folder::clear_electron_caches(&data));
            }
            let shared = Shared::open(app.handle(), &data)?;
            app.manage(Arc::clone(&shared));
            if let Some(window) = app.get_webview_window("main") {
                window.show()?;
                let (s, w) = (shared, window.as_ref().window());
                window.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        guard_close(&s, &w, api);
                    }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::catalog_projects,
            commands::catalog_availability,
            commands::catalog_assets,
            commands::catalog_preview,
            commands::catalog_progress,
            commands::catalog_cancel,
            commands::catalog_scan_plan,
            commands::catalog_scan_commit,
            commands::catalog_choose,
            commands::catalog_check_drop,
            commands::catalog_choose_dropped,
            commands::catalog_create,
            commands::version_state,
            commands::version_drop,
            commands::version_choose,
            commands::version_commit,
            commands::version_discard,
            commands::version_preview,
            commands::version_select,
            commands::version_remove,
            commands::version_export,
            commands::operation_list,
            commands::operation_execute,
            commands::operation_recover,
            commands::manager_locale,
            commands::manager_groups,
            commands::manager_cover,
            commands::manager_cover_discard,
            commands::manager_cover_choose,
            commands::manager_project_save,
            commands::manager_project_delete,
            commands::manager_project_trash,
            commands::manager_project_restore,
            commands::manager_trashed,
            commands::manager_group_create,
            commands::manager_group_rename,
            commands::manager_group_change,
            commands::manager_states,
            commands::manager_batch_choose,
            commands::manager_batch_drop,
            commands::manager_batch_inspect,
            commands::manager_batch_preview,
            commands::manager_batch_commit,
            commands::manager_batch_discard,
            commands::manager_relink,
            commands::manager_full_preview,
            commands::manager_storage,
            commands::manager_retry,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start R-aW");
}
