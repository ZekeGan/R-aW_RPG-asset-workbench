import { t } from '../../i18n';
import { api } from '../../shared/tauri-bridge';
import React, { useState } from 'react';
import type { Asset, ImportDraft, VersionState } from '../../shared/contracts';
import { Modal, value } from '../../shared/ui';
import common from '../../styles/common.module.css';
export function UploadDialog({
  asset,
  draft,
  close,
  done,
  onBusy,
}: {
  asset: Asset;
  draft: ImportDraft;
  close: () => void;
  done: (next: VersionState) => Promise<void>;
  onBusy: (busy: boolean) => void;
}) {
  const [accepted, setAccepted] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  async function run(commit: boolean) {
    setBusy(true);
    onBusy(true);
    setError('');
    try {
      if (commit) {
        await done(value(await api.versions.commit(draft.token, accepted)));
      } else value(await api.versions.discard(draft.token));
      close();
    } catch (e) {
      setError(t(String(e)));
    } finally {
      setBusy(false);
      onBusy(false);
    }
  }
  return (
    <Modal title={t('上傳替換圖片')} busy={busy} close={() => void run(false)}>
      <p className={common.path}>{asset.path}</p>
      <div className={common.image}>
        <img src={draft.preview.dataUrl} alt={t('待匯入圖片')} />
      </div>
      <p>
        {draft.preview.name} · {draft.preview.width} × {draft.preview.height}
      </p>
      {!!draft.differences.length && (
        <>
          <h3 className={common.warning}>{t('圖片規格與原圖不同')}</h3>
          {draft.differences.map((d) => (
            <p key={d}>{t(d)}</p>
          ))}
          <label className={common.checkLabel}>
            <input
              type="checkbox"
              checked={accepted}
              disabled={busy}
              onChange={(e) => setAccepted(e.target.checked)}
            />
            {t('我接受以上差異')}
          </label>
        </>
      )}
      <p role="alert">{error}</p>
      <div className={common.modalActions}>
        <button disabled={busy} onClick={() => void run(false)}>
          {t('取消')}
        </button>
        <button
          className={common.primary}
          disabled={busy || (!!draft.differences.length && !accepted)}
          onClick={() => void run(true)}
        >
          {t('確認匯入')}
        </button>
      </div>
    </Modal>
  );
}
