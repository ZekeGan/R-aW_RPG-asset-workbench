import { t } from '../../i18n';
import { Icon } from '../../shared/ui';
import type { Workspace } from './useWorkspace';
import common from '../../styles/common.module.css';
import layout from '../../styles/layout.module.css';

/**
 * The right side of the bottom tray while a project is open: location and scan alerts, how much is
 * pending, and "Review and apply".
 */
export function WorkspaceTray({ workspace }: { workspace: Workspace }) {
  const { availability, scanned, locked, openOps } = workspace;
  const pending = workspace.filter.pendingIds.length;
  if (!workspace.project) return null;
  const project = workspace.project;
  let summary = t('沒有待套用');
  if (openOps) summary = t('有未完成的操作');
  else if (pending) summary = t('{0} 張待套用', [pending]);
  return (
    <>
      {!availability.online && (
        <span className={layout.trayAlert} role="alert">
          {availability.error ? t(availability.error) : t('正在檢查遊戲位置…')}
          <button disabled={locked} onClick={() => workspace.setSettings(true)}>
            {t('重新連結')}
          </button>
        </span>
      )}
      {!scanned && (
        <span className={layout.trayAlert} role="alert">
          {t('第一次掃描沒有完成，請刪除專案後重新建立')}
          <button disabled={locked} onClick={() => workspace.askDelete(project)}>
            {t('刪除專案…')}
          </button>
        </span>
      )}
      <span className={`${layout.dot} ${pending ? layout.dotPending : ''}`} />
      <strong>{summary}</strong>
      <button
        className={common.primary}
        disabled={locked || !availability.online || (!openOps && (!pending || !scanned))}
        onClick={() => workspace.setSheet({ kind: 'apply', ids: [] })}
      >
        {openOps ? t('處理未完成操作') : t('檢視並套用')}
        {!openOps && <Icon name="arrowRight" size={16} />}
      </button>
    </>
  );
}
