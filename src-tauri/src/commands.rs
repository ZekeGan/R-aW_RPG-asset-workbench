//! Tauri commands, one per bridge call of `src/shared/tauri-bridge.ts` (the former Electron IPC channels).
//!
//! Errors are returned as the untranslated Traditional Chinese source text; the renderer
//! bridge translates them with `t()`.
//! Argument shapes are checked by serde; a wrong type is rejected before the command runs.

use crate::preview::{Preview, full, stored_thumbnail, thumbnail};
use crate::state::{BUSY, Core, Replacement, Shared, invalid, read, read_then, write};
use raw_core::batch::{BatchFile, Pairing};
use raw_core::catalog::{self, Availability};
use raw_core::codec::png_path;
use raw_core::drafts::{DropCheck, ProjectDraft, check_drop};
use raw_core::exporter::{ConflictPolicy, ExportResult, ExportSource, Exporter};
use raw_core::fs::stable_read;
use raw_core::groups::GroupAction;
use raw_core::model::{Asset, Group, Project, ProjectStatus};
use raw_core::operations::{Operation, OperationKind, assert_editable};
use raw_core::png::{MAX_BYTES, validate_png};
use raw_core::projects::{CoverChange, CoverSource, TrashedProject};
use raw_core::scan::{ScanPlan, ScanProgress};
use raw_core::upload::{Upload, conversion_note, upload};
use raw_core::versions::{ImportItem, VersionState};
use raw_core::write_guard::StorageHealth;
use raw_core::{Result, new_id};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::State;

type Reply<T> = std::result::Result<T, String>;
type App<'a> = State<'a, Arc<Shared>>;

/// `ImportDraft` in contracts.ts.
#[derive(Serialize)]
pub struct ImportDraft {
    token: String,
    preview: Preview,
    differences: Vec<String>,
}

#[derive(Serialize)]
pub struct CoverDraft {
    token: String,
    preview: Preview,
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn base_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Read a chosen replacement image, confirm large sizes, and stage it as a draft.
fn stage_replacement(s: &Shared, c: &mut Core, asset_id: &str, path: &Path) -> Result<ImportDraft> {
    // JPG and WebP become PNG here; everything after sees an ordinary PNG.
    let Upload {
        png: bytes,
        name,
        converted_from,
    } = upload(stable_read(path, MAX_BYTES)?, &file_name(path))?;
    let large_accepted = s.confirm_large(&bytes, &name)?;
    let mut checked = c
        .versions()
        .check(asset_id, &bytes, &name, large_accepted)?;
    if let Some(from) = converted_from {
        checked.differences.insert(0, conversion_note(from));
    }
    let preview = thumbnail(checked.info, &bytes)?;
    let token = new_id();
    c.replacements.clear();
    c.replacements.insert(
        token.clone(),
        Replacement {
            asset_id: asset_id.into(),
            bytes,
            name,
            large_accepted,
        },
    );
    Ok(ImportDraft {
        token,
        preview,
        differences: checked.differences,
    })
}

fn original_preview(c: &Core, asset_id: &str) -> Result<Preview> {
    let original = catalog::original(&c.store.conn, &c.data, asset_id)?;
    thumbnail(original.info, &original.png)
}

// ---- catalog ----

#[tauri::command]
pub async fn catalog_projects(app: App<'_>) -> Reply<Vec<Project>> {
    // Projects in "Recently deleted" are listed separately (`manager_trashed`).
    read(&app, |_, c| {
        Ok(catalog::projects(&c.store.conn)?
            .into_iter()
            .filter(|p| p.status != ProjectStatus::Trashed)
            .collect())
    })
    .await
}

#[tauri::command]
pub async fn catalog_availability(app: App<'_>, id: String) -> Reply<Availability> {
    read(&app, move |_, c| {
        Ok(catalog::availability(&c.store.conn, &id))
    })
    .await
}

#[tauri::command]
pub async fn catalog_assets(app: App<'_>, id: String) -> Reply<Vec<Asset>> {
    read(&app, move |_, c| catalog::assets(&c.store.conn, &id)).await
}

#[tauri::command]
pub async fn catalog_preview(app: App<'_>, id: String) -> Reply<Preview> {
    read(&app, move |_, c| original_preview(c, &id)).await
}

/// No lock: progress is readable while a scan holds the core.
#[tauri::command]
pub fn catalog_progress(app: App<'_>) -> ScanProgress {
    app.scan.progress()
}

#[tauri::command]
pub fn catalog_cancel(app: App<'_>) {
    app.scan.cancel();
}

#[tauri::command]
pub async fn catalog_scan_plan(app: App<'_>, id: String) -> Reply<ScanPlan> {
    write(&app, move |_, c| {
        assert_editable(&c.store.conn, &id)?;
        c.scanner().scan_plan(&id)
    })
    .await
}

#[tauri::command]
pub async fn catalog_scan_commit(app: App<'_>, id: String, token: String) -> Reply<Project> {
    write(&app, move |_, c| {
        assert_editable(&c.store.conn, &id)?;
        c.scanner().scan_commit(&id, &token)
    })
    .await
}

#[tauri::command]
pub async fn catalog_choose(app: App<'_>) -> Reply<Option<ProjectDraft>> {
    write(&app, |s, c| {
        c.drafts.clear();
        match s.pick_folder(None, false) {
            Some(folder) => c.drafts.choose(&folder).map(Some),
            None => Ok(None),
        }
    })
    .await
}

/// What dropping these paths on the project list would do; checked while the drag is still
/// over the window. The renderer passes the native paths of the Tauri drag event, as for
/// `version_drop`. Read-only.
#[tauri::command]
pub async fn catalog_check_drop(app: App<'_>, paths: Vec<String>) -> Reply<DropCheck> {
    read(&app, move |_, c| check_drop(&c.store.conn, &paths)).await
}

/// A dropped folder (or a file inside a game) becomes the creation candidate, like a folder
/// picked in the dialog. Nothing is written until `catalog_create`.
#[tauri::command]
pub async fn catalog_choose_dropped(app: App<'_>, path: String) -> Reply<ProjectDraft> {
    write(&app, move |_, c| c.drafts.choose_dropped(Path::new(&path))).await
}

#[tauri::command]
pub async fn catalog_create(
    app: App<'_>,
    token: String,
    name: String,
    confirmed: bool,
) -> Reply<Project> {
    write(&app, move |_, c| {
        if !confirmed {
            return Err(invalid("請先確認未修改來源"));
        }
        let root = c.drafts.consume(&token)?;
        c.scanner().create(&root, &name, confirmed)
    })
    .await
}

// ---- versions ----

#[tauri::command]
pub async fn version_state(app: App<'_>, id: String) -> Reply<VersionState> {
    read(&app, move |_, c| c.versions().state(&id)).await
}

/// The renderer passes the paths of the files dropped on the window.
#[tauri::command]
pub async fn version_drop(app: App<'_>, id: String, paths: Vec<String>) -> Reply<ImportDraft> {
    write(&app, move |s, c| {
        let [path] = paths.as_slice() else {
            return Err(invalid("詳細頁只接受一張圖片"));
        };
        if path.is_empty() {
            return Err(invalid("詳細頁只接受一張圖片"));
        }
        c.assert_editable_asset(&id)?;
        stage_replacement(s, c, &id, Path::new(path))
    })
    .await
}

#[tauri::command]
pub async fn version_choose(app: App<'_>, id: String) -> Reply<Option<ImportDraft>> {
    write(&app, move |s, c| {
        c.versions().asset(&id)?;
        match s.pick_image() {
            Some(path) => stage_replacement(s, c, &id, &path).map(Some),
            None => Ok(None),
        }
    })
    .await
}

#[tauri::command]
pub async fn version_commit(app: App<'_>, token: String, accepted: bool) -> Reply<VersionState> {
    write(&app, move |_, c| {
        let Some(draft) = c.replacements.get(&token) else {
            return Err(invalid("匯入預覽已過期，請重新選圖"));
        };
        c.assert_editable_asset(&draft.asset_id)?;
        let item = ImportItem {
            asset_id: draft.asset_id.clone(),
            bytes: draft.bytes.clone(),
            name: draft.name.clone(),
            accepted,
            large_accepted: draft.large_accepted,
        };
        let state = c.versions().import_batch(&[item])?.remove(0);
        c.replacements.remove(&token);
        Ok(state)
    })
    .await
}

#[tauri::command]
pub async fn version_discard(app: App<'_>, token: String) -> Reply<()> {
    read(&app, move |_, c| {
        c.replacements.remove(&token);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn version_preview(app: App<'_>, id: String, version: Option<String>) -> Reply<Preview> {
    // Only the lookup holds the core lock; reading, verifying and shrinking run outside it,
    // several at a time (see `preview::gated`).
    read_then(
        &app,
        move |_, c| {
            let v = c.versions();
            Ok((
                v.source(&id, version.as_deref())?,
                png_path(&v.asset(&id)?.path),
            ))
        },
        |(source, name)| stored_thumbnail(source, name),
    )
    .await
}

#[tauri::command]
pub async fn version_select(
    app: App<'_>,
    id: String,
    version: Option<String>,
) -> Reply<VersionState> {
    write(&app, move |_, c| {
        c.assert_editable_asset(&id)?;
        c.versions().select(&id, version.as_deref())
    })
    .await
}

#[tauri::command]
pub async fn version_remove(
    app: App<'_>,
    id: String,
    version: String,
    cancel_active: Option<bool>,
) -> Reply<VersionState> {
    write(&app, move |_, c| {
        c.assert_editable_asset(&id)?;
        c.versions()
            .remove(&id, &version, cancel_active.unwrap_or(false))
    })
    .await
}

#[tauri::command]
pub async fn version_export(
    app: App<'_>,
    ids: Vec<String>,
    source: ExportSource,
) -> Reply<Option<ExportResult>> {
    write(&app, move |s, c| {
        let Some(folder) = s.pick_folder(None, true) else {
            return Ok(None);
        };
        let versions = c.versions();
        let exporter = Exporter::new(&versions, &c.data);
        let plan = exporter.prepare(&ids, source, &folder)?;
        let policy: ConflictPolicy = s.ask_conflicts(&plan.conflicts);
        Ok(Some(exporter.run(&plan, policy)))
    })
    .await
}

// ---- game operations ----

#[tauri::command]
pub async fn operation_list(app: App<'_>, id: String) -> Reply<Vec<Operation>> {
    read(&app, move |_, c| c.operations().list(&id)).await
}

#[tauri::command]
pub async fn operation_execute(
    app: App<'_>,
    id: String,
    kind: OperationKind,
    ids: Vec<String>,
    confirmed: bool,
) -> Reply<Operation> {
    write(&app, move |_, c| {
        if !confirmed {
            return Err(invalid("請確認操作清單"));
        }
        c.operations().execute(&id, kind, &ids)
    })
    .await
}

#[tauri::command]
pub async fn operation_recover(
    app: App<'_>,
    id: String,
    operation_id: String,
    confirmed: bool,
) -> Reply<Operation> {
    write(&app, move |_, c| {
        if !confirmed {
            return Err(invalid("請確認恢復"));
        }
        c.operations().recover(&id, &operation_id)
    })
    .await
}

// ---- project manager ----

/// Store the dialog texts for a locale. The renderer translates them with its own `t()`,
/// so the Rust side needs no copy of the message tables.
#[tauri::command]
pub fn manager_locale(app: App<'_>, locale: String, texts: HashMap<String, String>) -> Reply<()> {
    if !["zh-Hant", "zh-Hans", "en", "ja"].contains(&locale.as_str()) {
        return Err("Invalid locale".into());
    }
    if app.try_lock().is_none() {
        return Err(BUSY.into());
    }
    app.set_texts(texts);
    Ok(())
}

#[tauri::command]
pub async fn manager_groups(app: App<'_>, id: String) -> Reply<Vec<Group>> {
    read(&app, move |_, c| c.groups().list(&id)).await
}

#[tauri::command]
pub async fn manager_cover(app: App<'_>, id: String) -> Reply<Option<Preview>> {
    read(&app, move |_, c| {
        Ok(match c.projects().cover(&id)? {
            None => None,
            Some(CoverSource::Custom(bytes)) => Some(thumbnail(
                validate_png(&bytes, "專案封面.png", false)?,
                &bytes,
            )?),
            Some(CoverSource::Asset(asset)) => Some(original_preview(c, &asset)?),
        })
    })
    .await
}

#[tauri::command]
pub async fn manager_cover_discard(app: App<'_>) -> Reply<()> {
    write(&app, |_, c| {
        c.covers.clear();
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn manager_cover_choose(app: App<'_>, id: String) -> Reply<Option<CoverDraft>> {
    write(&app, move |s, c| {
        if !catalog::projects(&c.store.conn)?.iter().any(|p| p.id == id) {
            return Err(invalid("專案不存在"));
        }
        assert_editable(&c.store.conn, &id)?;
        let Some(path) = s.pick_image() else {
            return Ok(None);
        };
        let Upload {
            png: bytes, name, ..
        } = upload(stable_read(&path, MAX_BYTES)?, &file_name(&path))?;
        let preview = thumbnail(validate_png(&bytes, &name, false)?, &bytes)?;
        let token = new_id();
        c.covers.clear();
        c.covers.insert(token.clone(), (id, bytes));
        Ok(Some(CoverDraft { token, preview }))
    })
    .await
}

/// `cover` is `{ kind: 'keep' | 'reset' } | { kind: 'asset', id } | { kind: 'import', token }`.
#[tauri::command]
pub async fn manager_project_save(
    app: App<'_>,
    id: String,
    name: String,
    cover: Value,
) -> Reply<Project> {
    write(&app, move |_, c| {
        let field = |key: &str| cover.get(key).and_then(Value::as_str);
        let change = match field("kind") {
            Some("keep") => CoverChange::Keep,
            Some("reset") => CoverChange::Reset,
            Some("asset") => {
                let Some(asset) = field("id") else {
                    return Err(invalid("封面參數無效"));
                };
                if c.versions().asset(asset)?.project_id != id {
                    return Err(invalid("素材不屬於此專案"));
                }
                CoverChange::Set(c.versions().bytes(asset, None)?)
            }
            Some("import") => {
                let Some(token) = field("token") else {
                    return Err(invalid("封面參數無效"));
                };
                match c.covers.get(token) {
                    Some((project, bytes)) if *project == id => CoverChange::Set(bytes.clone()),
                    _ => return Err(invalid("封面預覽已過期，請重新選圖")),
                }
            }
            _ => return Err(invalid("封面參數無效")),
        };
        let saved = c.projects().save(&id, &name, change)?;
        c.covers.clear();
        Ok(saved)
    })
    .await
}

/// Move a project to "Recently deleted" (no confirmation: it can be restored).
#[tauri::command]
pub async fn manager_project_trash(app: App<'_>, id: String) -> Reply<()> {
    write(&app, move |_, c| {
        c.projects().trash(&id)?;
        c.discard_drafts();
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn manager_project_restore(app: App<'_>, id: String) -> Reply<Project> {
    write(&app, move |_, c| c.projects().restore(&id)).await
}

#[tauri::command]
pub async fn manager_trashed(app: App<'_>) -> Reply<Vec<TrashedProject>> {
    read(&app, |_, c| c.projects().trashed()).await
}

#[tauri::command]
pub async fn manager_project_delete(
    app: App<'_>,
    id: String,
    confirmed: bool,
    abandon_recovery: bool,
) -> Reply<()> {
    write(&app, move |_, c| {
        c.projects().remove(&id, confirmed, abandon_recovery)?;
        c.discard_drafts();
        c.covers.clear();
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn manager_group_create(app: App<'_>, id: String, name: String) -> Reply<Vec<Group>> {
    write(&app, move |_, c| {
        assert_editable(&c.store.conn, &id)?;
        c.groups().create(&id, &name)
    })
    .await
}

#[tauri::command]
pub async fn manager_group_rename(
    app: App<'_>,
    project: String,
    id: String,
    name: String,
) -> Reply<Vec<Group>> {
    write(&app, move |_, c| {
        assert_editable(&c.store.conn, &project)?;
        c.groups().rename(&project, &id, &name)
    })
    .await
}

#[tauri::command]
pub async fn manager_group_change(
    app: App<'_>,
    project: String,
    id: String,
    action: String,
    ids: Vec<String>,
) -> Reply<Vec<Group>> {
    write(&app, move |_, c| {
        let action = match action.as_str() {
            "add" => GroupAction::Add,
            "remove" => GroupAction::Remove,
            "delete" => GroupAction::Delete,
            _ => return Err(invalid("參數無效")),
        };
        assert_editable(&c.store.conn, &project)?;
        c.groups().change(&project, &id, action, &ids)
    })
    .await
}

#[tauri::command]
pub async fn manager_states(app: App<'_>, id: String) -> Reply<HashMap<String, VersionState>> {
    read(&app, move |_, c| {
        let versions = c.versions();
        catalog::assets(&c.store.conn, &id)?
            .into_iter()
            .filter(|a| a.error.is_none())
            .map(|a| Ok((a.id.clone(), versions.state(&a.id)?)))
            .collect()
    })
    .await
}

#[tauri::command]
pub async fn manager_batch_choose(app: App<'_>, id: String) -> Reply<Option<Vec<BatchFile>>> {
    write(&app, move |s, c| {
        assert_editable(&c.store.conn, &id)?;
        let Some(folder) =
            s.pick_folder(Some("選擇匯入資料夾（內含 img 相對路徑可自動配對）"), false)
        else {
            return Ok(None);
        };
        let Core {
            store, data, batch, ..
        } = c;
        let versions = raw_core::versions::Versions::new(store, data);
        batch.choose(&versions, &id, &folder).map(Some)
    })
    .await
}

#[tauri::command]
pub async fn manager_batch_drop(
    app: App<'_>,
    id: String,
    paths: Vec<String>,
) -> Reply<Vec<BatchFile>> {
    write(&app, move |_, c| {
        assert_editable(&c.store.conn, &id)?;
        let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
        let Core {
            store, data, batch, ..
        } = c;
        batch.choose_files(&raw_core::versions::Versions::new(store, data), &id, &paths)
    })
    .await
}

#[tauri::command]
pub async fn manager_batch_inspect(app: App<'_>, token: String, id: String) -> Reply<ImportDraft> {
    // A read, not a write: it changes nothing, so it waits for the core like the thumbnails that load
    // next to it, instead of failing with "busy" when one of them holds the lock. The thumbnail is
    // made after the lock is released.
    read_then(
        &app,
        move |_, c| {
            let inspection = c.batch.inspect(&c.versions(), &token, &id)?;
            let bytes = c.batch.bytes(&token)?;
            Ok((token, inspection, bytes))
        },
        |(token, inspection, bytes)| {
            let preview = thumbnail(inspection.checked.info, &bytes)?;
            Ok(ImportDraft {
                token,
                preview,
                differences: inspection.checked.differences,
            })
        },
    )
    .await
}

#[tauri::command]
pub async fn manager_batch_preview(app: App<'_>, token: String, full_size: bool) -> Reply<Preview> {
    read(&app, move |_, c| {
        let info = c.batch.preview(&token)?;
        let bytes = c.batch.bytes(&token)?;
        if full_size {
            Ok(full(info, &bytes))
        } else {
            thumbnail(info, &bytes)
        }
    })
    .await
}

#[tauri::command]
pub async fn manager_batch_commit(app: App<'_>, id: String, items: Vec<Pairing>) -> Reply<()> {
    write(&app, move |_, c| {
        assert_editable(&c.store.conn, &id)?;
        let Core {
            store, data, batch, ..
        } = c;
        batch.commit(&raw_core::versions::Versions::new(store, data), &id, &items)
    })
    .await
}

#[tauri::command]
pub async fn manager_batch_discard(app: App<'_>) -> Reply<()> {
    write(&app, |_, c| {
        c.batch.clear();
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn manager_relink(app: App<'_>, id: String) -> Reply<Option<Project>> {
    write(&app, move |s, c| {
        assert_editable(&c.store.conn, &id)?;
        match s.pick_folder(None, false) {
            Some(folder) => c.scanner().relink(&id, &folder).map(Some),
            None => Ok(None),
        }
    })
    .await
}

#[tauri::command]
pub async fn manager_full_preview(
    app: App<'_>,
    id: String,
    version: Option<String>,
) -> Reply<Preview> {
    read(&app, move |_, c| {
        let v = c.versions();
        let bytes = v.bytes(&id, version.as_deref())?;
        let name = png_path(base_name(&v.asset(&id)?.path));
        Ok(full(
            validate_png(&bytes, &name, version.is_some())?,
            &bytes,
        ))
    })
    .await
}

#[tauri::command]
pub async fn manager_storage(app: App<'_>) -> Reply<StorageHealth> {
    read(&app, |_, c| Ok(c.guard.status())).await
}

#[tauri::command]
pub async fn manager_retry(app: App<'_>) -> Reply<StorageHealth> {
    let shared = Arc::clone(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let Some(mut core) = shared.try_lock() else {
            return Err("請等候目前操作結束".to_string());
        };
        let Core { guard, store, .. } = &mut *core;
        guard.retry(store).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}
