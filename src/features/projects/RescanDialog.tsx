import { t } from '../../i18n';
import type { ScanPlan, ScanProgress } from '../../shared/contracts';
import { Modal } from '../../shared/ui';
import { ScanMeter } from '../../shared/ScanMeter';
import common from '../../styles/common.module.css';
import layout from '../../styles/layout.module.css';

/** "Scan for new assets": what the rescan would add, then the scan itself with its progress. */
export function RescanDialog({
  plan,
  busy,
  progress,
  confirm,
  cancelScan,
  close,
}: {
  plan: ScanPlan;
  busy: boolean;
  progress: ScanProgress | null;
  confirm: () => void;
  cancelScan: () => void;
  close: () => void;
}) {
  return (
    <Modal title={t('確認掃描差異')} busy={busy} close={close}>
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
              （{plan[kind].length}）
            </summary>
            <ul>
              {plan[kind].map((path) => (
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
          <button onClick={cancelScan}>{t('取消掃描')}</button>
        ) : (
          <button disabled={busy} onClick={close}>
            {t('取消')}
          </button>
        )}
        <button className={common.primary} disabled={busy} onClick={confirm}>
          {busy ? t('掃描中…') : t('確認新增')}
        </button>
      </div>
    </Modal>
  );
}
