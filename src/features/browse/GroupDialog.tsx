import { t } from '../../i18n';
import { useState } from 'react';
import type { Group } from '../../shared/contracts';
import { Modal } from '../../shared/ui';
import common from '../../styles/common.module.css';

export type GroupAction = 'create' | 'rename' | 'add' | 'delete';

/**
 * Create or rename a custom group, add the ticked assets to one, or delete the current group.
 * `submit` gets the typed name (create, rename) or the chosen group (add).
 */
export function GroupDialog({
  action,
  groups,
  currentName,
  initialName = '',
  initialTarget = '',
  busy,
  submit,
  close,
}: {
  action: GroupAction;
  groups: Group[];
  /** The group being renamed or deleted. */
  currentName: string | undefined;
  initialName?: string;
  initialTarget?: string;
  busy: boolean;
  submit: (name: string, target: string) => void;
  close: () => void;
}) {
  const [name, setName] = useState(initialName);
  const [target, setTarget] = useState(initialTarget);
  // What the dialog asks for: a name, the group to add to, or which group is deleted.
  let field = <p>{currentName}</p>;
  if (action === 'create' || action === 'rename') {
    field = (
      <label>
        {t('群組名稱')}
        {/* oxlint-disable-next-line jsx-a11y/no-autofocus -- a dialog opened to type a name starts in its field */}
        <input autoFocus value={name} maxLength={80} onChange={(e) => setName(e.target.value)} />
      </label>
    );
  } else if (action === 'add') {
    field = (
      <select aria-label={t('目標群組')} value={target} onChange={(e) => setTarget(e.target.value)}>
        {groups.map((g) => (
          <option key={g.id} value={g.id}>
            {g.name}
          </option>
        ))}
      </select>
    );
  }
  return (
    <Modal
      title={
        {
          create: t('建立群組'),
          rename: t('重新命名群組'),
          add: t('加入群組'),
          delete: t('刪除群組'),
        }[action]
      }
      busy={busy}
      close={close}
    >
      {field}
      <div className={common.modalActions}>
        <button disabled={busy} onClick={close}>
          {t('取消')}
        </button>
        <button
          className={action === 'delete' ? common.danger : common.primary}
          disabled={busy || ((action === 'create' || action === 'rename') && !name.trim())}
          onClick={() => submit(name, target)}
        >
          {action === 'delete' ? t('刪除群組') : t('確認')}
        </button>
      </div>
    </Modal>
  );
}
