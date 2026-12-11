import { t } from '../../i18n'
import { Icon, Menu } from '../../shared/ui'
import { useWindowWidth } from '../../shared/useWindowWidth'
import type { StatusFilter } from '../../features/browse/useAssetFilter'
import type { Workspace } from './useWorkspace'
import common from '../../styles/common.module.css'
import layout from '../../styles/layout.module.css'
import titleBar from '../TitleBar.module.css'
import styles from './WorkspaceToolbar.module.css'

const statusTabs: [StatusFilter, string][] = [
  ['all', t('全部')],
  ['pending', t('待套用')],
  ['deployed', t('遊戲中')],
  ['warnings', t('有注意事項')],
]

/**
 * The title bar's middle while a project is open: its name, search, status filter, batch import
 * and the "more" menu. Controls collapse as the window narrows, in the order DESIGN.md gives.
 */
export function WorkspaceToolbar({ workspace }: { workspace: Workspace }) {
  const { filter, locked } = workspace
  const width = useWindowWidth()
  const compact = {
    searchIcon: width < 1000,
    tabsSelect: width < 900,
    batchIcon: width < 820,
    batchInMenu: width < 700,
  }
  if (!workspace.project) return null
  return (
    <>
      <span className={titleBar.projectName} title={workspace.project.name} data-tauri-drag-region>
        {workspace.project.name}
      </span>
      {!workspace.batch && (
        <>
          {compact.searchIcon && !workspace.searchOpen && !filter.search ? (
            <button
              className={titleBar.barIcon}
              aria-label={t('搜尋檔名（Ctrl+F）')}
              title={t('搜尋檔名（Ctrl+F）')}
              onClick={() => workspace.setSearchOpen(true)}
            >
              <Icon name="search" />
            </button>
          ) : (
            <label className={styles.search}>
              <Icon name="search" size={16} />
              <input
                ref={workspace.searchBox}
                // oxlint-disable-next-line jsx-a11y/no-autofocus -- the box opens because the search icon was pressed
                autoFocus={compact.searchIcon}
                aria-label={t('搜尋檔名')}
                placeholder={t('搜尋檔名（Ctrl+F）')}
                value={filter.search}
                onChange={(e) => filter.setSearch(e.target.value)}
                onBlur={() => workspace.setSearchOpen(false)}
              />
            </label>
          )}
          {compact.tabsSelect ? (
            <select
              className={styles.statusSelect}
              aria-label={t('狀態篩選')}
              value={filter.status}
              onChange={(e) => filter.setStatus(e.target.value as StatusFilter)}
            >
              {statusTabs.map(([key, label]) => (
                <option key={key} value={key}>
                  {label}
                </option>
              ))}
            </select>
          ) : (
            <div className={layout.segmented} role="tablist" aria-label={t('狀態篩選')}>
              {statusTabs.map(([key, label]) => (
                <button
                  key={key}
                  role="tab"
                  aria-selected={filter.status === key}
                  className={filter.status === key ? common.active : ''}
                  onClick={() => filter.setStatus(key)}
                >
                  {label}
                </button>
              ))}
            </div>
          )}
          {!compact.batchInMenu && (
            <button
              className={compact.batchIcon ? titleBar.barIcon : titleBar.barButton}
              aria-label={t('批量匯入')}
              title={compact.batchIcon ? t('批量匯入') : undefined}
              disabled={locked}
              onClick={() => workspace.setBatch(true)}
            >
              <Icon name="upload" />
              {!compact.batchIcon && t('批量匯入')}
            </button>
          )}
          <Menu
            label={<Icon name="more" />}
            disabled={locked}
            items={[
              ...(compact.batchInMenu
                ? [{ label: t('批量匯入'), run: () => workspace.setBatch(true) }]
                : []),
              // An unfinished first scan is not resumed: the project is deleted and created again.
              ...(workspace.scanned
                ? [
                    {
                      label: t('重新掃描新增素材'),
                      run: () => void workspace.prepareScan(),
                      disabled: !workspace.availability.online,
                    },
                  ]
                : []),
              {
                label: t('匯出圖片…'),
                run: () =>
                  workspace.setExporting(workspace.selected.length ? 'selected' : 'current'),
              },
              {
                label: t('還原遊戲…'),
                run: () => workspace.setSheet({ kind: 'restore', ids: [] }),
                disabled: !workspace.availability.online,
              },
              { label: t('專案設定'), run: () => workspace.setSettings(true) },
            ]}
          />
        </>
      )}
      {workspace.busy && <small className={styles.busy}>{t('處理中…')}</small>}
    </>
  )
}
