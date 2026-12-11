import { t } from '../../i18n';
import React, { useState } from 'react';
import type { Asset, Group } from '../../shared/contracts';
import { Icon } from '../../shared/ui';
import common from '../../styles/common.module.css';
import layout from '../../styles/layout.module.css';

/** The expand/collapse arrow of a section or folder. */
const arrow = (open: boolean) => <Icon name={open ? 'chevronDown' : 'chevronRight'} size={14} />;

export function Sidebar({
  projectId,
  assets,
  groups,
  pending,
  live,
  folder,
  group,
  choose,
  create,
}: {
  projectId: string;
  assets: Asset[];
  groups: Group[];
  /** Assets whose selection is not in the game yet, shown as a count beside each folder. */
  pending: string[];
  /** Assets whose selected version is the one in the game. */
  live: string[];
  folder: string;
  group: string;
  choose: (folder: string, group: string) => void;
  create: () => void;
}) {
  const key = `sidebar:${projectId}`;
  const [closed, setClosed] = useState<string[]>(() => {
    try {
      const v = JSON.parse(localStorage.getItem(key) || '[]');
      return Array.isArray(v) ? v.filter((x) => typeof x === 'string') : [];
    } catch {
      return [];
    }
  });
  const toggle = (id: string) =>
    setClosed((old) => {
      const next = old.includes(id) ? old.filter((x) => x !== id) : [...old, id];
      try {
        localStorage.setItem(key, JSON.stringify(next));
      } catch {}
      return next;
    });
  const folders = [
    ...new Set(
      assets.flatMap((a) => {
        const parts = a.path.split('/').slice(0, -1);
        return parts.map((_, i) => parts.slice(0, i + 1).join('/'));
      }),
    ),
  ].toSorted();
  const pendingSet = new Set(pending);
  const liveSet = new Set(live);
  /** Yellow pending count, green in-game count (both hidden at 0), then the grey total. */
  const counts = (ids: string[]) => {
    const p = ids.filter((id) => pendingSet.has(id)).length;
    const g = ids.filter((id) => liveSet.has(id)).length;
    return (
      <span
        className={layout.counts}
        title={p || g ? t('{0} 張待套用、{1} 張遊戲中', [p, g]) : undefined}
      >
        {p > 0 && <span className={layout.badge}>{p}</span>}
        {g > 0 && <span className={layout.badgeLive}>{g}</span>}
        <small>{ids.length}</small>
      </span>
    );
  };
  return (
    <>
      <button
        className={common.sectionToggle}
        aria-expanded={!closed.includes('originals')}
        onClick={() => toggle('originals')}
      >
        {arrow(!closed.includes('originals'))}
        {t('原始資料夾')}
      </button>
      {!closed.includes('originals') && (
        <>
          <button className={!folder && !group ? common.active : ''} onClick={() => choose('', '')}>
            <Icon name="folder" />
            {t('全部素材')}
            {counts(assets.map((a) => a.id))}
          </button>
          {folders
            .filter(
              (f) =>
                !folders.some((parent) => f.startsWith(`${parent}/`) && closed.includes(parent)),
            )
            .map((f) => {
              const children = folders.some((x) => x.startsWith(`${f}/`));
              return (
                <div
                  className={common.folderBranch}
                  key={f}
                  style={{ paddingLeft: Math.min(3, f.split('/').length - 1) * 10 }}
                >
                  {children ? (
                    <button
                      className={common.treeToggle}
                      aria-label={t('展開收合 {0}', [f])}
                      aria-expanded={!closed.includes(f)}
                      onClick={() => toggle(f)}
                    >
                      {arrow(!closed.includes(f))}
                    </button>
                  ) : (
                    <span className={common.treeSpacer} />
                  )}
                  <button
                    title={f}
                    className={folder === f ? common.active : ''}
                    onClick={() => choose(f, '')}
                  >
                    <Icon name="folder" />
                    <span className={common.folderName}>{f.split('/').pop()}</span>
                    {counts(assets.filter((a) => a.path.startsWith(`${f}/`)).map((a) => a.id))}
                  </button>
                </div>
              );
            })}
        </>
      )}
      <hr />
      <button
        className={common.sectionToggle}
        aria-expanded={!closed.includes('groups')}
        onClick={() => toggle('groups')}
      >
        {arrow(!closed.includes('groups'))}
        {t('自訂群組')}
      </button>
      {!closed.includes('groups') && (
        <>
          {groups.map((g) => (
            <button
              key={g.id}
              className={group === g.id ? common.active : ''}
              onClick={() => choose('', g.id)}
            >
              <Icon name="group" />
              <span className={common.folderName}>{g.name}</span>
              {counts(g.assetIds)}
            </button>
          ))}
          <button onClick={create}>
            <Icon name="plus" />
            {t('建立群組')}
          </button>
        </>
      )}
    </>
  );
}
