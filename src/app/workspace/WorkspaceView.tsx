import { t } from '../../i18n'
import React from 'react'
import { Sidebar } from '../../features/browse/Sidebar'
import { AssetList } from '../../features/browse/AssetList'
import { Inspector } from '../../features/browse/Inspector'
import { BatchPanel } from '../../features/import/BatchPanel'
import type { Workspace } from './useWorkspace'
import layout from '../../styles/layout.module.css'
import sidebar from '../../features/browse/Sidebar.module.css'
import styles from './WorkspaceView.module.css'

/** Drag to resize: calls `resize` with how far the pointer moved since it went down. */
function dragResize(e: React.PointerEvent, resize: (dx: number) => void) {
  const startX = e.clientX
  const move = (m: PointerEvent) => resize(m.clientX - startX)
  const up = () => {
    window.removeEventListener('pointermove', move)
    window.removeEventListener('pointerup', up)
  }
  window.addEventListener('pointermove', move)
  window.addEventListener('pointerup', up)
}

/**
 * The open project: folder sidebar, the asset list (or batch import in its place) and the
 * inspector for the current asset. Both side columns can be resized.
 */
export function WorkspaceView({ workspace }: { workspace: Workspace }) {
  const { project, filter, focused, locked } = workspace
  if (!project) return null
  const inspectorOpen = workspace.panel && !!focused && !workspace.batch
  return (
    <div
      className={layout.workspace}
      data-panel={inspectorOpen ? 'open' : 'closed'}
      style={
        {
          '--panel-width': `${workspace.panelWidth}px`,
          '--side-width': `${workspace.sideWidth}px`,
        } as React.CSSProperties
      }
    >
      {/* oxlint-disable-next-line jsx-a11y/interactive-supports-focus, jsx-a11y/no-noninteractive-element-interactions -- pointer-only splitter (drag, double-click to reset); a Tab stop would change keyboard order */}
      <div
        className={styles.sideResizer}
        role="separator"
        aria-orientation="vertical"
        aria-label={t('調整資料夾欄寬度')}
        title={t('拖動調整寬度，雙擊恢復預設')}
        onDoubleClick={() => workspace.setSideWidth(220)}
        onPointerDown={(e) => {
          const start = workspace.sideWidth
          dragResize(e, (dx) => workspace.setSideWidth(Math.min(400, Math.max(160, start + dx))))
        }}
      />
      <aside className={sidebar.sidebar}>
        <Sidebar
          key={project.id}
          projectId={project.id}
          assets={workspace.assets}
          groups={workspace.groups}
          pending={filter.pendingIds}
          live={filter.liveIds}
          folder={filter.folder}
          group={filter.group}
          choose={filter.choose}
          create={() => workspace.openGroupDialog('create')}
        />
      </aside>
      {workspace.batch ? (
        <BatchPanel
          projectId={project.id}
          assets={workspace.assets}
          initialFiles={workspace.batchFiles}
          onBusy={workspace.setBatchBusy}
          close={workspace.closeBatch}
          done={workspace.batchDone}
        />
      ) : (
        <AssetList
          assets={filter.filtered}
          visible={filter.visible}
          sections={filter.sections}
          closed={filter.closed}
          toggleSection={filter.toggleSection}
          foldAll={filter.foldAll}
          limit={workspace.limit}
          showMore={workspace.showMore}
          states={workspace.states}
          current={workspace.current}
          select={workspace.select}
          selected={workspace.selected}
          setSelected={workspace.setSelected}
          folder={filter.folder}
          group={filter.group}
          choose={filter.choose}
          currentGroup={filter.currentGroup}
          hasGroups={workspace.groups.length > 0}
          locked={locked}
          addToGroup={() => workspace.openGroupDialog('add')}
          removeFromGroup={() => void workspace.removeFromGroup()}
          exportSelected={() => workspace.setExporting('selected')}
          addAssets={() => workspace.setAddingAssets(true)}
          renameGroup={() => workspace.openGroupDialog('rename')}
          deleteGroup={() => workspace.openGroupDialog('delete')}
          showPanel={focused && !workspace.panel ? () => workspace.setPanel(true) : undefined}
          listRef={workspace.listRef}
          background={workspace.background}
          color={workspace.color}
          openImage={(a, v) => void workspace.openImage(a, v)}
          dropReplacement={workspace.dropReplacement}
        />
      )}
      {inspectorOpen && focused && (
        <>
          <div
            className={layout.resizer}
            role="separator"
            aria-orientation="vertical"
            aria-label={t('調整檢視面板寬度')}
            onPointerDown={(e) => {
              const start = workspace.panelWidth
              dragResize(e, (dx) =>
                workspace.setPanelWidth(Math.min(720, Math.max(300, start - dx))),
              )
            }}
          />
          <Inspector
            key={focused.id}
            asset={focused}
            state={workspace.states[focused.id]}
            online={workspace.availability.online}
            locked={locked}
            background={workspace.background}
            color={workspace.color}
            setBackground={workspace.setBackground}
            setColor={workspace.setColor}
            refresh={() => workspace.refreshData()}
            notify={workspace.notify}
            onBusy={workspace.setChildBusy}
            openLarge={(a, v) => void workspace.openImage(a, v)}
            restore={(id) => workspace.setSheet({ kind: 'restore', ids: [id] })}
            close={() => workspace.setPanel(false)}
          />
        </>
      )}
    </div>
  )
}
