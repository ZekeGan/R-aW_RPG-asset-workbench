import { useState } from 'react';
import type { Asset, Group, VersionState } from '../../shared/contracts';

/** The status tabs above the asset list. */
export type StatusFilter = 'all' | 'pending' | 'deployed' | 'warnings';

/**
 * Which assets the list shows: a folder or a custom group (from the sidebar), the filename search
 * and the status tab. Also counts what is pending and what is in the game, for the sidebar and
 * the tray.
 */
export function useAssetFilter(
  assets: Asset[],
  states: Record<string, VersionState>,
  groups: Group[],
) {
  const [search, setSearch] = useState('');
  const [folder, setFolder] = useState('');
  const [group, setGroup] = useState('');
  const [status, setStatus] = useState<StatusFilter>('all');
  const currentGroup = groups.find((g) => g.id === group);
  /** Selected version differs from what is in the game. */
  const pendingIds = assets
    .filter((a) => !a.error && states[a.id] && states[a.id].active !== states[a.id].deployed)
    .map((a) => a.id);
  /** The selected version is the one in the game. */
  const liveIds = assets
    .filter(
      (a) => !a.error && states[a.id]?.deployed && states[a.id].active === states[a.id].deployed,
    )
    .map((a) => a.id);
  const filtered = assets.filter((a) => {
    const st = states[a.id];
    const active = st?.versions.find((v) => v.id === st.active);
    const warning = !!a.error || (!!active && active.differences !== '[]');
    return (
      (!folder || a.path.startsWith(`${folder}/`)) &&
      (!group || currentGroup?.assetIds.includes(a.id)) &&
      a.path.toLowerCase().includes(search.toLowerCase()) &&
      (status === 'all' ||
        (status === 'pending' && pendingIds.includes(a.id)) ||
        (status === 'warnings' && warning) ||
        (status === 'deployed' && !!st?.deployed))
    );
  });
  /** Sidebar choice: a folder, or a group (the other is empty). */
  const choose = (nextFolder: string, nextGroup: string) => {
    setFolder(nextFolder);
    setGroup(nextGroup);
  };
  /** Back to everything, as when a project opens. */
  const reset = () => {
    setFolder('');
    setGroup('');
    setSearch('');
    setStatus('all');
  };
  return {
    search,
    setSearch,
    folder,
    group,
    setGroup,
    status,
    setStatus,
    choose,
    reset,
    currentGroup,
    pendingIds,
    liveIds,
    filtered,
  };
}
