import { t, getLocale } from '../i18n';
import { api } from '../shared/tauri-bridge';
import React, { useEffect, useRef, useState } from 'react';
import type {
  Asset,
  BatchFile,
  Group,
  Project,
  ProjectDraft,
  TrashedProject,
  ScanProgress,
  ScanPlan,
  VersionState,
  ImportDraft,
  Preview,
} from '../shared/contracts';
import common from '../styles/common.module.css';
import layout from '../styles/layout.module.css';
import { BatchPanel } from '../features/import/BatchPanel';
import { Icon, Modal, ImageViewer, Menu, Toast, value, type ToastState } from '../shared/ui';
import { UploadDialog } from '../features/import/UploadDialog';
import { LocaleSelect } from '../shared/LocaleSelect';
import { Thumbnail } from '../features/browse/Thumbnail';
import { AssetPicker, ProjectSettings, DeleteProject } from '../features/projects/ProjectDialogs';
import { ProjectDrop } from '../features/projects/ProjectDrop';
import { Sidebar } from '../features/browse/Sidebar';
import { TitleBar } from './TitleBar';
import { Inspector, type Background } from '../features/browse/Inspector';
import { ApplySheet, unfinished } from '../features/apply/ApplySheet';
function ProjectCover({ project }: { project: Project }) {
  const [src, setSrc] = useState('');
  useEffect(() => {
    let alive = true;
    void (async () => {
      const preview = value(await api.manager.cover(project.id));
      if (alive) setSrc(preview?.dataUrl || '');
    })().catch(() => {});
    return () => {
      alive = false;
    };
  }, [project]);
  return (
    <div className={common.cover}>
      {src ? <img src={src} alt={project.name + t(' 專案封面')} /> : <Icon name="image" />}
      <span>{project.engine}</span>
    </div>
  );
}
const labels: Record<string, string> = {
  deleting: t('清理未完成，請重試刪除'),
  ready: t('掃描完成'),
  warnings: t('有注意事項'),
  cancelled: t('掃描已取消'),
  interrupted: t('掃描曾中斷'),
  failed: t('掃描失敗'),
  scanning: t('掃描中'),
};
type Status = 'all' | 'pending' | 'deployed' | 'warnings';
const PAGE = 80;
const fileName = (path: string) => path.slice(path.lastIndexOf('/') + 1),
  folderOf = (path: string) => path.slice(path.indexOf('/') + 1, path.lastIndexOf('/'));
const stored = (key: string, fallback: string) => {
  try {
    return localStorage.getItem(key) ?? fallback;
  } catch {
    return fallback;
  }
};
const store = (key: string, value: string) => {
  try {
    localStorage.setItem(key, value);
  } catch {}
};
/** Scan progress: a bar and "done / total"; numbers are tabular so nothing shifts. */
function ScanMeter({ progress }: { progress: ScanProgress }) {
  const { processed, total, errors } = progress,
    n = (x: number) => x.toLocaleString(getLocale());
  return (
    <div className={layout.meter}>
      <div
        className={layout.meterTrack}
        role="progressbar"
        aria-label={t('掃描進度')}
        aria-valuemin={0}
        aria-valuemax={total || undefined}
        aria-valuenow={total ? processed : undefined}
      >
        <div
          className={layout.meterFill}
          data-indeterminate={total ? undefined : ''}
          style={total ? { width: `${Math.min(100, (processed / total) * 100)}%` } : undefined}
        />
      </div>
      <small>
        {total ? t('{0} / {1} 張', [n(processed), n(total)]) : t('正在列出圖片…')}
        {errors > 0 && ' · ' + t('注意 {0} 張', [n(errors)])}
      </small>
    </div>
  );
}
const megabytes = (bytes: number) =>
  bytes < 1024 * 1024
    ? `${Math.max(1, Math.round(bytes / 1024))} KB`
    : `${(bytes / 1024 / 1024).toFixed(1)} MB`;
/** Window width, for collapsing title-bar controls in the order DESIGN.md gives. */
function useWidth() {
  const [width, setWidth] = useState(window.innerWidth);
  useEffect(() => {
    const resize = () => setWidth(window.innerWidth);
    window.addEventListener('resize', resize);
    return () => window.removeEventListener('resize', resize);
  }, []);
  return width;
}
const typing = (target: EventTarget | null) =>
  target instanceof HTMLElement &&
  (/^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName) || target.isContentEditable);

export default function Workbench() {
  const [large, setLarge] = useState<Preview | null>(null),
    [upload, setUpload] = useState<{ asset: Asset; draft: ImportDraft } | null>(null),
    [deleting, setDeleting] = useState<Pick<Project, 'id' | 'name' | 'root'> | null>(null),
    [addingAssets, setAddingAssets] = useState(false),
    [toast, setToast] = useState<ToastState | null>(null),
    [trashed, setTrashed] = useState<TrashedProject[]>([]);
  const [storage, setStorage] = useState<{ blocked: boolean; error: string | null }>({
    blocked: false,
    error: null,
  });
  useEffect(() => {
    let alive = true;
    const check = () =>
      void api.manager
        .storage()
        .then((r) => {
          if (alive && r.ok) setStorage(r.value);
        })
        .catch(() => {});
    check();
    const timer = setInterval(check, 1500);
    return () => {
      alive = false;
      clearInterval(timer);
    };
  }, []);
  const [projects, setProjects] = useState<Project[]>([]),
    [project, setProject] = useState<Project | null>(null),
    [assets, setAssets] = useState<Asset[]>([]),
    [states, setStates] = useState<Record<string, VersionState>>({}),
    [groups, setGroups] = useState<Group[]>([]),
    [openOps, setOpenOps] = useState(0),
    [message, setMessageText] = useState(t('載入專案…')),
    [messageIsError, setMessageIsError] = useState(false),
    [busy, setBusy] = useState(false),
    [progress, setProgress] = useState<ScanProgress | null>(null);
  const [candidate, setCandidate] = useState<ProjectDraft | null>(null),
    [batchFiles, setBatchFiles] = useState<BatchFile[] | null>(null),
    [batchBusy, setBatchBusy] = useState(false),
    [childBusy, setChildBusy] = useState(false),
    [availability, setAvailability] = useState<{ online: boolean; error: string | null }>({
      online: false,
      error: null,
    }),
    [scanPlan, setScanPlan] = useState<ScanPlan | null>(null);
  useEffect(() => {
    if (!project) return;
    let alive = true;
    const check = () =>
      void api.catalog
        .availability(project.id)
        .then((r) => {
          if (alive && r.ok) setAvailability(r.value);
        })
        .catch(() => {
          if (alive) setAvailability({ online: false, error: t('無法檢查遊戲位置') });
        });
    check();
    const timer = setInterval(check, 5000);
    return () => {
      alive = false;
      clearInterval(timer);
    };
  }, [project?.id, project?.root]);
  const [creating, setCreating] = useState(false),
    [name, setName] = useState(''),
    [search, setSearch] = useState(''),
    [folder, setFolder] = useState(''),
    [group, setGroup] = useState(''),
    [status, setStatus] = useState<Status>('all'),
    [background, setBackground] = useState<Background>(
      () => stored('raw-background', 'checker') as Background,
    ),
    [color, setColor] = useState(() => stored('raw-background-color', '#657080')),
    [limit, setLimit] = useState(PAGE),
    [current, setCurrent] = useState<string | null>(null),
    [panel, setPanel] = useState(() => stored('raw-panel', 'open') === 'open'),
    [panelWidth, setPanelWidth] = useState(() => Number(stored('raw-panel-width', '400')) || 400),
    [sideWidth, setSideWidth] = useState(() => Number(stored('raw-side-width', '220')) || 220),
    [searchOpen, setSearchOpen] = useState(false),
    [sheet, setSheet] = useState<{ kind: 'apply' | 'restore'; ids: string[] } | null>(null),
    [selected, setSelected] = useState<string[]>([]);
  const [exporting, setExporting] = useState(false),
    [exportScope, setExportScope] = useState('current'),
    [exportSource, setExportSource] = useState<'original' | 'active'>('original'),
    [batch, setBatch] = useState(false),
    [settings, setSettings] = useState(false),
    [groupAction, setGroupAction] = useState<'create' | 'rename' | 'add' | 'delete' | null>(null),
    [groupName, setGroupName] = useState(''),
    [targetGroup, setTargetGroup] = useState('');
  const request = useRef(0),
    list = useRef<HTMLDivElement>(null),
    more = useRef<HTMLDivElement>(null),
    searchBox = useRef<HTMLInputElement>(null);
  useEffect(() => store('raw-background', background), [background]);
  useEffect(() => store('raw-background-color', color), [color]);
  useEffect(() => store('raw-panel', panel ? 'open' : 'closed'), [panel]);
  useEffect(() => store('raw-panel-width', String(panelWidth)), [panelWidth]);
  useEffect(() => store('raw-side-width', String(sideWidth)), [sideWidth]);
  const setMessage = (text: string) => {
      setMessageIsError(false);
      setMessageText(text);
    },
    showError = (e: unknown) => {
      setMessageIsError(true);
      setMessageText(t(String(e)));
    };
  // Results fade out of the tray; errors stay until the next message replaces them.
  useEffect(() => {
    if (!message || messageIsError) return;
    const timer = setTimeout(() => setMessage(''), 8000);
    return () => clearTimeout(timer);
  }, [message, messageIsError]);
  const width = useWidth(),
    compact = {
      searchIcon: width < 1000,
      tabsSelect: width < 900,
      batchIcon: width < 820,
      batchInMenu: width < 700,
    };
  async function refresh() {
    const [p, tr] = await Promise.all([api.catalog.projects(), api.manager.trashed()]);
    setProjects(value(p));
    setTrashed(value(tr));
  }
  /** Delete = move to "Recently deleted", undoable from the toast. */
  async function trash(p: Project) {
    try {
      value(await api.manager.trashProject(p.id));
      await refresh();
      setToast({
        text: t('已將「{0}」移到最近刪除', [p.name]),
        undo: async () => {
          value(await api.manager.restoreProject(p.id));
          await refresh();
        },
      });
    } catch (e) {
      showError(e);
    }
  }
  async function restore(id: string) {
    try {
      value(await api.manager.restoreProject(id));
      await refresh();
    } catch (e) {
      showError(e);
    }
  }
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
  const notify = (next: ToastState) => setToast(next);
  useEffect(() => {
    void refresh()
      .then(() => setMessage(''))
      .catch((e) => showError(e));
  }, []);
  useEffect(() => {
    if (!busy) return;
    const timer = setInterval(() => {
      void api.catalog.progress().then((r) => {
        if (r.ok) setProgress(r.value);
      });
    }, 400);
    return () => clearInterval(timer);
  }, [busy]);
  useEffect(() => {
    setLimit(PAGE);
    setSelected([]);
    list.current?.scrollTo(0, 0);
  }, [search, folder, group, status, project?.id]);
  async function openProject(p: Project) {
    const n = ++request.current;
    setBusy(true);
    setSheet(null);
    setProject(p);
    setAvailability({ online: false, error: null });
    setScanPlan(null);
    setAssets([]);
    setStates({});
    setGroups([]);
    setFolder('');
    setGroup('');
    setSearch('');
    setStatus('all');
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
  async function create() {
    if (!candidate) return;
    setBusy(true);
    setMessage('');
    try {
      const p = value(await api.catalog.create(candidate.token, name, true));
      await refresh();
      if (p) {
        setCreating(false);
        await openProject(p);
        setMessage(labels[p.status] + t(' · 原始基準已保存'));
      } else setMessage(t('已取消選擇資料夾'));
    } catch (e) {
      setCandidate(null);
      showError(e);
      await refresh();
    } finally {
      setBusy(false);
      setProgress(null);
    }
  }
  const currentGroup = groups.find((g) => g.id === group);
  const pendingIds = assets
    .filter((a) => !a.error && states[a.id] && states[a.id].active !== states[a.id].deployed)
    .map((a) => a.id);
  const liveIds = assets
    .filter(
      (a) => !a.error && states[a.id]?.deployed && states[a.id].active === states[a.id].deployed,
    )
    .map((a) => a.id);
  const filtered = assets.filter((a) => {
    const st = states[a.id],
      active = st?.versions.find((v) => v.id === st.active),
      warning = !!a.error || (!!active && active.differences !== '[]');
    return (
      (!folder || a.path.startsWith(folder + '/')) &&
      (!group || currentGroup?.assetIds.includes(a.id)) &&
      a.path.toLowerCase().includes(search.toLowerCase()) &&
      (status === 'all' ||
        (status === 'pending' && pendingIds.includes(a.id)) ||
        (status === 'warnings' && warning) ||
        (status === 'deployed' && !!st?.deployed))
    );
  });
  const shown = filtered.slice(0, limit),
    eligible = filtered.filter((a) => !a.error),
    allSelected = eligible.length > 0 && eligible.every((a) => selected.includes(a.id)),
    focused = assets.find((a) => a.id === current) ?? null;
  // File names shared by more than one asset in view get their folder shown.
  const sameName = (() => {
    const seen = new Set<string>(),
      twice = new Set<string>();
    for (const a of filtered) {
      const name = fileName(a.path);
      (seen.has(name) ? twice : seen).add(name);
    }
    return twice;
  })();
  // Continuous scrolling: more rows render as the end of the list comes into view.
  useEffect(() => {
    const end = more.current;
    if (!end) return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) setLimit((n) => n + PAGE);
      },
      { root: list.current, rootMargin: '400px' },
    );
    observer.observe(end);
    return () => observer.disconnect();
  }, [shown.length, filtered.length, project?.id, batch]);
  const scanned = !!project && ['ready', 'warnings'].includes(project.status);
  const dialogOpen =
    !!sheet ||
    batch ||
    settings ||
    !!groupAction ||
    addingAssets ||
    !!upload ||
    !!large ||
    !!scanPlan ||
    exporting ||
    !!deleting;
  const locked = busy || childBusy || batchBusy || dialogOpen || storage.blocked;
  async function openImage(asset: Asset, version: string | null) {
    setBusy(true);
    try {
      const p = value(await api.manager.fullPreview(asset.id, version));
      const state = states[asset.id],
        v = state?.versions.find((v) => v.id === version);
      setLarge({
        ...p,
        name: `${asset.path} · ${v ? `V${v.number}` : t('原圖')}${state?.deployed === version ? t(' · 遊戲中') : ''}`,
      });
    } catch (e) {
      showError(e);
    } finally {
      setBusy(false);
    }
  }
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
      .catch((e) => showError(e))
      .finally(() => setBusy(false));
  }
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
  async function groupSubmit() {
    if (!project) return;
    setBusy(true);
    try {
      if (groupAction === 'create') {
        setGroups(value(await api.manager.createGroup(project.id, groupName)));
      } else if (groupAction === 'rename') {
        setGroups(value(await api.manager.renameGroup(project.id, group, groupName)));
      } else {
        const id = groupAction === 'add' ? targetGroup : group;
        if (!id) throw Error(t('請選擇群組'));
        setGroups(value(await api.manager.changeGroup(project.id, id, groupAction!, selected)));
        if (groupAction === 'delete') setGroup('');
      }
      setGroupAction(null);
      setMessage(t('群組變更已保存'));
    } catch (e) {
      showError(e);
    } finally {
      setBusy(false);
    }
  }
  /** Removing from a group only unlinks, so it runs at once and the toast can put them back. */
  async function removeFromGroup() {
    if (!project || !currentGroup) return;
    const ids = selected,
      id = currentGroup.id,
      projectId = project.id;
    setBusy(true);
    try {
      setGroups(value(await api.manager.changeGroup(projectId, id, 'remove', ids)));
      setSelected([]);
      notify({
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
  // Escape on the create page is the same as "Cancel" (not while scanning).
  useEffect(() => {
    if (!creating) return;
    const key = (e: KeyboardEvent) => {
      if (e.key !== 'Escape' || busy || document.querySelector('[role="dialog"]')) return;
      setCreating(false);
    };
    window.addEventListener('keydown', key);
    return () => window.removeEventListener('keydown', key);
  }, [creating, busy]); // Keyboard: ↑↓ move, Space enlarges, Ctrl+F searches, Ctrl+Z undoes, Escape folds the drawer.
  useEffect(() => {
    if (!project || batch) return;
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
        const at = filtered.findIndex((a) => a.id === current),
          next =
            at < 0
              ? 0
              : Math.min(filtered.length - 1, Math.max(0, at + (e.key === 'ArrowDown' ? 1 : -1)));
        if (next >= limit) setLimit(next + PAGE);
        setCurrent(filtered[next].id);
        requestAnimationFrame(() =>
          list.current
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
  const status_tabs: [Status, string][] = [
    ['all', t('全部')],
    ['pending', t('待套用')],
    ['deployed', t('遊戲中')],
    ['warnings', t('有注意事項')],
  ];
  return (
    <div
      className={common.app}
      onDragOver={(e) => e.preventDefault()}
      onDrop={(e) => {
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
          .catch((e) => showError(e))
          .finally(() => setBusy(false));
      }}
    >
      <TitleBar
        home={
          project
            ? () => {
                setProject(null);
                setSheet(null);
                setToast(null);
              }
            : creating
              ? () => setCreating(false)
              : undefined
        }
        homeDisabled={busy || childBusy || batch || batchBusy || storage.blocked}
      >
        {project ? (
          <>
            <span className={layout.projectName} title={project.name} data-tauri-drag-region>
              {project.name}
            </span>
            {!batch && (
              <>
                {compact.searchIcon && !searchOpen && !search ? (
                  <button
                    className={layout.barIcon}
                    aria-label={t('搜尋檔名（Ctrl+F）')}
                    title={t('搜尋檔名（Ctrl+F）')}
                    onClick={() => setSearchOpen(true)}
                  >
                    <Icon name="search" />
                  </button>
                ) : (
                  <label className={layout.search}>
                    <Icon name="search" size={16} />
                    <input
                      ref={searchBox}
                      autoFocus={compact.searchIcon}
                      aria-label={t('搜尋檔名')}
                      placeholder={t('搜尋檔名（Ctrl+F）')}
                      value={search}
                      onChange={(e) => setSearch(e.target.value)}
                      onBlur={() => setSearchOpen(false)}
                    />
                  </label>
                )}
                {compact.tabsSelect ? (
                  <select
                    className={layout.statusSelect}
                    aria-label={t('狀態篩選')}
                    value={status}
                    onChange={(e) => setStatus(e.target.value as Status)}
                  >
                    {status_tabs.map(([key, label]) => (
                      <option key={key} value={key}>
                        {label}
                      </option>
                    ))}
                  </select>
                ) : (
                  <div className={layout.segmented} role="tablist" aria-label={t('狀態篩選')}>
                    {status_tabs.map(([key, label]) => (
                      <button
                        key={key}
                        role="tab"
                        aria-selected={status === key}
                        className={status === key ? common.active : ''}
                        onClick={() => setStatus(key)}
                      >
                        {label}
                      </button>
                    ))}
                  </div>
                )}
                {!compact.batchInMenu && (
                  <button
                    className={compact.batchIcon ? layout.barIcon : layout.barButton}
                    aria-label={t('批量匯入')}
                    title={compact.batchIcon ? t('批量匯入') : undefined}
                    disabled={locked}
                    onClick={() => setBatch(true)}
                  >
                    <Icon name="upload" />
                    {!compact.batchIcon && t('批量匯入')}
                  </button>
                )}
                <Menu
                  label={<Icon name="more" />}
                  disabled={locked}
                  items={[
                    ...(compact.batchInMenu
                      ? [{ label: t('批量匯入'), run: () => setBatch(true) }]
                      : []),
                    // An unfinished first scan is not resumed: the project is deleted and created again.
                    ...(scanned
                      ? [
                          {
                            label: t('重新掃描新增素材'),
                            run: () => void prepareScan(),
                            disabled: !availability.online,
                          },
                        ]
                      : []),
                    {
                      label: t('匯出圖片…'),
                      run: () => {
                        setExportScope(selected.length ? 'selected' : 'current');
                        setExporting(true);
                      },
                    },
                    {
                      label: t('還原遊戲…'),
                      run: () => setSheet({ kind: 'restore', ids: [] }),
                      disabled: !availability.online,
                    },
                    { label: t('專案設定'), run: () => setSettings(true) },
                  ]}
                />
              </>
            )}
            {busy && <small className={layout.busy}>{t('處理中…')}</small>}
          </>
        ) : (
          !creating && <LocaleSelect />
        )}
      </TitleBar>
      {storage.blocked && (
        <div className={common.storageError} role="alert">
          <strong>{t('儲存失敗，修改已鎖定')}</strong>
          <span>{storage.error && t(storage.error)}</span>
          <button
            disabled={busy}
            onClick={() =>
              void (async () => {
                setBusy(true);
                try {
                  setStorage(value(await api.manager.retryStorage()));
                  setMessage(t('儲存檢查已通過'));
                } catch (e) {
                  showError(e);
                } finally {
                  setBusy(false);
                }
              })()
            }
          >
            {t('重試儲存檢查')}
          </button>
        </div>
      )}
      <ProjectDrop
        enabled={!project}
        blocked={busy || storage.blocked}
        chosen={(draft) => {
          setName('');
          setCandidate(draft);
          setCreating(true);
          setMessage(t('遊戲辨識完成'));
        }}
        open={(id) => {
          const p = projects.find((x) => x.id === id);
          if (p) void openProject(p);
        }}
        failed={showError}
      />{' '}
      {creating ? (
        <main className={common.home}>
          <div className={common.createPage}>
            <h1>{t('建立新遊戲專案')}</h1>
            <section className={common.createCard}>
              <label>
                {t('專案名稱')}
                <input
                  aria-label={t('專案名稱')}
                  maxLength={100}
                  disabled={busy}
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  placeholder={t('留空則使用遊戲名稱')}
                />
              </label>
              <label>{t('遊戲資料夾')}</label>
              <div className={common.folderPicker}>
                <span className={common.path}>{candidate?.root || t('尚未選擇遊戲資料夾')}</span>
                <button
                  disabled={busy || storage.blocked}
                  onClick={() =>
                    void (async () => {
                      setBusy(true);
                      setCandidate(null);
                      try {
                        const result = value(await api.catalog.choose());
                        setCandidate(result);
                        setMessage(result ? t('遊戲辨識完成') : t('已取消選擇資料夾'));
                      } catch (e) {
                        showError(e);
                      } finally {
                        setBusy(false);
                      }
                    })()
                  }
                >
                  {t('選擇資料夾')}
                </button>
              </div>
              {candidate && (
                <div className={common.detected}>
                  <strong className={layout.withIcon}>
                    <Icon name="check" />
                    {t('已辨識 RPG Maker')} {candidate.engine}
                  </strong>
                  <p>
                    {candidate.name} · {candidate.encrypted ? t('標準加密圖片') : t('未加密圖片')}
                  </p>
                </div>
              )}
              {busy && progress?.running && <ScanMeter progress={progress} />}
              <div className={common.modalActions}>
                {busy && progress?.running ? (
                  <button onClick={() => void api.catalog.cancel()}>{t('取消掃描')}</button>
                ) : (
                  <button disabled={busy} onClick={() => setCreating(false)}>
                    {t('取消')}
                  </button>
                )}
                <button
                  className={common.primary}
                  disabled={busy || storage.blocked || !candidate}
                  onClick={() => void create()}
                >
                  {busy && progress?.running ? t('掃描中…') : t('建立專案')}
                </button>
              </div>
              <p role="status">{message}</p>
            </section>
          </div>
        </main>
      ) : !project ? (
        <main className={common.home}>
          <div className={common.pageHeading}>
            <h1>{t('遊戲專案')}</h1>
            <button
              className={common.primary}
              disabled={busy}
              onClick={() => {
                setName('');
                setCandidate(null);
                setMessage('');
                setCreating(true);
              }}
            >
              <Icon name="plus" />
              {t('建立專案')}
            </button>
          </div>
          <div className={common.cards}>
            {projects.map((p) => (
              <section className={common.card} key={p.id}>
                <ProjectCover project={p} />
                <h2>{p.name}</h2>
                <p title={p.root}>
                  <Icon name="folder" />
                  {p.root}
                </p>
                <small>{labels[p.status]}</small>
                <div className={common.cardActions}>
                  <button
                    className={common.primary}
                    disabled={busy || p.status === 'deleting'}
                    onClick={() => void openProject(p)}
                  >
                    {t('開啟專案')}
                    <Icon name="arrowRight" />
                  </button>
                  <button
                    className={common.danger}
                    disabled={busy || storage.blocked}
                    onClick={() => (p.status === 'deleting' ? setDeleting(p) : void trash(p))}
                  >
                    {p.status === 'deleting' ? t('重試刪除') : t('刪除專案')}
                  </button>
                </div>
              </section>
            ))}
          </div>
          {!projects.length && (
            <div className={`${common.blank} ${layout.emptyDrop}`}>
              <strong>{t('尚無遊戲專案。')}</strong>
              <span>{t('把遊戲資料夾拖到這裡，或按「建立專案」')}</span>
            </div>
          )}
          {trashed.length > 0 && (
            <details className={layout.trash}>
              <summary>
                <Icon name="chevronRight" size={14} />
                {t('最近刪除（{0}）', [trashed.length])}
              </summary>
              <p className={layout.trashNote}>
                {t('保留 30 天，之後自動永久刪除。遊戲不受影響。')}
              </p>
              {trashed.map((p) => (
                <div className={layout.trashRow} key={p.id}>
                  <div>
                    <strong>{p.name}</strong>
                    <small title={p.root}>
                      {t('{0} 刪除 · 剩 {1} 天 · {2}', [
                        new Date(p.deleted).toLocaleDateString(getLocale()),
                        Math.max(0, Math.ceil((Date.parse(p.purge) - Date.now()) / 86_400_000)),
                        megabytes(p.bytes),
                      ])}
                    </small>
                  </div>
                  <button disabled={busy || storage.blocked} onClick={() => void restore(p.id)}>
                    {t('還原')}
                  </button>
                  <button
                    className={common.danger}
                    disabled={busy || storage.blocked}
                    onClick={() => setDeleting(p)}
                  >
                    {t('永久刪除')}
                  </button>
                </div>
              ))}
            </details>
          )}{' '}
        </main>
      ) : (
        <div
          className={layout.workspace}
          data-panel={panel && focused && !batch ? 'open' : 'closed'}
          style={
            {
              '--panel-width': panelWidth + 'px',
              '--side-width': sideWidth + 'px',
            } as React.CSSProperties
          }
        >
          <div
            className={layout.sideResizer}
            role="separator"
            aria-orientation="vertical"
            aria-label={t('調整資料夾欄寬度')}
            title={t('拖動調整寬度，雙擊恢復預設')}
            onDoubleClick={() => setSideWidth(220)}
            onPointerDown={(e) => {
              const startX = e.clientX,
                start = sideWidth;
              const move = (m: PointerEvent) =>
                setSideWidth(Math.min(400, Math.max(160, start + m.clientX - startX)));
              const up = () => {
                window.removeEventListener('pointermove', move);
                window.removeEventListener('pointerup', up);
              };
              window.addEventListener('pointermove', move);
              window.addEventListener('pointerup', up);
            }}
          />
          <aside className={common.sidebar}>
            <Sidebar
              key={project.id}
              projectId={project.id}
              assets={assets}
              groups={groups}
              pending={pendingIds}
              live={liveIds}
              folder={folder}
              group={group}
              choose={(f, g) => {
                setFolder(f);
                setGroup(g);
              }}
              create={() => {
                setGroupName('');
                setGroupAction('create');
              }}
            />
          </aside>
          {batch ? (
            <BatchPanel
              projectId={project.id}
              assets={assets}
              initialFiles={batchFiles}
              onBusy={setBatchBusy}
              close={() => {
                setBatch(false);
                setBatchBusy(false);
                setBatchFiles(null);
              }}
              done={(text) => {
                setMessage(text);
                void refreshData();
              }}
            />
          ) : (
            <main className={layout.work}>
              <div className={layout.listHead}>
                <label className={layout.selectAll}>
                  <input
                    type="checkbox"
                    aria-label={t('全選目前篩選結果')}
                    checked={allSelected}
                    onChange={(e) => setSelected(e.target.checked ? eligible.map((a) => a.id) : [])}
                  />
                </label>
                <h1>
                  {currentGroup?.name || folder.replace(/^img\//, '') || t('全部素材')}
                  <span>{t('{0} 張', [filtered.length])}</span>
                </h1>
                {selected.length > 0 ? (
                  <div className={layout.selectionActions}>
                    <span>{t('已選 {0} 張', [selected.length])}</span>
                    <button
                      disabled={!groups.length || locked}
                      onClick={() => {
                        setTargetGroup(group || groups[0]?.id || '');
                        setGroupAction('add');
                      }}
                    >
                      {t('加入群組')}
                    </button>
                    {group && (
                      <button disabled={locked} onClick={() => void removeFromGroup()}>
                        {t('從目前群組移除')}
                      </button>
                    )}
                    <button
                      disabled={locked}
                      onClick={() => {
                        setExportScope('selected');
                        setExporting(true);
                      }}
                    >
                      {t('匯出')}
                    </button>
                    <button onClick={() => setSelected([])}>{t('取消選取')}</button>
                  </div>
                ) : (
                  group && (
                    <div className={layout.selectionActions}>
                      <button disabled={locked} onClick={() => setAddingAssets(true)}>
                        <Icon name="plus" />
                        {t('新增素材')}
                      </button>
                      <button
                        disabled={locked}
                        onClick={() => {
                          setGroupName(currentGroup?.name || '');
                          setGroupAction('rename');
                        }}
                      >
                        {t('重新命名群組')}
                      </button>
                      <button
                        className={common.danger}
                        disabled={locked}
                        onClick={() => setGroupAction('delete')}
                      >
                        {t('刪除群組')}
                      </button>
                    </div>
                  )
                )}
                {focused && !panel && (
                  <button className={layout.iconButton} onClick={() => setPanel(true)}>
                    <Icon name="chevronLeft" size={16} />
                    {t('檢視面板')}
                  </button>
                )}
              </div>
              <div
                ref={list}
                className={layout.list}
                data-testid="asset-list"
                data-bg={background}
                style={{ '--preview-color': color } as React.CSSProperties}
              >
                {shown.map((a) => {
                  const st = states[a.id],
                    active = st?.versions.find((v) => v.id === st.active),
                    pending = !!st && st.active !== st.deployed,
                    deployed = st?.versions.find((v) => v.id === st.deployed);
                  return (
                    <article
                      key={a.id}
                      data-row={a.id}
                      className={`${layout.row} ${a.id === current ? layout.current : ''}`}
                      onClick={(e) => {
                        if ((e.target as HTMLElement).closest('input')) return;
                        setCurrent(a.id);
                        setPanel(true);
                      }}
                    >
                      <input
                        type="checkbox"
                        aria-label={t('選取 ') + a.path}
                        disabled={!!a.error}
                        checked={selected.includes(a.id)}
                        onChange={(e) =>
                          setSelected((ids) =>
                            e.target.checked ? [...ids, a.id] : ids.filter((id) => id !== a.id),
                          )
                        }
                      />
                      <Thumbnail
                        asset={a}
                        className={layout.thumb}
                        onOpen={() => void openImage(a, null)}
                      />
                      <div className={layout.rowName} title={a.path}>
                        <strong>
                          {fileName(a.path)}
                          {sameName.has(fileName(a.path)) && (
                            <small className={layout.rowFolder}>{folderOf(a.path)}</small>
                          )}
                        </strong>
                        <small>
                          {a.error ? (
                            <span className={common.warning}>{t(a.error)}</span>
                          ) : (
                            `${a.width} × ${a.height}`
                          )}
                          {active && active.differences !== '[]' && (
                            <span className={`${common.warning} ${layout.withIcon}`}>
                              {' · '}
                              <Icon name="alert" size={14} />
                              {t('規格不同')}
                            </span>
                          )}
                        </small>
                      </div>
                      <div
                        className={layout.drop}
                        data-drop-asset={a.id}
                        title={t('把圖片拖到這裡替換')}
                        onDragOver={(e) => e.preventDefault()}
                        onDrop={(e) => dropReplacement(e, a)}
                      >
                        {active ? (
                          <Thumbnail
                            asset={a}
                            version={active.id}
                            className={layout.thumb}
                            onOpen={() => void openImage(a, active.id)}
                          />
                        ) : st?.deployed ? (
                          <Thumbnail
                            asset={a}
                            className={layout.thumb}
                            onOpen={() => void openImage(a, null)}
                          />
                        ) : (
                          <span className={layout.dropHint}>{t('拖入替換圖')}</span>
                        )}
                      </div>
                      <span
                        className={`${layout.chip} ${a.error ? layout.chipError : pending ? layout.chipPending : deployed ? layout.chipGame : ''}`}
                      >
                        {a.error
                          ? t('無法讀取')
                          : pending
                            ? t('{0} 待套用', [active ? `V${active.number}` : t('原圖')])
                            : deployed
                              ? t('遊戲中 {0}', [`V${deployed.number}`])
                              : t('原圖')}
                      </span>
                    </article>
                  );
                })}
                {!shown.length && <div className={common.blank}>{t('目前範圍沒有素材')}</div>}
                {shown.length < filtered.length && <div ref={more} className={layout.more} />}
              </div>
            </main>
          )}
          {panel && focused && !batch && (
            <>
              <div
                className={layout.resizer}
                role="separator"
                aria-orientation="vertical"
                aria-label={t('調整檢視面板寬度')}
                onPointerDown={(e) => {
                  const startX = e.clientX,
                    start = panelWidth;
                  const move = (m: PointerEvent) =>
                    setPanelWidth(Math.min(720, Math.max(300, start + startX - m.clientX)));
                  const up = () => {
                    window.removeEventListener('pointermove', move);
                    window.removeEventListener('pointerup', up);
                  };
                  window.addEventListener('pointermove', move);
                  window.addEventListener('pointerup', up);
                }}
              />
              <Inspector
                key={focused.id}
                asset={focused}
                state={states[focused.id]}
                online={availability.online}
                locked={locked}
                background={background}
                color={color}
                setBackground={setBackground}
                setColor={setColor}
                refresh={() => refreshData()}
                notify={notify}
                onBusy={setChildBusy}
                openLarge={(a, v) => void openImage(a, v)}
                restore={(id) => setSheet({ kind: 'restore', ids: [id] })}
                close={() => setPanel(false)}
              />
            </>
          )}
        </div>
      )}
      <footer className={layout.tray}>
        <span className={layout.trayMessage} role="status">
          {message}
        </span>
        {project && !creating && (
          <>
            {!availability.online && (
              <span className={layout.trayAlert} role="alert">
                {availability.error ? t(availability.error) : t('正在檢查遊戲位置…')}
                <button disabled={locked} onClick={() => setSettings(true)}>
                  {t('重新連結')}
                </button>
              </span>
            )}
            {!scanned && (
              <span className={layout.trayAlert} role="alert">
                {t('第一次掃描沒有完成，請刪除專案後重新建立')}
                <button disabled={locked} onClick={() => setDeleting(project)}>
                  {t('刪除專案…')}
                </button>
              </span>
            )}
            <span className={`${layout.dot} ${pendingIds.length ? layout.dotPending : ''}`} />
            <strong>
              {openOps
                ? t('有未完成的操作')
                : pendingIds.length
                  ? t('{0} 張待套用', [pendingIds.length])
                  : t('沒有待套用')}
            </strong>
            <button
              className={common.primary}
              disabled={
                locked || !availability.online || (!openOps && (!pendingIds.length || !scanned))
              }
              onClick={() => setSheet({ kind: 'apply', ids: [] })}
            >
              {openOps ? t('處理未完成操作') : t('檢視並套用')}
              {!openOps && <Icon name="arrowRight" size={16} />}
            </button>
          </>
        )}
      </footer>
      {toast && <Toast toast={toast} close={() => setToast(null)} />}
      {large && <ImageViewer preview={large} close={() => setLarge(null)} />}
      {sheet && project && (
        <ApplySheet
          key={sheet.kind + sheet.ids.join()}
          project={project}
          assets={assets}
          states={states}
          kind={sheet.kind}
          preselected={sheet.ids}
          online={availability.online}
          onBusy={setChildBusy}
          close={() => {
            setSheet(null);
            void refreshData();
          }}
          done={async (text) => {
            setSheet(null);
            setMessage(text);
            notify({ text });
            await refreshData();
          }}
        />
      )}
      {upload && (
        <UploadDialog
          asset={upload.asset}
          draft={upload.draft}
          close={() => setUpload(null)}
          done={async (next) => {
            const asset = upload.asset,
              previous = states[asset.id]?.active ?? null,
              created = next.versions.find((v) => v.id === next.active);
            await refreshData();
            notify({
              text: t('{0} 已匯入 {1}', [
                asset.path.split('/').pop(),
                created ? `V${created.number}` : t('原圖'),
              ]),
              undo: async () => {
                value(await api.versions.select(asset.id, previous));
                await refreshData();
              },
            });
          }}
          onBusy={setChildBusy}
        />
      )}
      {scanPlan && project && (
        <Modal title={t('確認掃描差異')} busy={busy} close={() => setScanPlan(null)}>
          <div className={layout.scanPlan}>
            {(['added', 'changed', 'missing'] as const).map((kind) => (
              <details key={kind} open={kind === 'added'}>
                <summary>
                  {
                    {
                      added: t('新增（會保存）'),
                      changed: t('既有變更（不覆寫基準）'),
                      missing: t('來源缺失（保留工具資料）'),
                    }[kind]
                  }
                  （{scanPlan[kind].length}）
                </summary>
                <ul>
                  {scanPlan[kind].map((path) => (
                    <li key={path}>{path}</li>
                  ))}
                </ul>
              </details>
            ))}
          </div>
          {busy && (
            <div className={common.scanFeedback} role="status" aria-live="polite">
              <span className={common.spinner} aria-hidden="true" />
              <div>
                <strong>{t('掃描中…')}</strong>
                {progress?.running && <ScanMeter progress={progress} />}
              </div>
            </div>
          )}
          <div className={common.modalActions}>
            {busy && progress?.running ? (
              <button onClick={() => void api.catalog.cancel()}>{t('取消掃描')}</button>
            ) : (
              <button disabled={busy} onClick={() => setScanPlan(null)}>
                {t('取消')}
              </button>
            )}
            <button
              className={common.primary}
              disabled={busy}
              onClick={() => {
                if (busy) return;
                setProgress(null);
                setBusy(true);
                void api.catalog
                  .scanCommit(project.id, scanPlan.token)
                  .then(async (r) => {
                    const updated = value(r);
                    setProject(updated);
                    setScanPlan(null);
                    await refresh();
                    await refreshData(updated.id);
                    setMessage(t('掃描結果已保存'));
                  })
                  .catch((e) => {
                    showError(e);
                    setScanPlan(null);
                  })
                  .finally(() => {
                    setBusy(false);
                    setProgress(null);
                  });
              }}
            >
              {busy ? t('掃描中…') : t('確認新增')}
            </button>
          </div>
        </Modal>
      )}
      {exporting && (
        <Modal title={t('匯出圖片')} close={() => setExporting(false)} busy={busy}>
          <label>
            {t('範圍')}
            <select value={exportScope} onChange={(e) => setExportScope(e.target.value)}>
              <option value="selected">{t('勾選的素材（{0}）', [selected.length])}</option>
              <option value="current">{t('目前篩選範圍')}</option>
              <option value="project">{t('整個專案')}</option>
            </select>
          </label>
          <label>
            {t('來源')}
            <select
              value={exportSource}
              onChange={(e) => setExportSource(e.target.value as 'original' | 'active')}
            >
              <option value="original">{t('原圖')}</option>
              <option value="active">{t('選用版本（無選用則原圖）')}</option>
            </select>
          </label>
          <div className={common.modalActions}>
            <button disabled={busy} onClick={() => setExporting(false)}>
              {t('取消')}
            </button>
            <button
              className={common.primary}
              disabled={busy || (exportScope === 'selected' && !selected.length)}
              onClick={() =>
                void (async () => {
                  setBusy(true);
                  try {
                    const rows =
                      exportScope === 'project'
                        ? assets
                        : exportScope === 'selected'
                          ? assets.filter((a) => selected.includes(a.id))
                          : filtered;
                    const r = value(
                      await api.versions.export(
                        rows.filter((a) => !a.error).map((a) => a.id),
                        exportSource,
                      ),
                    );
                    if (r)
                      setMessage(
                        t('匯出 {0}；略過 {1}；失敗 {2} {3}', [
                          r.completed.length,
                          r.skipped.length,
                          r.failed.length,
                          r.failed.map((f) => f.path + ': ' + f.error).join('；'),
                        ]),
                      );
                    setExporting(false);
                  } catch (e) {
                    showError(e);
                  } finally {
                    setBusy(false);
                  }
                })()
              }
            >
              {t('選擇目的地並匯出')}
            </button>
          </div>
        </Modal>
      )}
      {groupAction && (
        <Modal
          title={
            {
              create: t('建立群組'),
              rename: t('重新命名群組'),
              add: t('加入群組'),
              delete: t('刪除群組'),
            }[groupAction]
          }
          busy={busy}
          close={() => setGroupAction(null)}
        >
          {groupAction === 'create' || groupAction === 'rename' ? (
            <label>
              {t('群組名稱')}
              <input
                autoFocus
                value={groupName}
                maxLength={80}
                onChange={(e) => setGroupName(e.target.value)}
              />
            </label>
          ) : groupAction === 'add' ? (
            <select
              aria-label={t('目標群組')}
              value={targetGroup}
              onChange={(e) => setTargetGroup(e.target.value)}
            >
              {groups.map((g) => (
                <option key={g.id} value={g.id}>
                  {g.name}
                </option>
              ))}
            </select>
          ) : (
            <p>{currentGroup?.name}</p>
          )}
          <div className={common.modalActions}>
            <button disabled={busy} onClick={() => setGroupAction(null)}>
              {t('取消')}
            </button>
            <button
              className={groupAction === 'delete' ? common.danger : common.primary}
              disabled={
                busy ||
                ((groupAction === 'create' || groupAction === 'rename') && !groupName.trim())
              }
              onClick={() => void groupSubmit()}
            >
              {groupAction === 'delete' ? t('刪除群組') : t('確認')}
            </button>
          </div>
        </Modal>
      )}
      {settings && project && (
        <ProjectSettings
          project={project}
          assets={assets}
          close={() => setSettings(false)}
          saved={(p) => {
            setProject(p);
            void refresh();
          }}
        />
      )}
      {deleting && (
        <DeleteProject
          project={deleting}
          close={() => {
            setDeleting(null);
            void refresh();
          }}
          deleted={() => {
            setDeleting(null);
            void refresh();
            setMessage(t('專案及工具保存的相關資料已刪除；遊戲維持現狀'));
          }}
        />
      )}
      {addingAssets && currentGroup && (
        <AssetPicker
          title={t('新增素材至群組「{0}」', [currentGroup.name])}
          assets={assets}
          excluded={currentGroup.assetIds}
          close={() => setAddingAssets(false)}
          submit={async (ids) => {
            setGroups(
              value(await api.manager.changeGroup(project!.id, currentGroup.id, 'add', ids)),
            );
            setAddingAssets(false);
            setMessage(t('素材已加入群組'));
          }}
        />
      )}
    </div>
  );
}
