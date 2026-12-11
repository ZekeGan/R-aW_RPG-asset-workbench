import { t, getLocale } from '../../i18n';
import { api } from '../../shared/tauri-bridge';
import React, { useEffect, useState } from 'react';
import type { Asset, ImportDraft, VersionState } from '../../shared/contracts';
import { Icon, Modal, value, usePreview, type ToastState } from '../../shared/ui';
import { Thumbnail } from './Thumbnail';
import common from '../../styles/common.module.css';
import layout from '../../styles/layout.module.css';

export type Background = 'checker' | 'white' | 'black' | 'custom';
type Mode = 'side' | 'slider' | 'flip';

/**
 * The side panel that replaced the detail page: compare, upload, versions, export. It is mounted per
 * asset (keyed by the asset id), so a pending upload or an error never carries over to another one.
 */
export function Inspector({
  asset,
  state,
  online,
  locked,
  background,
  color,
  setBackground,
  setColor,
  refresh,
  notify,
  onBusy,
  openLarge,
  restore,
  close,
}: {
  asset: Asset;
  state: VersionState | undefined;
  online: boolean;
  locked: boolean;
  background: Background;
  color: string;
  setBackground: (b: Background) => void;
  setColor: (c: string) => void;
  refresh: () => Promise<void>;
  notify: (toast: ToastState) => void;
  onBusy: (busy: boolean) => void;
  openLarge: (asset: Asset, version: string | null) => void;
  restore: (assetId: string) => void;
  close: () => void;
}) {
  const [mode, setMode] = useState<Mode>(
    () => (localStorage.getItem('raw-compare') as Mode) || 'side',
  );
  const [slider, setSlider] = useState(50);
  const [flipActive, setFlipActive] = useState(true);
  const [draft, setDraft] = useState<ImportDraft | null>(null);
  const [removing, setRemoving] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  useEffect(() => {
    try {
      localStorage.setItem('raw-compare', mode);
    } catch {}
  }, [mode]);
  const versions = (state?.versions ?? []).toSorted((a, b) => b.number - a.number);
  const active = versions.find((v) => v.id === state?.active);
  const deployed = versions.find((v) => v.id === state?.deployed);
  const label = (v: typeof active) => (v ? `V${v.number}` : t('原圖'));
  const disabled = busy || locked || !!asset.error;
  const baseSrc = usePreview(asset.id, state?.deployed ?? null);
  const topSrc = usePreview(asset.id, state?.active ?? null);
  async function run(fn: () => Promise<void>) {
    setBusy(true);
    onBusy(true);
    setError('');
    try {
      await fn();
    } catch (e) {
      setError(t(String(e)));
    } finally {
      setBusy(false);
      onBusy(false);
    }
  }
  /** Switching the selection never writes to the game, so it needs no dialog: the toast undoes it. */
  const switchTo = (version: string | null) =>
    run(async () => {
      const previous = state?.active ?? null;
      const target = versions.find((v) => v.id === version);
      value(await api.versions.select(asset.id, version));
      await refresh();
      notify({
        text: t('{0} 已換成 {1}', [asset.path.split('/').pop(), label(target)]),
        undo: async () => {
          value(await api.versions.select(asset.id, previous));
          await refresh();
        },
      });
    });
  const commit = () =>
    run(async () => {
      if (!draft) return;
      const previous = state?.active ?? null;
      const next = value(await api.versions.commit(draft.token, draft.differences.length > 0));
      const created = next.versions.find((v) => v.id === next.active);
      setDraft(null);
      await refresh();
      notify({
        text: t('{0} 已匯入 {1}', [asset.path.split('/').pop(), label(created)]),
        undo: async () => {
          value(await api.versions.select(asset.id, previous));
          await refresh();
        },
      });
    });
  const discard = () =>
    run(async () => {
      if (draft) value(await api.versions.discard(draft.token));
      setDraft(null);
    });
  const exportOne = (source: 'original' | 'active') =>
    run(async () => {
      const r = value(await api.versions.export([asset.id], source));
      if (r) {
        setError(
          t('匯出 {0}；略過 {1}；失敗 {2} {3}', [
            r.completed.length,
            r.skipped.length,
            r.failed.length,
            r.failed.map((x) => x.error).join('；'),
          ]),
        );
      }
    });
  const cells = [
    { name: deployed ? t('原圖') : t('原圖 · 遊戲中'), version: null as string | null },
    ...(deployed ? [{ name: t('遊戲中 {0}', [label(deployed)]), version: deployed.id }] : []),
    ...(state && state.active !== state.deployed
      ? [{ name: t('選用 {0} · 待套用', [label(active)]), version: state.active }]
      : []),
  ];
  const same = (state?.active ?? null) === (state?.deployed ?? null);
  let comparison: React.ReactNode;
  if (mode === 'side') {
    comparison = (
      <div className={layout.compareGrid}>
        {cells.map((c) => (
          <CompareCell
            key={c.name}
            asset={asset}
            version={c.version}
            name={c.name}
            open={() => openLarge(asset, c.version)}
          />
        ))}
      </div>
    );
  } else if (same) {
    comparison = <p className={layout.note}>{t('選用與遊戲中相同，沒有可比對的變更。')}</p>;
  } else if (mode === 'slider') {
    comparison = (
      <>
        <div className={layout.stack}>
          {baseSrc && <img src={baseSrc} alt={t('遊戲中')} />}
          {topSrc && (
            <img src={topSrc} alt={t('選用')} style={{ clipPath: `inset(0 0 0 ${slider}%)` }} />
          )}
          <span className={layout.sliderLine} style={{ left: `${slider}%` }} />
        </div>
        <label className={layout.sliderLabel}>
          {t('遊戲中')}
          <input
            type="range"
            min="0"
            max="100"
            value={slider}
            aria-label={t('比對位置')}
            onChange={(e) => setSlider(Number(e.target.value))}
          />
          {t('選用')}
        </label>
      </>
    );
  } else {
    comparison = (
      <>
        <div className={layout.stack}>
          {(flipActive ? topSrc : baseSrc) && (
            <img src={flipActive ? topSrc : baseSrc} alt={flipActive ? t('選用') : t('遊戲中')} />
          )}
        </div>
        <button onClick={() => setFlipActive((f) => !f)}>
          {flipActive ? t('目前顯示：選用（按一下切換）') : t('目前顯示：遊戲中（按一下切換）')}
        </button>
      </>
    );
  }
  return (
    // oxlint-disable-next-line jsx-a11y/no-noninteractive-element-interactions -- a file drop target; "Upload replacement" is the keyboard way
    <aside
      className={layout.inspector}
      data-bg={background}
      style={{ '--preview-color': color } as React.CSSProperties}
      onDragOver={(e) => e.preventDefault()}
      onDrop={(e) => {
        e.preventDefault();
        e.stopPropagation();
        const files = Array.from(e.dataTransfer.files);
        if (disabled || draft) return;
        if (files.length !== 1) {
          return setError(t('這裡只接受一張圖片；多張請拖到素材清單做批量匯入。'));
        }
        void run(async () => setDraft(value(await api.versions.drop(asset.id, files))));
      }}
    >
      <div className={layout.inspectorHead}>
        <div>
          <h2 title={asset.path}>{asset.path.split('/').pop()}</h2>
          <small title={asset.path}>
            {asset.error ? t(asset.error) : `${asset.width} × ${asset.height}`}
          </small>
        </div>
        <button className={layout.iconButton} aria-label={t('收合檢視面板')} onClick={close}>
          <Icon name="chevronRight" />
        </button>
      </div>
      <div className={layout.compareTools}>
        <div className={layout.segmented} role="group" aria-label={t('比對方式')}>
          {(
            [
              ['side', t('並排')],
              ['slider', t('滑桿')],
              ['flip', t('切換')],
            ] as const
          ).map(([m, name]) => (
            <button
              key={m}
              aria-pressed={mode === m}
              className={mode === m ? common.active : ''}
              onClick={() => setMode(m)}
            >
              {name}
            </button>
          ))}
        </div>
        <select
          aria-label={t('預覽背景')}
          value={background}
          onChange={(e) => setBackground(e.target.value as Background)}
        >
          <option value="checker">{t('棋盤格')}</option>
          <option value="white">{t('白色')}</option>
          <option value="black">{t('黑色')}</option>
          <option value="custom">{t('自訂')}</option>
        </select>
        {background === 'custom' && (
          <input
            type="color"
            aria-label={t('自訂背景色')}
            value={color}
            onChange={(e) => setColor(e.target.value)}
          />
        )}
      </div>
      {comparison}
      {draft ? (
        <section className={layout.draft}>
          <div className={layout.draftImage}>
            <img src={draft.preview.dataUrl} alt={t('待匯入圖片')} />
          </div>
          <small>
            {draft.preview.name} · {draft.preview.width} × {draft.preview.height}
          </small>
          {draft.differences.length > 0 && (
            <div className={layout.differences}>
              <strong>{t('圖片規格與原圖不同')}</strong>
              {draft.differences.map((d) => (
                <span key={d}>{t(d)}</span>
              ))}
            </div>
          )}
          <div className={layout.actions}>
            <button className={common.primary} disabled={busy} onClick={() => void commit()}>
              {draft.differences.length ? t('接受差異並匯入') : t('確認匯入')}
            </button>
            <button disabled={busy} onClick={() => void discard()}>
              {t('捨棄')}
            </button>
          </div>
        </section>
      ) : (
        <div className={layout.actions}>
          <button
            className={common.primary}
            disabled={disabled}
            onClick={() =>
              void run(async () => setDraft(value(await api.versions.choose(asset.id))))
            }
          >
            <Icon name="upload" size={16} />
            {t('上傳替換圖片')}
          </button>
          {state?.deployed && (
            <button disabled={disabled || !online} onClick={() => restore(asset.id)}>
              {t('還原這張為原圖')}
            </button>
          )}
        </div>
      )}
      <section className={layout.versions}>
        <h3>{t('版本')}</h3>
        {versions.map((v) => (
          <article key={v.id} className={layout.versionRow}>
            <button
              className={layout.versionThumb}
              aria-label={t('預覽 V{0}', [v.number])}
              onClick={() => openLarge(asset, v.id)}
            >
              <Thumbnail asset={asset} version={v.id} className={layout.versionImage} />
            </button>
            <div className={layout.versionInfo}>
              <strong>
                V{v.number}
                {v.id === state?.active && (
                  <span className={layout.markActive}>
                    <Icon name="dot" size={10} />
                    {t('選用')}
                  </span>
                )}
                {v.id === state?.deployed && (
                  <span className={layout.markGame}>
                    <Icon name="diamond" size={10} />
                    {t('遊戲中')}
                  </span>
                )}
              </strong>
              <small title={v.name}>
                {v.width} × {v.height} · {new Date(v.created).toLocaleDateString(getLocale())}
                {v.differences !== '[]' && (
                  <span className={common.warning} title={t('規格不同')}>
                    {' · '}
                    <Icon name="alert" size={12} />
                  </span>
                )}
              </small>
            </div>
            <div className={layout.versionActions}>
              {v.id !== state?.active && (
                <button disabled={disabled} onClick={() => void switchTo(v.id)}>
                  {t('換成這版')}
                </button>
              )}
              {v.id !== state?.deployed && (
                <button
                  className={common.danger}
                  aria-label={t('刪除 V{0}', [v.number])}
                  disabled={disabled}
                  onClick={() => setRemoving(v.id)}
                >
                  {t('刪除')}
                </button>
              )}
            </div>
          </article>
        ))}
        <article className={layout.versionRow}>
          <button
            className={layout.versionThumb}
            aria-label={t('預覽原圖')}
            onClick={() => openLarge(asset, null)}
          >
            <Thumbnail asset={asset} className={layout.versionImage} />
          </button>
          <div className={layout.versionInfo}>
            <strong>
              {t('原圖')}
              {state && !state.active && (
                <span className={layout.markActive}>
                  <Icon name="dot" size={10} />
                  {t('選用')}
                </span>
              )}
              {state && !state.deployed && (
                <span className={layout.markGame}>
                  <Icon name="diamond" size={10} />
                  {t('遊戲中')}
                </span>
              )}
            </strong>
          </div>
          <div className={layout.versionActions}>
            {!!state?.active && (
              <button disabled={disabled} onClick={() => void switchTo(null)}>
                {t('換回原圖')}
              </button>
            )}
          </div>
        </article>
      </section>
      <div className={layout.actions}>
        <button disabled={disabled} onClick={() => void exportOne('original')}>
          <Icon name="download" size={16} />
          {t('匯出原圖')}
        </button>
        <button disabled={disabled} onClick={() => void exportOne('active')}>
          <Icon name="download" size={16} />
          {t('匯出選用版本')}
        </button>
      </div>
      {(busy || error) && (
        <p role="status" className={common.warning}>
          {busy ? t('處理中…') : error}
        </p>
      )}
      {removing && (
        <Modal title={t('永久刪除此版本？')} busy={busy} close={() => setRemoving(null)}>
          <p>
            {asset.path} · {label(versions.find((v) => v.id === removing))}
          </p>
          <p>{t('圖片與上傳紀錄會被刪除，且無法復原。')}</p>
          <div className={common.modalActions}>
            <button disabled={busy} onClick={() => setRemoving(null)}>
              {t('取消')}
            </button>
            <button
              className={common.danger}
              disabled={busy}
              onClick={() =>
                void run(async () => {
                  value(await api.versions.remove(asset.id, removing, true));
                  setRemoving(null);
                  await refresh();
                })
              }
            >
              {t('永久刪除')}
            </button>
          </div>
        </Modal>
      )}
    </aside>
  );
}

function CompareCell({
  asset,
  version,
  name,
  open,
}: {
  asset: Asset;
  version: string | null;
  name: string;
  open: () => void;
}) {
  const src = usePreview(asset.error ? null : asset.id, version);
  return (
    <figure className={layout.cell}>
      <button
        className={layout.frame}
        aria-label={t('放大圖片 ') + name}
        onClick={open}
        disabled={!src}
      >
        {src && <img src={src} alt={name} />}
      </button>
      <figcaption>{name}</figcaption>
    </figure>
  );
}
