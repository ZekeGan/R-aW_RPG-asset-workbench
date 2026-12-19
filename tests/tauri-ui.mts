// End-to-end check of the Tauri build through its real window: create a project from a fake MZ game, upload a
// replacement image, apply it to the game and confirm the game file changed. Playwright drives WebView2 over the
// Chrome DevTools Protocol; native dialogs are answered by the debug-only script in src-tauri/src/scripted.rs.
//
// Needs the debug build: `npm run build:debug`, then `npm run test:tauri`.
// Everything (app data, WebView2 profile, the game) lives in a temporary folder that is deleted afterwards.
import { spawn } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync } from 'node:fs'
import { mkdir, mkdtemp, readdir, readFile, rm, writeFile, appendFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join, resolve as resolvePath } from 'node:path'
import { chromium, type Page } from 'playwright-core'
import { crc32, deflateSync } from 'node:zlib'

const exe = resolvePath('target/debug/RPG Asset Workbench.exe')
const port = 9345
const sha = (b: Buffer) => createHash('sha256').update(b).digest('hex')
/** One PNG chunk: length, type, data and CRC. */
function chunk(type: string, data: Buffer) {
  const body = Buffer.concat([Buffer.from(type, 'latin1'), data])
  const out = Buffer.alloc(body.length + 8)
  out.writeUInt32BE(data.length, 0)
  body.copy(out, 4)
  out.writeUInt32BE(crc32(body), body.length + 4)
  return out
}
/** A solid 12×8 RGBA PNG, encoded by hand so the test needs no image library. */
function image(r: number, g: number, b: number) {
  const width = 12
  const height = 8
  const header = Buffer.alloc(13)
  header.writeUInt32BE(width, 0)
  header.writeUInt32BE(height, 4)
  header.set([8, 6, 0, 0, 0], 8) // 8-bit RGBA, no interlace
  const row = Buffer.from([0, ...Array.from({ length: width }, () => [r, g, b, 255]).flat()])
  const pixels = Buffer.concat(Array.from({ length: height }, () => row))
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', header),
    chunk('IDAT', deflateSync(pixels)),
    chunk('IEND', Buffer.alloc(0)),
  ])
}

if (!existsSync(exe)) {
  console.error(`Missing ${exe}. Build it first: npm run build:debug`)
  process.exit(1)
}

const root = await mkdtemp(join(tmpdir(), 'raw-tauri-ui-'))
const game = join(root, 'game')
const answers = join(root, 'dialogs.txt')
const replacement = join(root, 'green.png')
for (const d of ['js', 'data', 'img/pictures/cg']) await mkdir(join(game, d), { recursive: true })
await writeFile(join(game, 'js/rmmz_core.js'), "Utils.RPGMAKER_NAME = 'MZ';")
await writeFile(join(game, 'data/System.json'), JSON.stringify({ gameTitle: 'UI 測試遊戲' }))
await writeFile(join(game, 'img/pictures/a.png'), image(255, 0, 0))
// A subfolder, so the asset list splits a folder into sections.
await writeFile(join(game, 'img/pictures/cg/c.png'), image(255, 0, 255))
// With RAW_UI_SHOT the game gets enough extra images for the scan progress to be captured.
if (process.env.RAW_UI_SHOT) {
  for (let i = 0; i < 1500; i++) {
    await writeFile(join(game, `img/pictures/z${i}.png`), image(0, 0, 255))
  }
}
await writeFile(replacement, image(0, 255, 0))
// Batch import: a folder with the same relative paths as many game images, so every row pairs by itself.
const batchSource = join(root, 'batch')
const batchRows = 12
await mkdir(join(batchSource, 'img/pictures'), { recursive: true })
for (let i = 0; i < batchRows; i++) {
  await writeFile(join(game, `img/pictures/b${i}.png`), image(255, 255, 0))
  await writeFile(join(batchSource, `img/pictures/b${i}.png`), image(0, 255, 255))
}
await writeFile(answers, '')
/** Queue the answer for the next native dialog. */
const answer = (line: string) => appendFile(answers, `${line}\n`)

const app = spawn(exe, [], {
  env: {
    ...process.env,
    RAW_DATA_DIR: join(root, 'data'),
    RAW_TEST_DIALOGS: answers,
    WEBVIEW2_USER_DATA_FOLDER: join(root, 'webview'),
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
  },
  stdio: 'ignore',
})

const errors: string[] = []
const step = (name: string) => console.log('·', name)
let failed = false
try {
  let browser
  for (let i = 0; i < 60 && !browser; i++) {
    browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`).catch(() => undefined)
    if (!browser) await new Promise((resolve) => setTimeout(resolve, 500))
  }
  if (!browser) throw Error('WebView2 did not open the debugging port within 30 s')
  const page: Page =
    browser.contexts()[0].pages()[0] ?? (await browser.contexts()[0].waitForEvent('page'))
  page.on('pageerror', (e) => errors.push(e.message))
  page.setDefaultTimeout(20000)
  const button = (name: string | RegExp) =>
    page.getByRole('button', { name, exact: typeof name === 'string' })

  step('home page is empty')
  await page.getByText('尚無遊戲專案').waitFor()

  step('frameless window with its own controls')
  for (const name of ['最小化', '最大化', '關閉']) await button(name).waitFor()

  // A native drag cannot be scripted; the test sends the events Tauri emits for one.
  const drag = (kind: 'enter' | 'drop' | 'leave', paths: string[] = []) =>
    page.evaluate(
      ([event, payload]) =>
        (
          window as unknown as {
            __TAURI_INTERNALS__: { invoke: (c: string, a: unknown) => Promise<unknown> }
          }
        ).__TAURI_INTERNALS__.invoke('plugin:event|emit', { event, payload }),
      [`tauri://drag-${kind}`, { paths, position: { x: 300, y: 300 } }] as const,
    )

  step('dragging a game over the project list says what dropping does')
  await drag('enter', [join(game, 'img')])
  await page.getByText('放開以建立專案').waitFor()
  if (process.env.RAW_UI_SHOT) {
    await page.screenshot({ path: process.env.RAW_UI_SHOT.replace(/\.png$/, '-drop.png') })
  }
  await drag('leave')
  await page.getByText('放開以建立專案').waitFor({ state: 'detached' })

  step('create a project from the fake game')
  await button('建立專案').click()
  await answer(game)
  await button('選擇資料夾').click()
  await page.getByText('已辨識 RPG Maker').waitFor()
  await button('建立專案').click()
  if (process.env.RAW_UI_SHOT) {
    await page.getByText(/ \/ [\d,]+ 張/).waitFor()
    await page.screenshot({ path: process.env.RAW_UI_SHOT.replace(/\.png$/, '-scan.png') })
  }
  const row = page.getByTestId('asset-list').locator('article').first()
  await row.getByText('a.png', { exact: true }).waitFor({ timeout: 60000 })

  step('upload a replacement from the inspector')
  await row.click()
  await answer(replacement)
  await button('上傳替換圖片').click()
  await button('確認匯入').click()
  await row.getByText('V1 待套用', { exact: true }).waitFor()

  step('apply it from the tray')
  await button('檢視並套用').click()
  await button('套用 1 張').click()
  await row.getByText('遊戲中 V1', { exact: true }).waitFor({ timeout: 60000 })
  const written = await readFile(join(game, 'img/pictures/a.png'))
  if (sha(written) !== sha(await readFile(replacement))) {
    throw Error('the game file was not replaced')
  }

  step('switching versions has no dialog and can be undone')
  await button('換回原圖').click()
  await row.getByText('原圖 待套用', { exact: true }).waitFor()
  await button('復原').click()
  await row.getByText('遊戲中 V1', { exact: true }).waitFor()

  step('folders count what is in the game')
  await page.getByTitle('0 張待套用、1 張遊戲中').first().waitFor()
  // RAW_UI_SHOT=<file.png> keeps screenshots of the workbench for a visual check: the window
  // as it is, then emulated 760px wide (file name with "-narrow").
  if (process.env.RAW_UI_SHOT) {
    await page.screenshot({ path: process.env.RAW_UI_SHOT })
    const size = page.viewportSize()
    await page.setViewportSize({ width: 760, height: size?.height ?? 720 })
    await page.screenshot({ path: process.env.RAW_UI_SHOT.replace(/\.png$/, '-narrow.png') })
    if (size) await page.setViewportSize(size)
  }

  step('a folder with a subfolder lists its images in sections')
  await page.getByTitle('img/pictures', { exact: true }).click()
  await button(/^本資料夾 /).waitFor()
  if (process.env.RAW_UI_SHOT) {
    await page.screenshot({ path: process.env.RAW_UI_SHOT.replace(/\.png$/, '-folders.png') })
  }
  step('folding a section hides its rows; the arrow shows only that folder')
  const list = page.getByTestId('asset-list')
  // The inspector drawer covers the list in a narrow window; Escape folds it.
  await page.keyboard.press('Escape')
  await button(/^本資料夾 /).click()
  await list.getByText('a.png', { exact: true }).waitFor({ state: 'detached' })
  await list.getByText('c.png', { exact: true }).waitFor()
  if (process.env.RAW_UI_SHOT) {
    await page.screenshot({ path: process.env.RAW_UI_SHOT.replace(/\.png$/, '-folded.png') })
  }
  await button('全部展開').waitFor({ state: 'detached' })
  await list.getByRole('button', { name: /^cg / }).click()
  await button('全部展開').click()
  await list.getByText('a.png', { exact: true }).waitFor()
  await button('全部收合').click()
  await list.getByText('c.png', { exact: true }).waitFor({ state: 'detached' })
  await button('只看這個資料夾').click()
  await page.getByRole('heading', { name: 'pictures/cg' }).waitFor()
  await button(/^全部素材/).click()

  step('batch import checks every row by itself, none stays on "Checking…"')
  await button('批量匯入').click()
  await answer(batchSource)
  await button('選擇圖片資料夾').click()
  await page.getByRole('tab', { name: `全部 ${batchRows}` }).waitFor()
  await page.getByRole('tab', { name: `已就緒 ${batchRows}` }).waitFor()
  if (await page.getByText('另有操作正在執行，請稍候').count()) {
    throw Error('batch checks collided with another command')
  }
  await button('返回工作臺').click()

  step('the logo goes back to the project list')
  await button('回到專案首頁').click()
  await button('開啟專案').waitFor()

  step('dropping a game that has a project opens it')
  await drag('enter', [game])
  await page.getByText('放開以開啟專案').waitFor()
  await drag('drop', [game])
  await row.getByText('遊戲中 V1', { exact: true }).waitFor()

  step('deleting moves the project to Recently deleted and can be undone')
  await button('回到專案首頁').click()
  await button('刪除專案').click()
  await page.getByText('已將「UI 測試遊戲」移到最近刪除').waitFor()
  await page.getByText('最近刪除（1）').waitFor()
  await button('復原').click()
  await button('開啟專案').waitFor()
  await page.getByText('最近刪除（1）').waitFor({ state: 'detached' })

  step('permanent deletion from Recently deleted keeps the game')
  await button('刪除專案').click()
  await page.getByText('最近刪除（1）').click()
  if (process.env.RAW_UI_SHOT) {
    await page.screenshot({ path: process.env.RAW_UI_SHOT.replace(/\.png$/, '-trash.png') })
  }
  await button('永久刪除').click()
  await page.getByLabel('我了解將失去原圖備份與還原能力').check()
  await page.getByRole('dialog').getByRole('button', { name: '永久刪除' }).click()
  await page.getByText('尚無遊戲專案').waitFor()
  if (sha(await readFile(join(game, 'img/pictures/a.png'))) !== sha(await readFile(replacement))) {
    throw Error('deleting the project changed the game')
  }

  step('Recently deleted shows its total size and can be emptied at once')
  for (const name of ['one', 'two']) {
    const other = join(root, name)
    for (const d of ['js', 'data', 'img/pictures']) await mkdir(join(other, d), { recursive: true })
    await writeFile(join(other, 'js/rmmz_core.js'), "Utils.RPGMAKER_NAME = 'MZ';")
    await writeFile(join(other, 'data/System.json'), JSON.stringify({ gameTitle: name }))
    await writeFile(join(other, 'img/pictures/a.png'), image(255, 0, 0))
    await button('建立專案').click()
    await answer(other)
    await button('選擇資料夾').click()
    await page.getByText('已辨識 RPG Maker').waitFor()
    await button('建立專案').click()
    await row.getByText('a.png', { exact: true }).waitFor({ timeout: 60000 })
    await button('回到專案首頁').click()
    await button('刪除專案').click()
    await page.getByText('尚無遊戲專案').waitFor()
  }
  await page.getByText(/最近刪除（2） · \d+ KB/).click()
  await button('全部永久刪除').click()
  const dialog = page.getByRole('dialog')
  await dialog.getByText('永久刪除最近刪除裡的 2 個專案？').waitFor()
  if (process.env.RAW_UI_SHOT) {
    await page.screenshot({ path: process.env.RAW_UI_SHOT.replace(/\.png$/, '-trash-all.png') })
  }
  const deleteAll = dialog.getByRole('button', { name: '全部永久刪除' })
  if (await deleteAll.isEnabled()) throw Error('delete all does not wait for the confirmation')
  await dialog.getByLabel('我了解將失去原圖備份與還原能力').check()
  await deleteAll.click()
  await dialog.waitFor({ state: 'detached' })
  await page.getByText(/最近刪除（/).waitFor({ state: 'detached' })
  for (const name of ['one', 'two']) {
    if (!existsSync(join(root, name, 'img/pictures/a.png'))) throw Error('a game file is gone')
  }
  if ((await readdir(join(root, 'data/projects'))).length) {
    throw Error('project files are left in the data folder')
  }

  step('dialogs and page errors')
  const log = await readFile(`${answers}.log`, 'utf8')
  for (const kind of ['pick_folder', 'pick_image']) {
    if (!log.includes(`${kind}\t`)) throw Error(`no ${kind} dialog in the log:\n${log}`)
  }
  if (errors.length) throw Error(`page errors:\n${errors.join('\n')}`)
  await browser.close()
  console.log('PASS')
} catch (e) {
  failed = true
  console.error('FAIL', e instanceof Error ? e.message : e)
} finally {
  spawn('taskkill', ['/PID', String(app.pid), '/T', '/F'], { stdio: 'ignore' }).on(
    'exit',
    async () => {
      await new Promise((resolve) => setTimeout(resolve, 1000))
      await rm(root, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 })
      process.exit(failed ? 1 : 0)
    },
  )
}
