import { t } from '../i18n'
import { api } from '../shared/tauri-bridge'
import React, { useEffect, useEffectEvent, useState } from 'react'
import type { Project, ProjectDraft, TrashedProject } from '../shared/contracts'
import { Toast, value, type ToastState } from '../shared/ui'
import { LocaleSelect } from '../shared/LocaleSelect'
import { useScanProgress } from '../shared/ScanMeter'
import { ProjectDrop } from '../features/projects/ProjectDrop'
import { ProjectList, statusLabels } from '../features/projects/ProjectList'
import { CreateProjectPage } from '../features/projects/CreateProjectPage'
import { DeleteAllTrashed, DeleteProject } from '../features/projects/ProjectDialogs'
import { useProjects } from '../features/projects/useProjects'
import { TitleBar } from './TitleBar'
import { useStorageHealth } from './useStorageHealth'
import { useTrayMessage } from './useTrayMessage'
import { useWorkspace } from './workspace/useWorkspace'
import { WorkspaceToolbar } from './workspace/WorkspaceToolbar'
import { WorkspaceView } from './workspace/WorkspaceView'
import { WorkspaceTray } from './workspace/WorkspaceTray'
import { WorkspaceDialogs } from './workspace/WorkspaceDialogs'
import common from '../styles/common.module.css'
import styles from './Workbench.module.css'

/**
 * The whole window: the title bar, then one of three pages (project list, create page, open
 * project), then the bottom tray. State the pages share lives here; the open project's own state
 * lives in useWorkspace.
 */
export default function Workbench() {
  const { message, setMessage, showError } = useTrayMessage()
  const [storage, setStorage] = useStorageHealth()
  const [toast, setToast] = useState<ToastState | null>(null)
  /** A long action is running; most buttons wait for it. */
  const [busy, setBusy] = useState(false)
  const scan = useScanProgress(busy)
  const projectList = useProjects({ showError, notify: setToast })
  const [project, setProject] = useState<Project | null>(null)
  const [deleting, setDeleting] = useState<Pick<Project, 'id' | 'name' | 'root'> | null>(null)
  /** What "delete all" in Recently deleted asks about. */
  const [deletingAll, setDeletingAll] = useState<TrashedProject[] | null>(null)

  // The create page: the detected game and the name typed for it.
  const [creating, setCreating] = useState(false)
  const [candidate, setCandidate] = useState<ProjectDraft | null>(null)
  const [name, setName] = useState('')

  const workspace = useWorkspace({
    project,
    setProject,
    busy,
    setBusy,
    storageBlocked: storage.blocked,
    deleteOpen: !!deleting,
    askDelete: setDeleting,
    setMessage,
    showError,
    toast,
    setToast,
    refreshProjects: projectList.refresh,
    progress: scan.progress,
    clearProgress: scan.clear,
  })

  const loadProjects = useEffectEvent(() => {
    void projectList
      .refresh()
      .then(() => setMessage(''))
      .catch((e) => showError(e))
  })
  useEffect(() => {
    loadProjects()
  }, [])

  async function chooseFolder() {
    setBusy(true)
    setCandidate(null)
    try {
      const result = value(await api.catalog.choose())
      setCandidate(result)
      setMessage(result ? t('遊戲辨識完成') : t('已取消選擇資料夾'))
    } catch (e) {
      showError(e)
    } finally {
      setBusy(false)
    }
  }
  async function create() {
    if (!candidate) return
    setBusy(true)
    setMessage('')
    try {
      const p = value(await api.catalog.create(candidate.token, name, true))
      await projectList.refresh()
      if (p) {
        setCreating(false)
        await workspace.open(p)
        setMessage(statusLabels[p.status] + t(' · 原始基準已保存'))
      } else setMessage(t('已取消選擇資料夾'))
    } catch (e) {
      setCandidate(null)
      showError(e)
      await projectList.refresh()
    } finally {
      setBusy(false)
      scan.clear()
    }
  }
  async function retryStorage() {
    setBusy(true)
    try {
      setStorage(value(await api.manager.retryStorage()))
      setMessage(t('儲存檢查已通過'))
    } catch (e) {
      showError(e)
    } finally {
      setBusy(false)
    }
  }

  /** The logo leaves the open project or the create page; on the project list it does nothing. */
  function goHome() {
    if (project) workspace.leave()
    else setCreating(false)
  }

  let page: React.ReactNode
  if (creating) {
    page = (
      <CreateProjectPage
        candidate={candidate}
        name={name}
        setName={setName}
        busy={busy}
        blocked={storage.blocked}
        progress={scan.progress}
        message={message}
        chooseFolder={() => void chooseFolder()}
        create={() => void create()}
        cancelScan={() => void api.catalog.cancel()}
        cancel={() => setCreating(false)}
      />
    )
  } else if (!project) {
    page = (
      <ProjectList
        projects={projectList.projects}
        trashed={projectList.trashed}
        now={projectList.checkedAt}
        busy={busy}
        blocked={storage.blocked}
        create={() => {
          setName('')
          setCandidate(null)
          setMessage('')
          setCreating(true)
        }}
        open={(p) => void workspace.open(p)}
        trash={(p) => void projectList.trash(p)}
        remove={setDeleting}
        removeAll={() => setDeletingAll(projectList.trashed)}
        restore={(id) => void projectList.restore(id)}
      />
    )
  } else {
    page = <WorkspaceView workspace={workspace} />
  }

  return (
    <div className={common.app} onDragOver={(e) => e.preventDefault()} onDrop={workspace.dropFiles}>
      <TitleBar
        home={project || creating ? goHome : undefined}
        homeDisabled={
          busy || workspace.childBusy || workspace.batch || workspace.batchBusy || storage.blocked
        }
      >
        {project ? <WorkspaceToolbar workspace={workspace} /> : !creating && <LocaleSelect />}
      </TitleBar>
      {storage.blocked && (
        <div className={styles.storageError} role="alert">
          <strong>{t('儲存失敗，修改已鎖定')}</strong>
          <span>{storage.error && t(storage.error)}</span>
          <button disabled={busy} onClick={() => void retryStorage()}>
            {t('重試儲存檢查')}
          </button>
        </div>
      )}
      <ProjectDrop
        enabled={!project}
        blocked={busy || storage.blocked}
        chosen={(draft) => {
          setName('')
          setCandidate(draft)
          setCreating(true)
          setMessage(t('遊戲辨識完成'))
        }}
        open={(id) => {
          const p = projectList.projects.find((x) => x.id === id)
          if (p) void workspace.open(p)
        }}
        failed={showError}
      />{' '}
      {page}
      <footer className={styles.tray}>
        <span className={styles.trayMessage} role="status">
          {message}
        </span>
        {project && !creating && <WorkspaceTray workspace={workspace} />}
      </footer>
      {toast && <Toast toast={toast} close={() => setToast(null)} />}
      <WorkspaceDialogs workspace={workspace} />
      {deleting && (
        <DeleteProject
          project={deleting}
          close={() => {
            setDeleting(null)
            void projectList.refresh()
          }}
          deleted={() => {
            setDeleting(null)
            void projectList.refresh()
            setMessage(t('專案及工具保存的相關資料已刪除；遊戲維持現狀'))
          }}
        />
      )}
      {deletingAll && (
        <DeleteAllTrashed
          projects={deletingAll}
          close={() => {
            setDeletingAll(null)
            void projectList.refresh()
          }}
          deleted={() => {
            setDeletingAll(null)
            void projectList.refresh()
            setMessage(t('專案及工具保存的相關資料已刪除；遊戲維持現狀'))
          }}
        />
      )}
    </div>
  )
}
