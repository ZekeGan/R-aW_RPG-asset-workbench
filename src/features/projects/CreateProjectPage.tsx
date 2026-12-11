import { t } from '../../i18n'
import { useEffect } from 'react'
import type { ProjectDraft, ScanProgress } from '../../shared/contracts'
import { Icon } from '../../shared/ui'
import { ScanMeter } from '../../shared/ScanMeter'
import common from '../../styles/common.module.css'
import layout from '../../styles/layout.module.css'
import styles from './CreateProjectPage.module.css'

/** The create page: name, game folder, then the first scan with its progress. */
export function CreateProjectPage({
  candidate,
  name,
  setName,
  busy,
  blocked,
  progress,
  message,
  chooseFolder,
  create,
  cancelScan,
  cancel,
}: {
  /** The detected game, or null before a folder is chosen. */
  candidate: ProjectDraft | null
  name: string
  setName: (name: string) => void
  busy: boolean
  /** Storage is locked: nothing that changes data may run. */
  blocked: boolean
  progress: ScanProgress | null
  /** The tray message, repeated under the form. */
  message: string
  chooseFolder: () => void
  create: () => void
  cancelScan: () => void
  /** Leave the page. */
  cancel: () => void
}) {
  // Escape is the same as "Cancel" (not while scanning or with a dialog open).
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (e.key !== 'Escape' || busy || document.querySelector('[role="dialog"]')) return
      cancel()
    }
    window.addEventListener('keydown', key)
    return () => window.removeEventListener('keydown', key)
  }, [busy, cancel])
  return (
    <main className={common.home}>
      <div className={styles.createPage}>
        <h1>{t('建立新遊戲專案')}</h1>
        <section className={styles.createCard}>
          <label>
            {t('專案名稱')}
            <input
              aria-label={t('專案名稱')}
              maxLength={100}
              disabled={busy}
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder={t('留空則使用遊戲名稱')}
            />
          </label>
          <label>{t('遊戲資料夾')}</label>
          <div className={styles.folderPicker}>
            <span className={common.path}>{candidate?.root || t('尚未選擇遊戲資料夾')}</span>
            <button disabled={busy || blocked} onClick={chooseFolder}>
              {t('選擇資料夾')}
            </button>
          </div>
          {candidate && (
            <div className={styles.detected}>
              <strong className={layout.withIcon}>
                <Icon name="check" />
                {t('已辨識 RPG Maker')} {candidate.engine}
              </strong>
              <p>
                {candidate.name} · {candidate.encrypted ? t('標準加密圖片') : t('未加密圖片')}
              </p>
            </div>
          )}
          {busy && progress?.running && <ScanMeter progress={progress} />}
          <div className={common.modalActions}>
            {busy && progress?.running ? (
              <button onClick={cancelScan}>{t('取消掃描')}</button>
            ) : (
              <button disabled={busy} onClick={cancel}>
                {t('取消')}
              </button>
            )}
            <button
              className={common.primary}
              disabled={busy || blocked || !candidate}
              onClick={create}
            >
              {busy && progress?.running ? t('掃描中…') : t('建立專案')}
            </button>
          </div>
          <p role="status">{message}</p>
        </section>
      </div>
    </main>
  )
}
