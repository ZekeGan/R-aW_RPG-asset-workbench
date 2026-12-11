import { t } from '../../i18n';
import { api } from '../../shared/tauri-bridge';
import React, { useEffect, useMemo, useRef, useState } from 'react';
import type { Asset, BatchFile, ImportDraft, Preview } from '../../shared/contracts';
import { Icon, value, ImageViewer, Modal, usePreview } from '../../shared/ui';
import common from '../../styles/common.module.css';
import layout from '../../styles/layout.module.css';

type Tab = 'needs' | 'ready' | 'all';
const folderOf = (path: string) => path.split('/').slice(0, -1).join('/');

/** Batch import: automatic pairing, with only the rows that need a decision up front. */
export function BatchPanel({
  projectId,
  assets,
  close,
  done,
  initialFiles,
  onBusy,
}: {
  projectId: string;
  assets: Asset[];
  close: () => void;
  done: (message: string) => void;
  initialFiles: BatchFile[] | null;
  onBusy: (busy: boolean) => void;
}) {
  const [large, setLarge] = useState<Preview | null>(null),
    [files, setFiles] = useState<BatchFile[]>([]),
    [checks, setChecks] = useState<Record<string, ImportDraft>>({}),
    [checkErrors, setCheckErrors] = useState<Record<string, string>>({}),
    [accepted, setAccepted] = useState<Record<string, boolean>>({}),
    [tab, setTab] = useState<Tab>('needs'),
    [scope, setScope] = useState(''),
    [reviewing, setReviewing] = useState(false),
    [busy, setBusy] = useState(false),
    [error, setError] = useState('');
  const initialized = useRef(false);
  useEffect(() => onBusy(busy), [busy]);
  useEffect(() => {
    if (initialized.current || !initialFiles) return;
    initialized.current = true;
    setBusy(true);
    void acceptRows(initialFiles).finally(() => setBusy(false));
  }, [initialFiles]);
  async function acceptRows(rows: BatchFile[]) {
    setFiles(rows);
    setChecks({});
    setCheckErrors({});
    setAccepted({});
    setTab('needs');
    for (const f of rows) if (f.assetId && !f.error) await inspect(f, f.assetId);
  }
  async function inspect(f: BatchFile, id: string | null) {
    setAccepted((a) => ({ ...a, [f.token]: false }));
    setChecks((c) => {
      const next = { ...c };
      delete next[f.token];
      return next;
    });
    setCheckErrors((c) => {
      const next = { ...c };
      delete next[f.token];
      return next;
    });
    if (!id) return;
    try {
      // The check waits its turn for the core in the shell, so "busy" never reaches here.
      const c = value(await api.manager.inspectBatch(f.token, id));
      setChecks((x) => ({ ...x, [f.token]: c }));
    } catch (e) {
      // The row says why it cannot be checked; picking its target again checks it again.
      setCheckErrors((x) => ({ ...x, [f.token]: e instanceof Error ? e.message : t('操作失敗') }));
    }
  }
  async function load() {
    setBusy(true);
    setError('');
    try {
      const rows = value(await api.manager.chooseBatch(projectId));
      if (rows) await acceptRows(rows);
    } catch (e) {
      setError(t(String(e)));
    } finally {
      setBusy(false);
    }
  }
  const usable = useMemo(() => assets.filter((a) => !a.error), [assets]),
    folders = useMemo(() => [...new Set(usable.map((a) => folderOf(a.path)))].sort(), [usable]);
  const counts = new Map<string, number>();
  for (const f of files) if (f.assetId) counts.set(f.assetId, (counts.get(f.assetId) ?? 0) + 1);
  /** Why a row cannot be imported yet, or null when it is ready. */
  const problem = (f: BatchFile): string | null => {
    if (f.error) return t(f.error);
    if (!f.assetId) return f.candidates.length > 1 ? t('多個候選，請選擇') : t('找不到對應素材');
    if ((counts.get(f.assetId) ?? 0) > 1) return t('同一素材被配對多次');
    if (checkErrors[f.token]) return checkErrors[f.token];
    const c = checks[f.token];
    if (!c) return t('檢查中…');
    if (c.differences.length && !accepted[f.token]) return t('規格不同，需要接受');
    return null;
  };
  const ready = files.filter((f) => !problem(f)),
    needs = files.filter((f) => problem(f)),
    differing = files.filter(
      (f) => f.assetId && checks[f.token]?.differences.length && !accepted[f.token],
    ),
    shown = tab === 'needs' ? needs : tab === 'ready' ? ready : files;
  const choose = (f: BatchFile, id: string | null) => {
    setFiles((rows) => rows.map((r) => (r.token === f.token ? { ...r, assetId: id } : r)));
    setBusy(true);
    void inspect(f, id).finally(() => setBusy(false));
  };
  return (
    <section
      className={layout.batch}
      onDragOver={(e) => e.preventDefault()}
      onDrop={(e) => {
        e.preventDefault();
        e.stopPropagation();
        if (busy || large) return;
        const dropped = Array.from(e.dataTransfer.files);
        setBusy(true);
        setError('');
        void api.manager
          .dropBatch(projectId, dropped)
          .then((r) => acceptRows(value(r)))
          .catch((e) => setError(t(String(e))))
          .finally(() => setBusy(false));
      }}
    >
      <div className={layout.batchHead}>
        <h1>{t('批量匯入')}</h1>
        <button disabled={busy} onClick={() => void load()}>
          {t('選擇圖片資料夾')}
        </button>
        <label className={layout.inline}>
          {t('配對範圍')}
          <select value={scope} onChange={(e) => setScope(e.target.value)}>
            <option value="">{t('全部資料夾')}</option>
            {folders.map((f) => (
              <option key={f} value={f}>
                {f}
              </option>
            ))}
          </select>
        </label>
      </div>
      {!files.length ? (
        <div className={common.dropZone}>
          <p>{t('拖曳多張圖片到此處，或選擇圖片資料夾')}</p>
        </div>
      ) : (
        <>
          <div className={layout.tabs} role="tablist">
            {(
              [
                ['needs', t('需要處理'), needs.length],
                ['ready', t('已就緒'), ready.length],
                ['all', t('全部'), files.length],
              ] as const
            ).map(([key, name, n]) => (
              <button
                key={key}
                role="tab"
                aria-selected={tab === key}
                className={tab === key ? common.active : ''}
                onClick={() => setTab(key)}
              >
                {name} {n}
              </button>
            ))}
            {differing.length > 0 && (
              <button disabled={busy} onClick={() => setReviewing(true)}>
                {t('全部接受差異（{0}）', [differing.length])}
              </button>
            )}
          </div>
          <div className={layout.batchList}>
            {shown.map((f) => {
              const why = problem(f),
                diff = checks[f.token]?.differences ?? [];
              return (
                <div key={f.token} className={`${layout.batchRow} ${why ? layout.batchNeeds : ''}`}>
                  <BatchSource file={f} open={setLarge} />
                  <span className={layout.batchName} title={f.path}>
                    {f.path}
                  </span>
                  <Icon name="arrowRight" size={16} />
                  <AssetCombo
                    label={t('配對 ') + f.path}
                    assets={usable}
                    value={f.assetId}
                    candidates={f.candidates}
                    scope={scope}
                    disabled={busy || !!f.error}
                    onChange={(id) => choose(f, id)}
                  />
                  <span className={layout.batchState}>
                    {why ? (
                      <small className={common.warning}>{why}</small>
                    ) : (
                      <small className={common.success}>
                        {diff.length ? t('已接受差異') : t('圖片規格一致')}
                      </small>
                    )}
                    {diff.length > 0 && (
                      <small title={diff.map((d) => t(d)).join('；')}>
                        {diff.map((d) => t(d)).join('；')}
                      </small>
                    )}
                  </span>
                  {diff.length > 0 && !accepted[f.token] && (
                    <button
                      disabled={busy}
                      onClick={() => setAccepted((a) => ({ ...a, [f.token]: true }))}
                    >
                      {t('接受')}
                    </button>
                  )}
                </div>
              );
            })}
            {!shown.length && (
              <p className={common.blank}>
                {tab === 'needs' ? t('沒有需要處理的圖片。') : t('沒有圖片。')}
              </p>
            )}
          </div>
        </>
      )}
      {large && <ImageViewer preview={large} close={() => setLarge(null)} />}
      {error && <p role="status">{error}</p>}
      <div className={common.modalActions}>
        <button
          disabled={busy}
          onClick={() => {
            void api.manager.discardBatch();
            close();
          }}
        >
          {t('返回工作臺')}
        </button>
        <button
          className={common.primary}
          disabled={busy || !ready.length}
          onClick={() => {
            setBusy(true);
            setError('');
            void api.manager
              .commitBatch(
                projectId,
                ready.map((f) => ({
                  token: f.token,
                  assetId: f.assetId!,
                  accepted: !!accepted[f.token],
                })),
              )
              .then((r) => {
                value(r);
                const left = files.filter((f) => !ready.includes(f));
                const message = t('已匯入 {0} 張；尚未匯入的在下方繼續處理', [ready.length]);
                if (!left.length) {
                  done(t('已匯入 {0} 張', [ready.length]));
                  close();
                } else {
                  done(message);
                  setFiles(left);
                  setTab('needs');
                }
              })
              .catch((e) => setError(t(String(e))))
              .finally(() => setBusy(false));
          }}
        >
          {t('匯入 {0} 張', [ready.length])}
        </button>
      </div>
      {reviewing && (
        <Modal title={t('接受全部差異？')} close={() => setReviewing(false)} wide>
          <div className={layout.reviewList}>
            {differing.map((f) => (
              <p key={f.token}>
                <strong>{f.path}</strong>
                <br />
                {checks[f.token].differences.map((d) => t(d)).join('；')}
              </p>
            ))}
          </div>
          <div className={common.modalActions}>
            <button onClick={() => setReviewing(false)}>{t('取消')}</button>
            <button
              className={common.primary}
              onClick={() => {
                setAccepted((a) => ({
                  ...a,
                  ...Object.fromEntries(differing.map((f) => [f.token, true])),
                }));
                setReviewing(false);
              }}
            >
              {t('接受 {0} 張', [differing.length])}
            </button>
          </div>
        </Modal>
      )}
    </section>
  );
}

/**
 * Searchable target picker: suggested matches first (with thumbnails), then the other assets
 * grouped by folder, folded until opened or searched.
 */
function AssetCombo({
  label,
  assets,
  value: current,
  candidates,
  scope,
  disabled,
  onChange,
}: {
  label: string;
  assets: Asset[];
  value: string | null;
  candidates: string[];
  scope: string;
  disabled: boolean;
  onChange: (id: string | null) => void;
}) {
  const [open, setOpen] = useState(false),
    [query, setQuery] = useState(''),
    [expanded, setExpanded] = useState<string[]>([]),
    ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const away = (e: MouseEvent) => {
      if (!ref.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener('mousedown', away);
    return () => document.removeEventListener('mousedown', away);
  }, [open]);
  const selected = assets.find((a) => a.id === current),
    q = query.trim().toLowerCase(),
    inScope = assets.filter((a) => !scope || a.path.startsWith(scope + '/')),
    suggested = candidates
      .map((id) => assets.find((a) => a.id === id))
      .filter((a): a is Asset => !!a),
    matching = inScope.filter((a) => !q || a.path.toLowerCase().includes(q)),
    groups = new Map<string, Asset[]>();
  for (const a of matching) {
    const f = folderOf(a.path);
    groups.set(f, [...(groups.get(f) ?? []), a]);
  }
  const pick = (id: string | null) => {
    onChange(id);
    setOpen(false);
    setQuery('');
  };
  const item = (a: Asset, thumb = false) => (
    <button
      key={a.id}
      role="option"
      aria-selected={a.id === current}
      className={a.id === current ? common.active : ''}
      onClick={() => pick(a.id)}
    >
      {thumb && <ComboThumb id={a.id} />}
      <span title={a.path}>{a.path.split('/').pop()}</span>
      <small>{folderOf(a.path)}</small>
    </button>
  );
  return (
    <div className={layout.combo} ref={ref}>
      <button
        aria-label={label}
        aria-haspopup="listbox"
        aria-expanded={open}
        disabled={disabled}
        onClick={() => setOpen((o) => !o)}
      >
        {selected ? selected.path : t('選擇素材…')}
      </button>
      {open && (
        <div className={layout.comboList} role="listbox" aria-label={label}>
          <input
            autoFocus
            aria-label={t('搜尋素材')}
            placeholder={t('輸入檔名搜尋…')}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
          {suggested.length > 0 && !q && (
            <>
              <small className={layout.comboGroup}>{t('建議')}</small>
              {suggested.map((a) => item(a, true))}
            </>
          )}
          {[...groups].map(([folder, rows]) => {
            const shown = q || groups.size === 1 || expanded.includes(folder);
            return (
              <React.Fragment key={folder}>
                <button
                  className={layout.comboGroup}
                  aria-expanded={!!shown}
                  onClick={() =>
                    setExpanded((x) =>
                      x.includes(folder) ? x.filter((y) => y !== folder) : [...x, folder],
                    )
                  }
                >
                  <Icon name={shown ? 'chevronDown' : 'chevronRight'} size={14} />
                  {folder} ({rows.length})
                </button>
                {shown && rows.map((a) => item(a))}
              </React.Fragment>
            );
          })}
          {!matching.length && <small>{t('沒有符合條件的素材')}</small>}
          {current && (
            <button className={layout.comboClear} onClick={() => pick(null)}>
              {t('不匯入這張')}
            </button>
          )}
        </div>
      )}
    </div>
  );
}

function ComboThumb({ id }: { id: string }) {
  const src = usePreview(id, null);
  return <span className={layout.comboThumb}>{src && <img src={src} alt="" />}</span>;
}

function BatchSource({ file, open }: { file: BatchFile; open: (p: Preview) => void }) {
  const ref = useRef<HTMLDivElement>(null),
    [preview, setPreview] = useState<Preview | null>(null),
    [busy, setBusy] = useState(false);
  useEffect(() => {
    if (file.error) return;
    let alive = true,
      started = false;
    const observer = new IntersectionObserver(
      (entries) => {
        if (started || !entries.some((e) => e.isIntersecting)) return;
        started = true;
        void api.manager
          .previewBatch(file.token)
          .then((r) => {
            if (alive && r.ok) setPreview(r.value);
          })
          .catch(() => {});
      },
      { rootMargin: '100px' },
    );
    if (ref.current) observer.observe(ref.current);
    return () => {
      alive = false;
      observer.disconnect();
    };
  }, [file.token]);
  return (
    <div ref={ref} className={layout.batchThumb}>
      {preview && (
        <button
          className={common.batchPreview}
          disabled={busy}
          aria-label={t('放大匯入圖片 ') + file.name}
          onClick={() => {
            setBusy(true);
            void api.manager
              .previewBatch(file.token, true)
              .then((r) => open(value(r)))
              .catch(() => {})
              .finally(() => setBusy(false));
          }}
        >
          <img src={preview.dataUrl} alt={file.name} />
        </button>
      )}
    </div>
  );
}
