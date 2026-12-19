import { useState } from 'react'
import type { Asset, Group, VersionState } from '../../shared/contracts'

/** The folder an asset is directly in. */
export const dirOf = (path: string) => path.slice(0, path.lastIndexOf('/'))

/** The status tabs above the asset list. */
export type StatusFilter = 'all' | 'pending' | 'deployed' | 'warnings'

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
  const [search, setSearch] = useState('')
  const [folder, setFolder] = useState('')
  const [group, setGroup] = useState('')
  const [status, setStatus] = useState<StatusFilter>('all')
  const currentGroup = groups.find((g) => g.id === group)
  /** Selected version differs from what is in the game. */
  const pendingIds = assets
    .filter((a) => !a.error && states[a.id] && states[a.id].active !== states[a.id].deployed)
    .map((a) => a.id)
  /** The selected version is the one in the game. */
  const liveIds = assets
    .filter(
      (a) => !a.error && states[a.id]?.deployed && states[a.id].active === states[a.id].deployed,
    )
    .map((a) => a.id)
  const matching = assets.filter((a) => {
    const st = states[a.id]
    const active = st?.versions.find((v) => v.id === st.active)
    const warning = !!a.error || (!!active && active.differences !== '[]')
    return (
      (!folder || a.path.startsWith(`${folder}/`)) &&
      (!group || currentGroup?.assetIds.includes(a.id)) &&
      a.path.toLowerCase().includes(search.toLowerCase()) &&
      (status === 'all' ||
        (status === 'pending' && pendingIds.includes(a.id)) ||
        (status === 'warnings' && warning) ||
        (status === 'deployed' && !!st?.deployed))
    )
  })
  // Within a folder, its own images come first, then each subfolder in path order (the list shows
  // them in sections). The sort is stable, so each folder keeps its own order.
  const dirKey = (path: string) => {
    const dir = dirOf(path)
    return dir === folder ? '' : dir
  }
  const filtered = folder
    ? matching.toSorted((a, b) => {
        const x = dirKey(a.path)
        const y = dirKey(b.path)
        if (x === y) return 0
        return x < y ? -1 : 1
      })
    : matching
  /**
   * How many images in view sit directly in each folder, in list order, when the list shows a
   * section per folder: a folder is chosen and its images are not all directly in it. Else null.
   */
  const perFolder = new Map<string, number>()
  if (folder) {
    for (const a of filtered) perFolder.set(dirOf(a.path), (perFolder.get(dirOf(a.path)) ?? 0) + 1)
  }
  const sections = perFolder.size > 1 || (perFolder.size === 1 && !perFolder.has(folder))
  /** Folded sections. Not remembered: another folder or project starts with all of them open. */
  const [closed, setClosed] = useState<string[]>([])
  const visible = sections ? filtered.filter((a) => !closed.includes(dirOf(a.path))) : filtered
  const toggleSection = (dir: string) =>
    setClosed((old) => (old.includes(dir) ? old.filter((d) => d !== dir) : [...old, dir]))
  /** Fold every section, or open them all. */
  const foldAll = (fold: boolean) => setClosed(fold ? [...perFolder.keys()] : [])
  /** Sidebar choice: a folder, or a group (the other is empty). */
  const choose = (nextFolder: string, nextGroup: string) => {
    setFolder(nextFolder)
    setGroup(nextGroup)
    setClosed([])
  }
  /** Back to everything, as when a project opens. */
  const reset = () => {
    setFolder('')
    setGroup('')
    setSearch('')
    setStatus('all')
    setClosed([])
  }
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
    /** Everything the folder, group, search and tab let through (counts and export use it). */
    filtered,
    /** What the list shows: `filtered` without the folded sections. */
    visible,
    /** Images per folder section, in order, or null when the list has no sections. */
    sections: sections ? perFolder : null,
    closed,
    toggleSection,
    foldAll,
  }
}
