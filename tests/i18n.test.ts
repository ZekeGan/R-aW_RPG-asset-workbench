import { it, expect, afterEach } from 'vitest'
import { readFileSync, readdirSync } from 'node:fs'
import { t, setLocale, messages, isLocale } from '../src/i18n'
import { simplify, messages as uiMessages } from '../src/i18n/messages'
afterEach(() => setLocale('zh-Hant'))
it('translates all four locales while preserving user data in placeholders', () => {
  for (const locale of ['zh-Hant', 'zh-Hans', 'en', 'ja'] as const) {
    setLocale(locale)
    const name = '原圖 / 日本語 🌙'
    expect(t('新增素材至群組「{0}」', [name])).toContain(name)
    expect(t('新增素材至群組「{0}」', [name])).not.toContain('{0}')
  }
  setLocale('en')
  expect(t('專案名稱')).toBe('Project name')
  expect(t('圖片 9000 × 9000 超過安全上限 33554432 像素')).toBe(
    'Image 9000 × 9000 exceeds the hard limit of 33554432 pixels',
  )
  expect(t('Error: 偵測外部變更，禁止覆蓋')).toContain('External change')
  expect(t('原始備份損壞：D:/原圖.png')).toBe('Original backup is damaged:D:/原圖.png')
  expect(t('透明通道：有 → 無')).toBe('Alpha channel: Yes → None')
  // A prefix ending in "。" or "：" followed by another known message translates both parts.
  expect(t('儲存故障：請先重試儲存檢查。資料庫完整性檢查失敗')).toBe(
    'Storage failure: retry the storage check first.Database integrity check failed',
  )
  expect(t('素材路徑清單與原專案不一致。缺少：img/a.png；新增：無')).toBe(
    'Asset paths differ from the original project. Missing: img/a.png; added: None',
  )
  setLocale('zh-Hans')
  expect(t('專案名稱')).toBe('项目名称')
  setLocale('ja')
  expect(t('專案名稱')).toBe('プロジェクト名')
  expect(isLocale('de')).toBe(false)
})
/** The placeholders of a text, `{0}`, `{1}`…, in order. */
const slots = (s: string) => [...s.matchAll(/\{\d+\}/g)].map((m) => m[0]).toSorted()
/** A translation key as a regular expression; t() trims, so a source literal may carry spaces. */
const literal = (key: string) => key.replaceAll('\n', '\\n').replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
it('every translation has matching placeholder indexes and nonempty text', () => {
  for (const [key, translations] of Object.entries(messages)) {
    for (const text of translations) {
      expect(text, key).toBeTruthy()
      expect(slots(text), key).toEqual(slots(key))
    }
  }
})
it('all static translation calls in the shipped UI have dictionary entries', () => {
  const files = readdirSync('src', { recursive: true, encoding: 'utf8' })
    .map((f) => f.replaceAll('\\', '/'))
    .filter((f) => /\.tsx?$/.test(f) && !f.startsWith('i18n/'))
    .map((f) => `src/${f}`)
  const missing = new Set<string>()
  for (const file of files) {
    const code = readFileSync(file, 'utf8')
    for (const m of code.matchAll(/\bt\(\s*'((?:[^'\\]|\\.)*)'/g)) {
      const key = m[1].replaceAll("\\'", "'").replaceAll('\\n', '\n').trim()
      if (/[\u3400-\u9fff]/.test(key) && !messages[key]) missing.add(key)
    }
  }
  expect([...missing]).toEqual([])
})
it('every interface translation is still used somewhere', () => {
  // Interface texts live in messages.ts; Rust-side texts (error-messages.ts) have their own check.
  const sources = (dir: string, ext: RegExp): string[] =>
    readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
      if (e.isDirectory()) return e.name === 'i18n' ? [] : sources(`${dir}/${e.name}`, ext)
      return ext.test(e.name) ? [readFileSync(`${dir}/${e.name}`, 'utf8')] : []
    })
  const code = [
    ...sources('src', /\.tsx?$/),
    ...sources('src-tauri/src', /\.rs$/),
    ...sources('crates/raw-core/src', /\.rs$/),
  ].join('\n')
  const unused = Object.keys(uiMessages).filter(
    (key) => !new RegExp(`['"]\\s*${literal(key)}\\s*['"]`).test(code),
  )
  expect(unused).toEqual([])
})
it('simplified terminology uses user-facing regional vocabulary', () => {
  expect(simplify('專案檔案匯入匯出記憶體')).toBe('项目文件导入导出内存')
  expect(simplify('檢視並套用')).toBe('查看并应用')
  expect(simplify('復原')).toBe('撤销')
  expect(simplify('圖片與上傳紀錄會被刪除，且無法復原。')).toBe(
    '图片与上传记录会被删除，且无法恢复。',
  )
  expect(simplify('放棄未儲存變更並關閉')).toBe('放弃未保存的更改并关闭')
  expect(simplify('把遊戲資料夾拖到這裡，或按「建立專案」')).toBe(
    '把游戏文件夹拖到这里，或点击“创建项目”',
  )
})
it('simplified texts keep no Traditional-only wording', () => {
  const leftover =
    /[\u6a94「」?]|档名|搜寻|储存|预设|视窗|复原|检视|滑杆|金钥|副档|开启|载入|支援|连结|群组/
  const bad = Object.keys(messages)
    .map(simplify)
    .filter((text) => leftover.test(text))
  expect(bad).toEqual([])
})
