import { t } from '../../i18n'
import { api } from '../../shared/tauri-bridge'
import React, { useEffect, useState } from 'react'
import type { Asset, CoverChoice, Preview, Project, TrashedProject } from '../../shared/contracts'
import { Modal, value } from '../../shared/ui'
import { Thumbnail } from '../browse/Thumbnail'
import common from '../../styles/common.module.css'
import styles from './ProjectDialogs.module.css'

const noAssets: string[] = []

/** The line under an asset in the picker: already in the group, unreadable, or its size. */
function pickerNote(a: Asset, excluded: string[]) {
  if (excluded.includes(a.id)) return t('已加入群組')
  if (a.error) return t(a.error)
  return `${a.width} × ${a.height} · PNG`
}

export function AssetPicker({
  assets,
  excluded = noAssets,
  multiple = true,
  title,
  close,
  submit,
}: {
  assets: Asset[]
  excluded?: string[]
  multiple?: boolean
  title: string
  close: () => void
  submit: (ids: string[]) => Promise<void>
}) {
  const [search, setSearch] = useState('')
  const [folder, setFolder] = useState('')
  const [selected, setSelected] = useState<string[]>([])
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const folders = [...new Set(assets.map((a) => a.path.split('/').slice(0, -1).join('/')))]
  const shown = assets.filter(
    (a) =>
      (!folder || a.path.startsWith(`${folder}/`)) &&
      a.path.toLowerCase().includes(search.toLowerCase()),
  )
  return (
    <Modal title={title} close={close} busy={busy}>
      <div className={common.pickerFilters}>
        <input
          aria-label={t('搜尋素材')}
          placeholder={t('搜尋檔名或路徑')}
          value={search}
          onChange={(e) => setSearch(e.target.value)}
        />
        <select
          aria-label={t('原始資料夾')}
          value={folder}
          onChange={(e) => setFolder(e.target.value)}
        >
          <option value="">{t('全部原始資料夾')}</option>
          {folders.map((f) => (
            <option key={f}>{f}</option>
          ))}
        </select>
      </div>
      <div className={styles.pickerList}>
        {shown.map((a) => (
          <label className={common.pickerRow} key={a.id}>
            <div style={{ display: 'flex', gap: 10 }}>
              <input
                type={multiple ? 'checkbox' : 'radio'}
                name="asset-picker"
                disabled={busy || !!a.error || excluded.includes(a.id)}
                checked={selected.includes(a.id)}
                onChange={(e) =>
                  setSelected((ids) => {
                    if (!multiple) return [a.id]
                    return e.target.checked ? [...ids, a.id] : ids.filter((id) => id !== a.id)
                  })
                }
              />
              <Thumbnail asset={a} />
              <span>
                {a.path}
                <small>{pickerNote(a, excluded)}</small>
              </span>
            </div>
          </label>
        ))}
      </div>
      {!shown.length && <p>{t('沒有符合條件的素材')}</p>}
      <p role="alert">{error}</p>
      <div className={common.modalActions}>
        <span>{t('已選 {0} 張', [selected.length])}</span>
        <button disabled={busy} onClick={close}>
          {t('取消')}
        </button>
        <button
          className={common.primary}
          disabled={busy || !selected.length}
          onClick={() => {
            setBusy(true)
            void submit(selected)
              .catch((e) => setError(t(String(e))))
              .finally(() => setBusy(false))
          }}
        >
          {multiple ? t('加入素材') : t('選擇封面')}
        </button>
      </div>
    </Modal>
  )
}

export function ProjectSettings({
  project,
  assets,
  close,
  saved,
}: {
  project: Project
  assets: Asset[]
  close: () => void
  saved: (p: Project) => void
}) {
  const [name, setName] = useState(project.name)
  const [cover, setCover] = useState<CoverChoice>({ kind: 'keep' })
  const [preview, setPreview] = useState<Preview | null>(null)
  const [picker, setPicker] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  useEffect(() => {
    let alive = true
    void api.manager
      .cover(project.id)
      .then((r) => {
        if (alive) setPreview(value(r))
      })
      .catch((e) => {
        if (alive) setError(t(String(e)))
      })
    return () => {
      alive = false
      void api.manager.discardCover()
    }
  }, [project.id])
  async function run(fn: () => Promise<void>) {
    setBusy(true)
    setError('')
    try {
      await fn()
    } catch (e) {
      setError(t(String(e)))
    } finally {
      setBusy(false)
    }
  }
  return (
    <>
      <Modal title={t('專案設定')} busy={busy || picker} close={close}>
        <label>
          {t('專案名稱')}
          <input
            aria-label={t('專案名稱')}
            maxLength={80}
            value={name}
            disabled={busy}
            onChange={(e) => setName(e.target.value)}
          />
        </label>
        <h3>{t('專案封面')}</h3>
        <div className={styles.coverPreview}>
          {preview ? (
            <img src={preview.dataUrl} alt={t('專案封面預覽')} />
          ) : (
            <span>{cover.kind === 'reset' ? t('儲存後使用預設素材封面') : t('尚無封面')}</span>
          )}
        </div>
        <div className={common.pickerFilters}>
          <button disabled={busy} onClick={() => setPicker(true)}>
            {t('從專案素材選擇')}
          </button>
          <button
            disabled={busy}
            onClick={() =>
              void run(async () => {
                const d = value(await api.manager.chooseCover(project.id))
                if (d) {
                  setCover({ kind: 'import', token: d.token })
                  setPreview(d.preview)
                }
              })
            }
          >
            {t('匯入封面圖片')}
          </button>
          <button
            disabled={busy}
            onClick={() => {
              setCover({ kind: 'reset' })
              setPreview(null)
            }}
          >
            {t('恢復預設封面')}
          </button>
        </div>
        <h3>{t('遊戲位置')}</h3>
        <p className={common.path}>{project.root}</p>
        <button
          disabled={busy}
          onClick={() =>
            void run(async () => {
              const p = value(await api.manager.relink(project.id))
              if (p) {
                saved(p)
                setError(t('遊戲位置已重新連結並保存'))
              }
            })
          }
        >
          {t('重新連結遊戲位置')}
        </button>
        <p role="status">{error}</p>
        <div className={common.modalActions}>
          <button disabled={busy} onClick={close}>
            {t('取消')}
          </button>
          <button
            className={common.primary}
            disabled={busy || !name.trim()}
            onClick={() =>
              void run(async () => {
                saved(value(await api.manager.saveProject(project.id, name, cover)))
                close()
              })
            }
          >
            {t('儲存變更')}
          </button>
        </div>
      </Modal>
      {picker && (
        <AssetPicker
          title={t('選擇專案封面')}
          assets={assets}
          multiple={false}
          close={() => setPicker(false)}
          submit={async (ids) => {
            setPreview(value(await api.versions.preview(ids[0], null)))
            setCover({ kind: 'asset', id: ids[0] })
            setPicker(false)
          }}
        />
      )}
    </>
  )
}

/** Whether a project has an operation that was cut off and still needs recovery. */
async function needsRecovery(id: string) {
  return value(await api.operations.list(id)).some(
    (o) => !['committed', 'recovered', 'cancelled'].includes(o.status),
  )
}

async function deleteForGood(id: string, confirmed: boolean, abandon: boolean) {
  value(await api.manager.deleteProject(id, confirmed, abandon))
  try {
    localStorage.removeItem(`sidebar:${id}`)
  } catch {}
}

export function DeleteProject({
  project,
  close,
  deleted,
}: {
  /** A listed project being retried, or one in "Recently deleted". */
  project: Pick<Project, 'id' | 'name' | 'root'>
  close: () => void
  deleted: () => void
}) {
  const [confirmed, setConfirmed] = useState(false)
  const [abandon, setAbandon] = useState(false)
  const [pending, setPending] = useState<boolean | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  useEffect(() => {
    void needsRecovery(project.id)
      .then(setPending)
      .catch((e) => setError(t(String(e))))
  }, [project.id])
  return (
    <Modal title={t('永久刪除專案「{0}」？', [project.name])} close={close} busy={busy}>
      <p className={common.path}>
        {t('遊戲位置：')}
        {project.root}
      </p>
      <p>{t('將刪除此工具保存的原圖備份、替換版本、封面、群組與操作歷史，且無法復原。')}</p>
      <p>
        {t(
          '遊戲資料夾不會被刪除，已套用的圖片將維持現狀。刪除後，無法再透過本專案還原原圖。尚未套用的變更將一併刪除。',
        )}
      </p>
      <label className={common.checkLabel}>
        <input
          type="checkbox"
          checked={confirmed}
          disabled={busy}
          onChange={(e) => setConfirmed(e.target.checked)}
        />
        {t('我了解將失去原圖備份與還原能力')}
      </label>
      {pending && (
        <label className={`${common.checkLabel} ${common.warning}`}>
          <input
            type="checkbox"
            disabled={busy}
            checked={abandon}
            onChange={(e) => setAbandon(e.target.checked)}
          />
          {t('此專案有未完成恢復；我確認放棄恢復，遊戲可能處於部分套用狀態')}
        </label>
      )}
      <p role="alert">{error}</p>
      <div className={common.modalActions}>
        <button disabled={busy} onClick={close}>
          {t('取消')}
        </button>
        <button
          className={common.danger}
          disabled={busy || pending === null || !confirmed || (!!pending && !abandon)}
          onClick={() => {
            setBusy(true)
            void deleteForGood(project.id, confirmed, abandon)
              .then(deleted)
              .catch((e) => setError(t('清理未完成，可重試：{0}', [String(e)])))
              .finally(() => setBusy(false))
          }}
        >
          {busy ? t('清理中…') : t('永久刪除')}
        </button>
      </div>
    </Modal>
  )
}

/** Delete every project in "Recently deleted" for good, one after another. */
export function DeleteAllTrashed({
  projects,
  close,
  deleted,
}: {
  /** The list when the dialog opened; only these are deleted. */
  projects: TrashedProject[]
  close: () => void
  deleted: () => void
}) {
  const [confirmed, setConfirmed] = useState(false)
  const [abandon, setAbandon] = useState(false)
  /** Projects still to delete: a retry skips the finished ones. */
  const [left, setLeft] = useState(projects)
  /** Ids of projects with an unfinished recovery; null while checking. */
  const [pending, setPending] = useState<string[] | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  useEffect(() => {
    void Promise.all(projects.map(async (p) => ((await needsRecovery(p.id)) ? [p.id] : [])))
      .then((ids) => setPending(ids.flat()))
      .catch((e) => setError(t(String(e))))
  }, [projects])
  const unfinished = left.filter((p) => pending?.includes(p.id))

  async function removeAll() {
    setBusy(true)
    setError('')
    const failed: TrashedProject[] = []
    let reason = ''
    for (const p of left) {
      try {
        // oxlint-disable-next-line no-await-in-loop -- one at a time: a second write is refused as busy
        await deleteForGood(p.id, confirmed, abandon && !!pending?.includes(p.id))
      } catch (e) {
        failed.push(p)
        reason ||= `${p.name}: ${t(String(e))}`
      }
    }
    setBusy(false)
    if (!failed.length) return deleted()
    setLeft(failed)
    setError(t('清理未完成，可重試：{0}', [reason]))
  }

  return (
    <Modal title={t('永久刪除最近刪除裡的 {0} 個專案？', [left.length])} close={close} busy={busy}>
      <ul className={styles.deleteList}>
        {left.map((p) => (
          <li key={p.id} title={p.root}>
            {p.name}
          </li>
        ))}
      </ul>
      <p>{t('將刪除此工具保存的原圖備份、替換版本、封面、群組與操作歷史，且無法復原。')}</p>
      <p>
        {t(
          '遊戲資料夾不會被刪除，已套用的圖片將維持現狀。刪除後，無法再透過這些專案還原原圖。尚未套用的變更將一併刪除。',
        )}
      </p>
      <label className={common.checkLabel}>
        <input
          type="checkbox"
          checked={confirmed}
          disabled={busy}
          onChange={(e) => setConfirmed(e.target.checked)}
        />
        {t('我了解將失去原圖備份與還原能力')}
      </label>
      {unfinished.length > 0 && (
        <label className={`${common.checkLabel} ${common.warning}`}>
          <input
            type="checkbox"
            disabled={busy}
            checked={abandon}
            onChange={(e) => setAbandon(e.target.checked)}
          />
          {t('{0} 有未完成恢復；我確認放棄恢復，遊戲可能處於部分套用狀態', [
            unfinished.map((p) => p.name).join(', '),
          ])}
        </label>
      )}
      <p role="alert">{error}</p>
      <div className={common.modalActions}>
        <button disabled={busy} onClick={close}>
          {t('取消')}
        </button>
        <button
          className={common.danger}
          disabled={busy || !pending || !confirmed || (unfinished.length > 0 && !abandon)}
          onClick={() => void removeAll()}
        >
          {busy ? t('清理中…') : t('全部永久刪除')}
        </button>
      </div>
    </Modal>
  )
}
