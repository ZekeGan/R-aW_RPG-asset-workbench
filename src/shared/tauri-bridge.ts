/**
 * `api` wraps the Rust commands (src-tauri/src/commands.rs): `api.catalog`, `api.versions`,
 * `api.operations`, `api.manager` and `api.shell`. The components only talk to these objects, an
 * interface kept from the former Electron preload (where they were globals on `window`).
 *
 * - Errors come back as untranslated source text and are translated here with `t()`.
 * - Dialogs open in Rust; their texts are translated here and sent with `setLocale`.
 * - Tauri delivers dropped files as native paths, not as DOM drop events. They are replayed as
 *   synthetic drag events on the element under the cursor, carrying placeholder `File`s whose
 *   real paths are remembered, so the existing onDrop handlers keep working.
 */
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { getLocale, setLocale, t, type Locale } from '../i18n';
import type {
  CatalogBridge,
  ManagerBridge,
  OperationBridge,
  Result,
  VersionBridge,
  WindowBridge,
} from './contracts';

/** Texts the Rust dialogs show; keys are the Traditional Chinese sources. */
const DIALOG_TEXTS = [
  '圖片（PNG、JPG、WebP）',
  '確認大圖處理',
  '{0}\n{1} × {2}\n大圖處理可能使用較多記憶體與時間，將逐張處理並保留原檔。是否繼續？',
  '取消',
  '繼續處理大圖',
  '{0} 個同名檔案',
  '略過同名',
  '覆蓋清單中的同名檔',
  '選擇匯入資料夾（內含 img 相對路徑可自動配對）',
  '操作尚未完成，請等待保存或恢復結束再關閉。',
  '儲存失敗尚未解除',
  '重試儲存檢查，或放棄尚未保存的暫存輸入並關閉。未完成遊戲操作紀錄仍保留，關閉不代表已恢復。',
  '重試',
  '放棄未儲存變更並關閉',
];

async function call<T>(command: string, args?: Record<string, unknown>): Promise<Result<T>> {
  try {
    return { ok: true, value: await invoke<T>(command, args) };
  } catch (e) {
    return { ok: false, error: typeof e === 'string' ? t(e) : t('操作失敗') };
  }
}

// ---- dropped files ----
const droppedPaths = new WeakMap<File, string>();

function paths(files: File[]): string[] | null {
  const result = files.map((f) => droppedPaths.get(f));
  return result.every((p): p is string => typeof p === 'string') ? result : null;
}

function transfer(list: string[]) {
  const data = new DataTransfer();
  for (const path of list) {
    const file = new File([], path.split(/[\\/]/).pop() ?? path, { type: 'image/png' });
    droppedPaths.set(file, path);
    data.items.add(file);
  }
  return data;
}

let dragPaths: string[] = [];
let dragTarget: Element | null = null;

function replay(type: string, position: { x: number; y: number }) {
  const ratio = window.devicePixelRatio || 1;
  const target = document.elementFromPoint(position.x / ratio, position.y / ratio) ?? document.body;
  if (type !== 'drop' && dragTarget && dragTarget !== target) {
    dragTarget.dispatchEvent(new DragEvent('dragleave', { bubbles: true }));
  }
  if (type === 'dragover' && dragTarget !== target) {
    target.dispatchEvent(
      new DragEvent('dragenter', {
        bubbles: true,
        cancelable: true,
        dataTransfer: transfer(dragPaths),
      }),
    );
  }
  dragTarget = type === 'drop' ? null : target;
  target.dispatchEvent(
    new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: transfer(dragPaths) }),
  );
}

void getCurrentWebview().onDragDropEvent(({ payload }) => {
  if (payload.type === 'enter') {
    dragPaths = payload.paths;
    replay('dragover', payload.position);
  } else if (payload.type === 'over') replay('dragover', payload.position);
  else if (payload.type === 'drop') {
    dragPaths = payload.paths;
    replay('drop', payload.position);
    dragPaths = [];
  } else {
    dragTarget?.dispatchEvent(new DragEvent('dragleave', { bubbles: true }));
    dragTarget = null;
    dragPaths = [];
  }
});

// ---- bridges ----
const catalog: CatalogBridge = {
  availability: (id) => call('catalog_availability', { id }),
  scanPlan: (id) => call('catalog_scan_plan', { id }),
  scanCommit: (id, token) => call('catalog_scan_commit', { id, token }),
  projects: () => call('catalog_projects'),
  choose: () => call('catalog_choose'),
  checkDrop: async (files) => {
    const list = paths(files);
    return list
      ? call('catalog_check_drop', { paths: list })
      : { ok: true, value: { kind: 'many' } };
  },
  chooseDropped: async (files) => {
    const list = paths(files);
    if (!list || list.length !== 1) return { ok: false, error: t('一次只能拖入一個遊戲') };
    return call('catalog_choose_dropped', { path: list[0] });
  },
  create: (token, name, confirmed) => call('catalog_create', { token, name, confirmed }),
  assets: (id) => call('catalog_assets', { id }),
  preview: (id) => call('catalog_preview', { id }),
  progress: () => call('catalog_progress'),
  cancel: () => call('catalog_cancel'),
};

const versions: VersionBridge = {
  drop: async (id, files) => {
    const list = paths(files);
    return list
      ? call('version_drop', { id, paths: list })
      : { ok: false, error: t('詳細頁只接受一張圖片') };
  },
  state: (id) => call('version_state', { id }),
  choose: (id) => call('version_choose', { id }),
  commit: (token, accepted) => call('version_commit', { token, accepted }),
  discard: (token) => call('version_discard', { token }),
  preview: (id, version) => call('version_preview', { id, version }),
  select: (id, version) => call('version_select', { id, version }),
  remove: (id, version, cancelActive = false) =>
    call('version_remove', { id, version, cancelActive }),
  export: (ids, source) => call('version_export', { ids, source }),
};

const operations: OperationBridge = {
  list: (id) => call('operation_list', { id }),
  execute: (id, kind, ids, confirmed) => call('operation_execute', { id, kind, ids, confirmed }),
  recover: (id, operationId, confirmed) =>
    call('operation_recover', { id, operationId, confirmed }),
};

const manager: ManagerBridge = {
  setLocale: async (locale: Locale) => {
    const previous = getLocale();
    setLocale(locale);
    const texts = Object.fromEntries(DIALOG_TEXTS.map((key) => [key, t(key)]));
    const result = await call<void>('manager_locale', { locale, texts });
    if (!result.ok) setLocale(previous);
    return result;
  },
  previewBatch: (token, full = false) => call('manager_batch_preview', { token, fullSize: full }),
  cover: (id) => call('manager_cover', { id }),
  chooseCover: (id) => call('manager_cover_choose', { id }),
  discardCover: () => call('manager_cover_discard'),
  saveProject: (id, name, cover) => call('manager_project_save', { id, name, cover }),
  trashProject: (id) => call('manager_project_trash', { id }),
  restoreProject: (id) => call('manager_project_restore', { id }),
  trashed: () => call('manager_trashed'),
  deleteProject: (id, confirmed, abandonRecovery) =>
    call('manager_project_delete', { id, confirmed, abandonRecovery }),
  dropBatch: async (id, files) => {
    const list = paths(files);
    return list
      ? call('manager_batch_drop', { id, paths: list })
      : { ok: false, error: t('拖放參數無效') };
  },
  storage: () => call('manager_storage'),
  retryStorage: () => call('manager_retry'),
  groups: (id) => call('manager_groups', { id }),
  createGroup: (id, name) => call('manager_group_create', { id, name }),
  renameGroup: (project, id, name) => call('manager_group_rename', { project, id, name }),
  changeGroup: (project, id, action, ids) =>
    call('manager_group_change', { project, id, action, ids }),
  states: (id) => call('manager_states', { id }),
  chooseBatch: (id) => call('manager_batch_choose', { id }),
  inspectBatch: (token, id) => call('manager_batch_inspect', { token, id }),
  commitBatch: (id, items) => call('manager_batch_commit', { id, items }),
  discardBatch: () => call('manager_batch_discard'),
  relink: (id) => call('manager_relink', { id }),
  fullPreview: (id, version) => call('manager_full_preview', { id, version }),
};

// Closing goes through the same CloseRequested handler as the native button (src-tauri/src/main.rs).
const appWindow = getCurrentWindow();
const shell: WindowBridge = {
  minimize: () => appWindow.minimize(),
  toggleMaximize: () => appWindow.toggleMaximize(),
  close: () => appWindow.close(),
  isMaximized: () => appWindow.isMaximized(),
  onResized: (listener) => appWindow.onResized(listener),
};

export const api = Object.freeze({
  shell: Object.freeze(shell),
  catalog: Object.freeze(catalog),
  versions: Object.freeze(versions),
  operations: Object.freeze(operations),
  manager: Object.freeze(manager),
});
