import { t, getLocale } from '../../i18n'
import { api } from '../../shared/tauri-bridge'
import { useEffect, useState } from 'react'
import type { Project, TrashedProject } from '../../shared/contracts'
import { Icon, value } from '../../shared/ui'
import common from '../../styles/common.module.css'
import styles from './ProjectList.module.css'

/** What each project status is called on its card. */
export const statusLabels: Record<string, string> = {
  deleting: t('清理未完成，請重試刪除'),
  ready: t('掃描完成'),
  warnings: t('有注意事項'),
  cancelled: t('掃描已取消'),
  interrupted: t('掃描曾中斷'),
  failed: t('掃描失敗'),
  scanning: t('掃描中'),
}

function fileSize(bytes: number) {
  const mb = bytes / 1024 / 1024
  if (mb < 1) return `${Math.max(1, Math.round(bytes / 1024))} KB`
  return mb < 1024 ? `${mb.toFixed(1)} MB` : `${(mb / 1024).toFixed(1)} GB`
}

function ProjectCover({ project }: { project: Project }) {
  const [src, setSrc] = useState('')
  useEffect(() => {
    let alive = true
    void (async () => {
      const preview = value(await api.manager.cover(project.id))
      if (alive) setSrc(preview?.dataUrl || '')
    })().catch(() => {})
    return () => {
      alive = false
    }
  }, [project])
  return (
    <div className={styles.cover}>
      {src ? <img src={src} alt={project.name + t(' 專案封面')} /> : <Icon name="image" />}
      <span>{project.engine}</span>
    </div>
  )
}

/** The home page: project cards, the empty drop hint and "Recently deleted". */
export function ProjectList({
  projects,
  trashed,
  now,
  busy,
  blocked,
  create,
  open,
  trash,
  remove,
  removeAll,
  restore,
}: {
  projects: Project[]
  trashed: TrashedProject[]
  /** When the lists were read: "days left" counts from here. */
  now: number
  busy: boolean
  /** Storage is locked: nothing that changes data may run. */
  blocked: boolean
  create: () => void
  open: (project: Project) => void
  /** Move to "Recently deleted". */
  trash: (project: Project) => void
  /** Ask before deleting for good (also retries a deletion that did not finish). */
  remove: (project: Pick<Project, 'id' | 'name' | 'root'>) => void
  /** Ask before deleting everything in "Recently deleted" for good. */
  removeAll: () => void
  restore: (id: string) => void
}) {
  return (
    <main className={common.home}>
      <div className={styles.pageHeading}>
        <h1>{t('遊戲專案')}</h1>
        <button className={common.primary} disabled={busy} onClick={create}>
          <Icon name="plus" />
          {t('建立專案')}
        </button>
      </div>
      <div className={styles.cards}>
        {projects.map((p) => (
          <section className={common.card} key={p.id}>
            <ProjectCover project={p} />
            <h2>{p.name}</h2>
            <p title={p.root}>
              <Icon name="folder" />
              {p.root}
            </p>
            <small>{statusLabels[p.status]}</small>
            <div className={common.cardActions}>
              <button
                className={common.primary}
                disabled={busy || p.status === 'deleting'}
                onClick={() => open(p)}
              >
                {t('開啟專案')}
                <Icon name="arrowRight" />
              </button>
              <button
                className={common.danger}
                disabled={busy || blocked}
                onClick={() => (p.status === 'deleting' ? remove(p) : trash(p))}
              >
                {p.status === 'deleting' ? t('重試刪除') : t('刪除專案')}
              </button>
            </div>
          </section>
        ))}
      </div>
      {!projects.length && (
        <div className={`${common.blank} ${styles.emptyDrop}`}>
          <strong>{t('尚無遊戲專案。')}</strong>
          <span>{t('把遊戲資料夾拖到這裡，或按「建立專案」')}</span>
        </div>
      )}
      {trashed.length > 0 && (
        <details className={styles.trash}>
          <summary>
            <Icon name="chevronRight" size={14} />
            {t('最近刪除（{0}）', [trashed.length])} ·{' '}
            {fileSize(trashed.reduce((sum, p) => sum + p.bytes, 0))}
          </summary>
          <div className={styles.trashHead}>
            <p className={styles.trashNote}>{t('保留 30 天，之後自動永久刪除。遊戲不受影響。')}</p>
            {trashed.length > 1 && (
              <button className={common.danger} disabled={busy || blocked} onClick={removeAll}>
                {t('全部永久刪除')}
              </button>
            )}
          </div>
          {trashed.map((p) => (
            <div className={styles.trashRow} key={p.id}>
              <div>
                <strong>{p.name}</strong>
                <small title={p.root}>
                  {t('{0} 刪除 · 剩 {1} 天 · {2}', [
                    new Date(p.deleted).toLocaleDateString(getLocale()),
                    Math.max(0, Math.ceil((Date.parse(p.purge) - now) / 86_400_000)),
                    fileSize(p.bytes),
                  ])}
                </small>
              </div>
              <button disabled={busy || blocked} onClick={() => restore(p.id)}>
                {t('還原')}
              </button>
              <button
                className={common.danger}
                disabled={busy || blocked}
                onClick={() => remove(p)}
              >
                {t('永久刪除')}
              </button>
            </div>
          ))}
        </details>
      )}{' '}
    </main>
  )
}
