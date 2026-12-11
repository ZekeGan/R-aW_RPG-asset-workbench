import { t } from '../../i18n';
import { useState } from 'react';
import { Modal } from '../../shared/ui';
import common from '../../styles/common.module.css';

/** Which assets to export: the ticked ones, the current filter or the whole project. */
export type ExportScope = 'selected' | 'current' | 'project';
/** Export the original, or the selected version (the original when nothing is selected). */
export type ExportSource = 'original' | 'active';

export function ExportDialog({
  selectedCount,
  initialScope,
  source,
  setSource,
  busy,
  exportImages,
  close,
}: {
  selectedCount: number;
  initialScope: ExportScope;
  /** Kept by the caller so the choice stays for the next export. */
  source: ExportSource;
  setSource: (source: ExportSource) => void;
  busy: boolean;
  exportImages: (scope: ExportScope) => void;
  close: () => void;
}) {
  const [scope, setScope] = useState(initialScope);
  return (
    <Modal title={t('匯出圖片')} close={close} busy={busy}>
      <label>
        {t('範圍')}
        <select value={scope} onChange={(e) => setScope(e.target.value as ExportScope)}>
          <option value="selected">{t('勾選的素材（{0}）', [selectedCount])}</option>
          <option value="current">{t('目前篩選範圍')}</option>
          <option value="project">{t('整個專案')}</option>
        </select>
      </label>
      <label>
        {t('來源')}
        <select value={source} onChange={(e) => setSource(e.target.value as ExportSource)}>
          <option value="original">{t('原圖')}</option>
          <option value="active">{t('選用版本（無選用則原圖）')}</option>
        </select>
      </label>
      <div className={common.modalActions}>
        <button disabled={busy} onClick={close}>
          {t('取消')}
        </button>
        <button
          className={common.primary}
          disabled={busy || (scope === 'selected' && !selectedCount)}
          onClick={() => exportImages(scope)}
        >
          {t('選擇目的地並匯出')}
        </button>
      </div>
    </Modal>
  );
}
