import { t } from '../../i18n';
import { api } from '../../shared/tauri-bridge';
import React, { useEffect, useState } from 'react';
import type { Asset, OperationRecord, Project, VersionState } from '../../shared/contracts';
import { Icon, Modal, value, usePreview } from '../../shared/ui';
import common from '../../styles/common.module.css';
import layout from '../../styles/layout.module.css';

export const operationLabels: Record<string, string> = {
  committed: t('操作完成'),
  recovered: t('已恢復至操作前'),
  cancelled: t('寫入前取消'),
  preparing: t('準備曾中斷'),
  prepared: t('備份完成，操作未結束'),
  applying: t('寫入曾中斷'),
  recovering: t('恢復曾中斷'),
  recovery_failed: t('恢復未完成'),
};
export const unfinished = (records: OperationRecord[]) =>
  records.filter((o) => !['committed', 'recovered', 'cancelled'].includes(o.status));

/**
 * Writing to the game: the list of what changes, ticked by default for apply. The button is the
 * confirmation; the core still blocks external changes, backs up, writes atomically and recovers.
 */
export function ApplySheet({
  project,
  assets,
  states,
  kind,
  preselected,
  online,
  close,
  done,
  onBusy,
}: {
  project: Project;
  assets: Asset[];
  states: Record<string, VersionState>;
  kind: 'apply' | 'restore';
  preselected: string[];
  online: boolean;
  close: () => void;
  done: (message: string) => Promise<void>;
  onBusy: (busy: boolean) => void;
}) {
  const rows = assets.filter((a) => {
    const st = states[a.id];
    return !a.error && st && (kind === 'apply' ? st.active !== st.deployed : !!st.deployed);
  });
  const [chosen, setChosen] = useState<string[]>(() =>
    kind === 'apply' ? rows.map((a) => a.id) : preselected,
  );
  const [records, setRecords] = useState<OperationRecord[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const open = unfinished(records);
  const scanned = ['ready', 'warnings'].includes(project.status);
  async function reload() {
    setRecords(value(await api.operations.list(project.id)));
  }
  useEffect(() => {
    void api.operations
      .list(project.id)
      .then((r) => setRecords(value(r)))
      .catch((e) => setError(t(String(e))));
  }, [project.id]);
  async function run(fn: () => Promise<string>) {
    setBusy(true);
    onBusy(true);
    setError(t('檢查備份、外部變更與檔案完整性…'));
    try {
      const message = await fn();
      setError('');
      await done(message);
    } catch (e) {
      setError(t(String(e)));
      await reload().catch(() => {});
    } finally {
      setBusy(false);
      onBusy(false);
    }
  }
  const toggle = (id: string, on: boolean) =>
    setChosen((x) => (on ? [...x, id] : x.filter((y) => y !== id)));
  const count = chosen.filter((id) => rows.some((a) => a.id === id)).length;
  return (
    <Modal
      title={kind === 'apply' ? t('套用到遊戲') : t('還原遊戲圖片')}
      busy={busy}
      close={close}
      wide
    >
      <p className={common.path}>
        {t('遊戲位置')} {project.root}
      </p>
      {!online && (
        <p role="alert" className={common.warning}>
          {t('遊戲位置無法驗證，套用／還原已停用。')}
        </p>
      )}
      {kind === 'apply' && !scanned && (
        <p role="alert" className={common.warning}>
          {t('第一次掃描沒有完成，請刪除專案後重新建立；目前無法套用到遊戲')}
        </p>
      )}
      {open.map((o) => (
        <section key={o.id} className={common.recoveryCard}>
          <h3 className={common.warning}>{operationLabels[o.status] || o.status}</h3>
          <p>{o.error ? t(o.error) : t('發現未完成操作。恢復後回到該次操作開始前的版本。')}</p>
          <button
            className={common.primary}
            disabled={busy || !online}
            onClick={() =>
              void run(async () => {
                value(await api.operations.recover(project.id, o.id, true));
                await reload();
                return t('已恢復至操作前');
              })
            }
          >
            {t('恢復到操作前')}
          </button>
        </section>
      ))}
      <div className={layout.sheetHead}>
        <label className={common.checkLabel}>
          <input
            type="checkbox"
            aria-label={t('全選')}
            checked={rows.length > 0 && count === rows.length}
            disabled={busy || !rows.length}
            onChange={(e) => setChosen(e.target.checked ? rows.map((a) => a.id) : [])}
          />
          {t('已選 {0} / {1} 張', [count, rows.length])}
        </label>
      </div>
      <div className={layout.sheetList}>
        {rows.map((a) => {
          const st = states[a.id];
          const from = st.versions.find((v) => v.id === st.deployed);
          const to = kind === 'apply' ? st.versions.find((v) => v.id === st.active) : undefined;
          return (
            <label key={a.id} className={layout.sheetRow}>
              <input
                type="checkbox"
                aria-label={t('操作 ') + a.path}
                disabled={busy}
                checked={chosen.includes(a.id)}
                onChange={(e) => toggle(a.id, e.target.checked)}
              />
              <SheetImage asset={a} version={st.deployed} />
              <Icon name="arrowRight" size={16} />
              <SheetImage asset={a} version={kind === 'apply' ? st.active : null} />
              <span className={layout.sheetPath} title={a.path}>
                {a.path}
              </span>
              <small>
                {from ? `V${from.number}` : t('原圖')} {'→'} {to ? `V${to.number}` : t('原圖')}
              </small>
            </label>
          );
        })}
        {!rows.length && (
          <p className={common.blank}>
            {kind === 'apply' ? t('目前沒有待套用素材。') : t('目前沒有寫進遊戲的替換圖。')}
          </p>
        )}
      </div>
      {error && <p role="status">{error}</p>}
      <div className={common.modalActions}>
        <button disabled={busy} onClick={close}>
          {t('取消')}
        </button>
        <button
          className={common.primary}
          disabled={busy || !online || !!open.length || !count || (kind === 'apply' && !scanned)}
          onClick={() =>
            void run(async () => {
              const ids = chosen.filter((id) => rows.some((a) => a.id === id));
              const op = value(await api.operations.execute(project.id, kind, ids, true));
              return t(kind === 'apply' ? '已套用 {0} 張到遊戲' : '已還原 {0} 張為原圖', [
                op.items.length,
              ]);
            })
          }
        >
          {busy
            ? t('處理中，請勿關閉')
            : t(kind === 'apply' ? '套用 {0} 張' : '還原 {0} 張', [count])}
        </button>
      </div>
      {records.length > 0 && (
        <details className={common.operationLog}>
          <summary>{t('操作紀錄（{0}）', [records.length])}</summary>
          {records.map((o) => (
            <p key={o.id}>
              {o.kind === 'apply' ? t('套用') : t('還原')} · {operationLabels[o.status] || o.status}{' '}
              · {t('{0} 張', [o.items.length])}
              {o.error && ` · ${t(o.error)}`}
            </p>
          ))}
        </details>
      )}
    </Modal>
  );
}

function SheetImage({ asset, version }: { asset: Asset; version: string | null }) {
  const src = usePreview(asset.id, version);
  return <span className={layout.sheetImage}>{src && <img src={src} alt="" />}</span>;
}
