import { t } from '../../i18n';
import { api } from '../../shared/tauri-bridge';
import React, { useCallback, useEffect, useRef, useState } from 'react';
import type {
  Asset,
  BatchFile,
  Group,
  ImportDraft,
  Preview,
  Project,
  ScanPlan,
  ScanProgress,
  VersionState,
} from '../../shared/contracts';
import { value, type ToastState } from '../../shared/ui';
import { usePersistentState, type Setting } from '../../shared/usePersistentState';
import { unfinished } from '../../features/apply/ApplySheet';
import type { Background } from '../../features/browse/Inspector';
import { useAssetFilter } from '../../features/browse/useAssetFilter';
import type { ExportScope, ExportSource } from '../../features/browse/ExportDialog';
import type { GroupAction } from '../../features/browse/GroupDialog';
import { useGameAvailability } from './useGameAvailability';

/** Rows rendered per page of the asset list. */
const PAGE = 80;

// Layout and preview settings, remembered between runs.
const backgroundSetting: Setting<Background> = {
  parse: (saved) => (saved ?? 'checker') as Background,
  format: String,
};
const colorSetting: Setting<string> = { parse: (saved) => saved ?? '#657080', format: String };
const panelSetting: Setting<boolean> = {
  parse: (saved) => (saved ?? 'open') === 'open',
  format: (open) => (open ? 'open' : 'closed'),
};
const widthSetting = (fallback: number): Setting<number> => ({
  parse: (saved) => Number(saved ?? String(fallback)) || fallback,
  format: String,
});
const panelWidthSetting = widthSetting(400);
const sideWidthSetting = widthSetting(220);

const typing = (target: EventTarget | null) =>
  target instanceof HTMLElement &&
  (/^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName) || target.isContentEditable);

/** What the workspace needs from the rest of the app. */
export interface WorkspaceHost {
  project: Project | null;
  setProject: (project: Project | null) => void;
  /** Shared with the title bar, the project list and the create page. */
  busy: boolean;
  setBusy: (busy: boolean) => void;
  /** Storage is locked: nothing that changes data may run. */
  storageBlocked: boolean;
  /** "Delete project" is open (from the home page or the tray). */
  deleteOpen: boolean;
  askDelete: (project: Project) => void;
  setMessage: (text: string) => void;
  showError: (e: unknown) => void;
  toast: ToastState | null;
  setToast: (toast: ToastState | null) => void;
  refreshProjects: () => Promise<void>;
  progress: ScanProgress | null;
  clearProgress: () => void;
}

/**
 * Everything about the open project: its assets and groups, what the list shows, the inspector,
 * the dialogs and the actions behind the buttons. The workspace components read it; the hook
 * keeps it while no project is open, and `open` resets it for the next one.
 */
export function useWorkspace(host: WorkspaceHost) {
  const { project, setProject, busy, setBusy, setMessage, showError, toast, setToast } = host;

  // ---- the project's data ----
  const [assets, setAssets] = useState<Asset[]>([]);
  const [states, setStates] = useState<Record<string, VersionState>>({});
  const [groups, setGroups] = useState<Group[]>([]);
  const [openOps, setOpenOps] = useState(0);
  const { availability, reset: resetAvailability } = useGameAvailability(
    project?.id,
    project?.root,
  );
  async function refreshData(id = project?.id) {
    if (!id) return;
    const [a, g, v, o] = await Promise.all([
      api.catalog.assets(id),
      api.manager.groups(id),
      api.manager.states(id),
      api.operations.list(id),
    ]);
    setAssets(value(a));
    setGroups(value(g));
    setStates(value(v));
    setOpenOps(unfinished(value(o)).length);
  }

  // ---- what the list shows ----
  const filter = useAssetFilter(assets, states, groups);
  const [current, setCurrent] = useState<string | null>(null);
  const [selected, setSelected] = useState<string[]>([]);
  const [limit, setLimit] = useState(PAGE);
  const listRef = useRef<HTMLDivElement>(null);
  const showMore = useCallback(() => setLimit((n) => n + PAGE), []);
  // Another folder, group, search, tab or project starts at the top with nothing ticked.
  const view = JSON.stringify([
    filter.search,
    filter.folder,
    filter.group,
    filter.status,
    project?.id,
  ]);
  const [shownView, setShownView] = useState(view);
  if (shownView !== view) {
    setShownView(view);
    setLimit(PAGE);
    setSelected([]);
  }
  // A block body: scrollTo returns a promise in current WebView2, and React would call it as cleanup.
  useEffect(() => {
    listRef.current?.scrollTo(0, 0);
  }, [view]);
  const focused = assets.find((a) => a.id === current) ?? null;

  // ---- layout ----
  const [background, setBackground] = usePersistentState('raw-background', backgroundSetting);
  const [color, setColor] = usePersistentState('raw-background-color', colorSetting);
  const [panel, setPanel] = usePersistentState('raw-panel', panelSetting);
  const [panelWidth, setPanelWidth] = usePersistentState('raw-panel-width', panelWidthSetting);
  const [sideWidth, setSideWidth] = usePersistentState('raw-side-width', sideWidthSetting);
  const [searchOpen, setSearchOpen] = useState(false);
  const searchBox = useRef<HTMLInputElement>(null);

  // ---- dialogs and panels ----
  const [sheet, setSheet] = useState<{ kind: 'apply' | 'restore'; ids: string[] } | null>(null);
  const [batch, setBatch] = useState(false);
  const [batchFiles, setBatchFiles] = useState<BatchFile[] | null>(null);
  const [batchBusy, setBatchBusy] = useState(false);
  const [childBusy, setChildBusy] = useState(false);
  const [settings, setSettings] = useState(false);
  const [groupDialog, setGroupDialog] = useState<{
    action: GroupAction;
    name?: string;
    target?: string;
  } | null>(null);
  const [exporting, setExporting] = useState<ExportScope | null>(null);
  const [exportSource, setExportSource] = useState<ExportSource>('original');
  const [addingAssets, setAddingAssets] = useState(false);
  const [upload, setUpload] = useState<{ asset: Asset; draft: ImportDraft } | null>(null);
  const [large, setLarge] = useState<Preview | null>(null);
  const [scanPlan, setScanPlan] = useState<ScanPlan | null>(null);

  const scanned = !!project && ['ready', 'warnings'].includes(project.status);
  const dialogOpen =
    !!sheet ||
    batch ||
    settings ||
    !!groupDialog ||
    addingAssets ||
    !!upload ||
    !!large ||
    !!scanPlan ||
    !!exporting ||
    host.deleteOpen;
  /** Any action that changes data waits: busy, a dialog is open, or storage is locked. */
  const locked = busy || childBusy || batchBusy || dialogOpen || host.storageBlocked;

  // ---- opening and leaving ----
  const request = useRef(0);
  async function open(p: Project) {
    const n = ++request.current;
    setBusy(true);
    setSheet(null);
    setProject(p);
    resetAvailability();
    setScanPlan(null);
    setAssets([]);
    setStates({});
    setGroups([]);
    filter.reset();
    setCurrent(null);
    setToast(null);
    try {
      await refreshData(p.id);
      if (n === request.current) {
        const records = value(await api.operations.list(p.id));
        if (unfinished(records).length) {
          setSheet({ kind: 'apply', ids: [] });
          setMessage(t('發現未完成操作，請確認恢復'));
        } else setMessage('');
      }
    } catch (e) {
      showError(e);
    } finally {
      setBusy(false);
    }
  }
  function leave() {
    setProject(null);
    setSheet(null);
    setToast(null);
  }

  // ---- assets ----
  function select(id: string) {
    setCurrent(id);
    setPanel(true);
  }
  async function openImage(asset: Asset, version: string | null) {
    setBusy(true);
    try {
      const p = value(await api.manager.fullPreview(asset.id, version));
      const state = states[asset.id];
      const shown = state?.versions.find((v) => v.id === version);
      setLarge({
        ...p,
        name: `${asset.path} · ${shown ? `V${shown.number}` : t('原圖')}${state?.deployed === version ? t(' · 遊戲中') : ''}`,
      });
    } catch (e) {
      showError(e);
    } finally {
      setBusy(false);
    }
  }
  /** One image dropped on an asset's replacement slot opens the upload dialog. */
  function dropReplacement(e: React.DragEvent, asset: Asset) {
    const files = Array.from(e.dataTransfer.files);
    if (files.length !== 1) return; // Multiple files bubble to the batch workflow.
    e.preventDefault();
    e.stopPropagation();
    if (locked || asset.error) return;
    setCurrent(asset.id);
    setBusy(true);
    void api.versions
      .drop(asset.id, files)
      .then((r) => setUpload({ asset, draft: value(r) }))
      .catch(showError)
      .finally(() => setBusy(false));
  }
  /** Several images dropped anywhere else open the batch import with them. */
  function dropFiles(e: React.DragEvent) {
    e.preventDefault();
    if (!project || locked) return;
    const files = Array.from(e.dataTransfer.files);
    if (!files.length) return;
    if (files.length === 1) {
      setMessage(t('請將單張圖片拖到目標素材的替換格'));
      return;
    }
    setBusy(true);
    void api.manager
      .dropBatch(project.id, files)
      .then((r) => {
        setBatchFiles(value(r));
        setBatch(true);
      })
      .catch(showError)
      .finally(() => setBusy(false));
  }
  async function uploaded(next: VersionState) {
    if (!upload) return;
    const asset = upload.asset;
    const previous = states[asset.id]?.active ?? null;
    const created = next.versions.find((v) => v.id === next.active);
    await refreshData();
    setToast({
      text: t('{0} 已匯入 {1}', [
        asset.path.split('/').pop(),
        created ? `V${created.number}` : t('原圖'),
      ]),
      undo: async () => {
        value(await api.versions.select(asset.id, previous));
        await refreshData();
      },
    });
  }
  function closeBatch() {
    setBatch(false);
    setBatchBusy(false);
    setBatchFiles(null);
  }
  function batchDone(text: string) {
    setMessage(text);
    void refreshData();
  }

  // ---- apply and restore ----
  function closeSheet() {
    setSheet(null);
    void refreshData();
  }
  async function applied(text: string) {
    setSheet(null);
    setMessage(text);
    setToast({ text });
    await refreshData();
  }

  // ---- rescan ----
  async function prepareScan() {
    if (!project) return;
    setBusy(true);
    try {
      setScanPlan(value(await api.catalog.scanPlan(project.id)));
    } catch (e) {
      showError(e);
    } finally {
      setBusy(false);
    }
  }
  function commitScan() {
    if (busy || !project || !scanPlan) return;
    host.clearProgress();
    setBusy(true);
    void api.catalog
      .scanCommit(project.id, scanPlan.token)
      .then(async (r) => {
        const updated = value(r);
        setProject(updated);
        setScanPlan(null);
        await host.refreshProjects();
        await refreshData(updated.id);
        setMessage(t('掃描結果已保存'));
      })
      .catch((e) => {
        showError(e);
        setScanPlan(null);
      })
      .finally(() => {
        setBusy(false);
        host.clearProgress();
      });
  }

  // ---- groups ----
  function openGroupDialog(action: GroupAction) {
    if (action === 'create') setGroupDialog({ action, name: '' });
    else if (action === 'rename') setGroupDialog({ action, name: filter.currentGroup?.name || '' });
    else if (action === 'add') {
      setGroupDialog({ action, target: filter.group || groups[0]?.id || '' });
    } else setGroupDialog({ action });
  }
  async function submitGroup(name: string, target: string) {
    if (!project || !groupDialog) return;
    const action = groupDialog.action;
    setBusy(true);
    try {
      if (action === 'create') {
        setGroups(value(await api.manager.createGroup(project.id, name)));
      } else if (action === 'rename') {
        setGroups(value(await api.manager.renameGroup(project.id, filter.group, name)));
      } else {
        const id = action === 'add' ? target : filter.group;
        if (!id) throw Error(t('請選擇群組'));
        setGroups(value(await api.manager.changeGroup(project.id, id, action, selected)));
        if (action === 'delete') filter.setGroup('');
      }
      setGroupDialog(null);
      setMessage(t('群組變更已保存'));
    } catch (e) {
      showError(e);
    } finally {
      setBusy(false);
    }
  }
  /** Removing from a group only unlinks, so it runs at once and the toast can put them back. */
  async function removeFromGroup() {
    const currentGroup = filter.currentGroup;
    if (!project || !currentGroup) return;
    const ids = selected;
    const id = currentGroup.id;
    const projectId = project.id;
    setBusy(true);
    try {
      setGroups(value(await api.manager.changeGroup(projectId, id, 'remove', ids)));
      setSelected([]);
      setToast({
        text: t('已從「{0}」移除 {1} 張', [currentGroup.name, ids.length]),
        undo: async () => {
          setGroups(value(await api.manager.changeGroup(projectId, id, 'add', ids)));
        },
      });
    } catch (e) {
      showError(e);
    } finally {
      setBusy(false);
    }
  }
  async function addAssetsToGroup(ids: string[]) {
    const currentGroup = filter.currentGroup;
    if (!project || !currentGroup) return;
    setGroups(value(await api.manager.changeGroup(project.id, currentGroup.id, 'add', ids)));
    setAddingAssets(false);
    setMessage(t('素材已加入群組'));
  }

  // ---- export ----
  function exportRows(scope: ExportScope) {
    if (scope === 'project') return assets;
    if (scope === 'selected') return assets.filter((a) => selected.includes(a.id));
    return filter.filtered;
  }
  async function exportImages(scope: ExportScope) {
    setBusy(true);
    try {
      const rows = exportRows(scope);
      const r = value(
        await api.versions.export(
          rows.filter((a) => !a.error).map((a) => a.id),
          exportSource,
        ),
      );
      if (r) {
        setMessage(
          t('匯出 {0}；略過 {1}；失敗 {2} {3}', [
            r.completed.length,
            r.skipped.length,
            r.failed.length,
            r.failed.map((f) => `${f.path}: ${f.error}`).join('；'),
          ]),
        );
      }
      setExporting(null);
    } catch (e) {
      showError(e);
    } finally {
      setBusy(false);
    }
  }

  // ---- settings ----
  function projectSaved(p: Project) {
    setProject(p);
    void host.refreshProjects();
  }

  // Keyboard: ↑↓ move, Space enlarges, Ctrl+F searches, Ctrl+Z undoes, Escape folds the drawer.
  useEffect(() => {
    if (!project || batch) return;
    const { filtered } = filter;
    const key = (e: KeyboardEvent) => {
      if (document.querySelector('[role="dialog"]')) return;
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
        e.preventDefault();
        setSearchOpen(true);
        requestAnimationFrame(() => {
          searchBox.current?.focus();
          searchBox.current?.select();
        });
        return;
      }
      if (typing(e.target)) return;
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z' && toast?.undo) {
        e.preventDefault();
        const undo = toast.undo;
        setToast(null);
        void undo().catch((err) => showError(err));
      } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
        if (!filtered.length) return;
        e.preventDefault();
        const at = filtered.findIndex((a) => a.id === current);
        const next =
          at < 0
            ? 0
            : Math.min(filtered.length - 1, Math.max(0, at + (e.key === 'ArrowDown' ? 1 : -1)));
        if (next >= limit) setLimit(next + PAGE);
        setCurrent(filtered[next].id);
        requestAnimationFrame(() =>
          listRef.current
            ?.querySelector(`[data-row="${filtered[next].id}"]`)
            ?.scrollIntoView({ block: 'nearest' }),
        );
      } else if (e.key === ' ' && focused && !focused.error) {
        e.preventDefault();
        void openImage(focused, states[focused.id]?.active ?? null);
      } else if (e.key === 'Escape' && panel && window.matchMedia('(max-width: 1100px)').matches) {
        setPanel(false);
      }
    };
    document.addEventListener('keydown', key);
    return () => document.removeEventListener('keydown', key);
  });

  return {
    project,
    busy,
    // data
    assets,
    states,
    groups,
    openOps,
    availability,
    scanned,
    refreshData,
    // list
    filter,
    current,
    focused,
    select,
    selected,
    setSelected,
    limit,
    showMore,
    listRef,
    // layout
    background,
    setBackground,
    color,
    setColor,
    panel,
    setPanel,
    panelWidth,
    setPanelWidth,
    sideWidth,
    setSideWidth,
    searchOpen,
    setSearchOpen,
    searchBox,
    // state of dialogs and panels
    locked,
    childBusy,
    setChildBusy,
    batch,
    setBatch,
    batchFiles,
    batchBusy,
    setBatchBusy,
    sheet,
    setSheet,
    settings,
    setSettings,
    groupDialog,
    setGroupDialog,
    exporting,
    setExporting,
    exportSource,
    setExportSource,
    addingAssets,
    setAddingAssets,
    upload,
    setUpload,
    large,
    setLarge,
    scanPlan,
    setScanPlan,
    // actions
    open,
    leave,
    openImage,
    dropReplacement,
    dropFiles,
    uploaded,
    closeBatch,
    batchDone,
    closeSheet,
    applied,
    prepareScan,
    commitScan,
    openGroupDialog,
    submitGroup,
    removeFromGroup,
    addAssetsToGroup,
    exportImages,
    projectSaved,
    askDelete: host.askDelete,
    notify: setToast,
    progress: host.progress,
    cancelScan: () => void api.catalog.cancel(),
  };
}

export type Workspace = ReturnType<typeof useWorkspace>;
