import { t } from '../../i18n'
import React, { useEffect, useRef } from 'react'
import type { Asset, Group, VersionState } from '../../shared/contracts'
import { Icon } from '../../shared/ui'
import { Thumbnail } from './Thumbnail'
import { dirOf } from './useAssetFilter'
import type { Background } from './Inspector'
import common from '../../styles/common.module.css'
import layout from '../../styles/layout.module.css'
import styles from './AssetList.module.css'

const fileName = (path: string) => path.slice(path.lastIndexOf('/') + 1)
const folderOf = (path: string) => path.slice(path.indexOf('/') + 1, path.lastIndexOf('/'))

/** One asset: checkbox, original, name, replacement slot and status chip. */
function AssetRow({
  asset: a,
  state: st,
  current,
  selected,
  showFolder,
  select,
  setChecked,
  openImage,
  dropReplacement,
}: {
  asset: Asset
  state: VersionState | undefined
  current: boolean
  selected: boolean
  /** Another asset in view has the same file name. */
  showFolder: boolean
  select: () => void
  setChecked: (checked: boolean) => void
  openImage: (version: string | null) => void
  dropReplacement: (e: React.DragEvent) => void
}) {
  const active = st?.versions.find((v) => v.id === st.active)
  const pending = !!st && st.active !== st.deployed
  const deployed = st?.versions.find((v) => v.id === st.deployed)
  // The replacement slot shows the selected version, else the original when a version is in the
  // game, else a drop hint.
  let slot = <span className={styles.dropHint}>{t('拖入替換圖')}</span>
  if (active) {
    slot = (
      <Thumbnail
        asset={a}
        version={active.id}
        className={styles.thumb}
        onOpen={() => openImage(active.id)}
      />
    )
  } else if (st?.deployed) {
    slot = <Thumbnail asset={a} className={styles.thumb} onOpen={() => openImage(null)} />
  }
  let chipClass = ''
  let chipText = t('原圖')
  if (a.error) {
    chipClass = styles.chipError
    chipText = t('無法讀取')
  } else if (pending) {
    chipClass = styles.chipPending
    chipText = t('{0} 待套用', [active ? `V${active.number}` : t('原圖')])
  } else if (deployed) {
    chipClass = styles.chipGame
    chipText = t('遊戲中 {0}', [`V${deployed.number}`])
  }
  return (
    // oxlint-disable-next-line jsx-a11y/click-events-have-key-events, jsx-a11y/no-noninteractive-element-interactions -- ↑↓ move the current row from the keyboard (useWorkspace)
    <article
      data-row={a.id}
      className={`${styles.row} ${current ? styles.current : ''}`}
      onClick={(e) => {
        if ((e.target as HTMLElement).closest('input')) return
        select()
      }}
    >
      <input
        type="checkbox"
        aria-label={t('選取 ') + a.path}
        disabled={!!a.error}
        checked={selected}
        onChange={(e) => setChecked(e.target.checked)}
      />
      <Thumbnail asset={a} className={styles.thumb} onOpen={() => openImage(null)} />
      <div className={styles.rowName} title={a.path}>
        <strong>
          {fileName(a.path)}
          {showFolder && <small className={styles.rowFolder}>{folderOf(a.path)}</small>}
        </strong>
        <small>
          {a.error ? (
            <span className={common.warning}>{t(a.error)}</span>
          ) : (
            `${a.width} × ${a.height}`
          )}
          {active && active.differences !== '[]' && (
            <span className={`${common.warning} ${layout.withIcon}`}>
              {' · '}
              <Icon name="alert" size={14} />
              {t('規格不同')}
            </span>
          )}
        </small>
      </div>
      <div
        className={styles.drop}
        data-drop-asset={a.id}
        title={t('把圖片拖到這裡替換')}
        onDragOver={(e) => e.preventDefault()}
        onDrop={dropReplacement}
      >
        {slot}
      </div>
      <span className={`${styles.chip} ${chipClass}`}>{chipText}</span>
    </article>
  )
}

/**
 * The asset list in the middle of the workbench: a heading with the selection or group actions,
 * then one row per asset. Rows render a page at a time; more appear as the end scrolls into view.
 */
export function AssetList({
  assets: filtered,
  visible,
  sections,
  closed,
  toggleSection,
  foldAll,
  limit,
  showMore,
  states,
  current,
  select,
  selected,
  setSelected,
  folder,
  group,
  choose,
  currentGroup,
  hasGroups,
  locked,
  addToGroup,
  removeFromGroup,
  exportSelected,
  addAssets,
  renameGroup,
  deleteGroup,
  showPanel,
  listRef,
  background,
  color,
  openImage,
  dropReplacement,
}: {
  /** The assets in view (after the sidebar, search and status filters). */
  assets: Asset[]
  /** The same without the folded sections: what the rows show. */
  visible: Asset[]
  /** Images per folder section, in list order, or null when the list has no sections. */
  sections: Map<string, number> | null
  /** Folded sections. */
  closed: string[]
  toggleSection: (dir: string) => void
  foldAll: (fold: boolean) => void
  /** How many rows render now. */
  limit: number
  showMore: () => void
  states: Record<string, VersionState>
  current: string | null
  /** Make an asset current and open the inspector. */
  select: (id: string) => void
  selected: string[]
  setSelected: React.Dispatch<React.SetStateAction<string[]>>
  folder: string
  group: string
  /** Choose a folder in the sidebar, as a section's arrow button does. */
  choose: (folder: string, group: string) => void
  currentGroup: Group | undefined
  hasGroups: boolean
  locked: boolean
  addToGroup: () => void
  removeFromGroup: () => void
  exportSelected: () => void
  addAssets: () => void
  renameGroup: () => void
  deleteGroup: () => void
  /** Reopen the folded inspector; omitted while it is open or nothing is current. */
  showPanel?: () => void
  listRef: React.RefObject<HTMLDivElement | null>
  background: Background
  color: string
  openImage: (asset: Asset, version: string | null) => void
  dropReplacement: (e: React.DragEvent, asset: Asset) => void
}) {
  // Select all takes only what is visible: a folded section is one the user is not looking at.
  const eligible = visible.filter((a) => !a.error)
  const allSelected = eligible.length > 0 && eligible.every((a) => selected.includes(a.id))
  // File names shared by more than one asset in view get their folder shown.
  const sameName = (() => {
    const seen = new Set<string>()
    const twice = new Set<string>()
    for (const a of filtered) {
      const name = fileName(a.path)
      ;(seen.has(name) ? twice : seen).add(name)
    }
    return twice
  })()
  const row = (a: Asset) => (
    <AssetRow
      key={a.id}
      asset={a}
      state={states[a.id]}
      current={a.id === current}
      selected={selected.includes(a.id)}
      showFolder={sameName.has(fileName(a.path))}
      select={() => select(a.id)}
      setChecked={(checked) =>
        setSelected((ids) => (checked ? [...ids, a.id] : ids.filter((id) => id !== a.id)))
      }
      openImage={(version) => openImage(a, version)}
      dropReplacement={(e) => dropReplacement(e, a)}
    />
  )
  // Rows render up to `limit`; a section heading shows once the rows before it have rendered.
  const body: React.ReactNode[] = []
  let rendered = 0
  if (sections) {
    const byDir = new Map<string, Asset[]>()
    for (const a of visible) byDir.set(dirOf(a.path), [...(byDir.get(dirOf(a.path)) ?? []), a])
    for (const [dir, count] of sections) {
      if (rendered >= limit) break
      const open = !closed.includes(dir)
      body.push(
        <div key={`section:${dir}`} className={styles.section}>
          <button
            className={styles.sectionToggle}
            aria-expanded={open}
            onClick={() => toggleSection(dir)}
          >
            <Icon name={open ? 'chevronDown' : 'chevronRight'} size={14} />
            <Icon name="folder" size={14} />
            <span>{dir === folder ? t('本資料夾') : dir.slice(folder.length + 1)}</span>
            <small>{t('{0} 張', [count])}</small>
          </button>
          {dir !== folder && (
            <button
              className={layout.iconButton}
              title={t('只看這個資料夾')}
              aria-label={t('只看這個資料夾')}
              onClick={() => choose(dir, '')}
            >
              <Icon name="arrowRight" size={14} />
            </button>
          )}
        </div>,
      )
      if (!open) continue
      const rows = (byDir.get(dir) ?? []).slice(0, limit - rendered)
      rendered += rows.length
      body.push(...rows.map(row))
    }
  } else {
    const rows = visible.slice(0, limit)
    rendered = rows.length
    body.push(...rows.map(row))
  }
  const allFolded = !!sections && [...sections.keys()].every((dir) => closed.includes(dir))
  const more = useRef<HTMLDivElement>(null)
  // Continuous scrolling: more rows render as the end of the list comes into view.
  useEffect(() => {
    const end = more.current
    if (!end) return
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) showMore()
      },
      { root: listRef.current, rootMargin: '400px' },
    )
    observer.observe(end)
    return () => observer.disconnect()
  }, [rendered, visible.length, showMore, listRef])
  return (
    <main className={styles.work}>
      <div className={styles.listHead}>
        <label className={styles.selectAll}>
          <input
            type="checkbox"
            aria-label={t('全選目前篩選結果')}
            checked={allSelected}
            onChange={(e) => setSelected(e.target.checked ? eligible.map((a) => a.id) : [])}
          />
        </label>
        <h1>
          {currentGroup?.name || folder.replace(/^img\//, '') || t('全部素材')}
          <span>{t('{0} 張', [filtered.length])}</span>
        </h1>
        {sections && selected.length === 0 && (
          <div className={styles.selectionActions}>
            <button onClick={() => foldAll(!allFolded)}>
              {allFolded ? t('全部展開') : t('全部收合')}
            </button>
          </div>
        )}
        {selected.length > 0 ? (
          <div className={styles.selectionActions}>
            <span>{t('已選 {0} 張', [selected.length])}</span>
            <button disabled={!hasGroups || locked} onClick={addToGroup}>
              {t('加入群組')}
            </button>
            {group && (
              <button disabled={locked} onClick={removeFromGroup}>
                {t('從目前群組移除')}
              </button>
            )}
            <button disabled={locked} onClick={exportSelected}>
              {t('匯出')}
            </button>
            <button onClick={() => setSelected([])}>{t('取消選取')}</button>
          </div>
        ) : (
          group && (
            <div className={styles.selectionActions}>
              <button disabled={locked} onClick={addAssets}>
                <Icon name="plus" />
                {t('新增素材')}
              </button>
              <button disabled={locked} onClick={renameGroup}>
                {t('重新命名群組')}
              </button>
              <button className={common.danger} disabled={locked} onClick={deleteGroup}>
                {t('刪除群組')}
              </button>
            </div>
          )
        )}
        {showPanel && (
          <button className={layout.iconButton} onClick={showPanel}>
            <Icon name="chevronLeft" size={16} />
            {t('檢視面板')}
          </button>
        )}
      </div>
      <div
        ref={listRef}
        className={styles.list}
        data-testid="asset-list"
        data-bg={background}
        style={{ '--preview-color': color } as React.CSSProperties}
      >
        {body}
        {!filtered.length && <div className={common.blank}>{t('目前範圍沒有素材')}</div>}
        {rendered < visible.length && <div ref={more} className={styles.more} />}
      </div>
    </main>
  )
}
