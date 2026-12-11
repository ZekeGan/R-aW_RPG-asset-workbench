// End-to-end check of the Tauri build through its real window: create a project from a fake MZ game, upload a
// replacement image, apply it to the game and confirm the game file changed. Playwright drives WebView2 over the
// Chrome DevTools Protocol; native dialogs are answered by the debug-only script in src-tauri/src/scripted.rs.
//
// Needs the debug build: `npx tauri build --debug --no-bundle`, then `npm run test:tauri`.
// Everything (app data, WebView2 profile, the game) lives in a temporary folder that is deleted afterwards.
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync } from 'node:fs';
import { mkdir, mkdtemp, readFile, rm, writeFile, appendFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { chromium, type Page } from 'playwright-core';
import sharp from 'sharp';

const exe = resolve('target/debug/RPG Asset Workbench.exe');
const port = 9345;
const sha = (b: Buffer) => createHash('sha256').update(b).digest('hex');
const image = (r: number, g: number, b: number) =>
  sharp({ create: { width: 12, height: 8, channels: 4, background: { r, g, b, alpha: 1 } } }).png().toBuffer();

if (!existsSync(exe)) {
  console.error(`Missing ${exe}. Build it first: npx tauri build --debug --no-bundle`);
  process.exit(1);
}

const root = await mkdtemp(join(tmpdir(), 'raw-tauri-ui-'));
const game = join(root, 'game'),
  answers = join(root, 'dialogs.txt'),
  replacement = join(root, 'green.png');
for (const d of ['js', 'data', 'img/pictures']) await mkdir(join(game, d), { recursive: true });
await writeFile(join(game, 'js/rmmz_core.js'), "Utils.RPGMAKER_NAME = 'MZ';");
await writeFile(join(game, 'data/System.json'), JSON.stringify({ gameTitle: 'UI 測試遊戲' }));
await writeFile(join(game, 'img/pictures/a.png'), await image(255, 0, 0));
await writeFile(replacement, await image(0, 255, 0));
await writeFile(answers, '');
/** Queue the answer for the next native dialog. */
const answer = (line: string) => appendFile(answers, line + '\n');

const app = spawn(exe, [], {
  env: {
    ...process.env,
    RAW_DATA_DIR: join(root, 'data'),
    RAW_TEST_DIALOGS: answers,
    WEBVIEW2_USER_DATA_FOLDER: join(root, 'webview'),
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
  },
  stdio: 'ignore',
});

const errors: string[] = [];
const step = (name: string) => console.log('·', name);
let failed = false;
try {
  let browser;
  for (let i = 0; i < 60 && !browser; i++) {
    browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`).catch(() => undefined);
    if (!browser) await new Promise((r) => setTimeout(r, 500));
  }
  if (!browser) throw Error('WebView2 did not open the debugging port within 30 s');
  const page: Page = browser.contexts()[0].pages()[0] ?? (await browser.contexts()[0].waitForEvent('page'));
  page.on('pageerror', (e) => errors.push(e.message));
  page.setDefaultTimeout(20000);
  const button = (name: string | RegExp) => page.getByRole('button', { name, exact: typeof name === 'string' });

  step('home page is empty');
  await page.getByText('尚無遊戲專案').waitFor();

  step('create a project from the fake game');
  await button('＋ 建立專案').click();
  await answer(game);
  await button('選擇資料夾').click();
  await page.getByText('✓ 已辨識 RPG Maker').waitFor();
  await page.getByLabel('我確認這是未修改的遊戲來源').check();
  await button('建立專案').click();
  await page.getByText('1 張素材', { exact: true }).waitFor({ timeout: 60000 });

  step('upload a replacement image');
  await button('詳細內容 →').click();
  await answer(replacement);
  await button('↥ 上傳替換圖片').click();
  await page.getByText('✓ 圖片規格一致').waitFor();
  await button('確認匯入').click();
  await page.getByText('V1 · 待套用', { exact: true }).waitFor();
  await button('← 返回列表').click();

  step('apply it to the game');
  await button(/套用到遊戲/).click();
  await page.getByLabel('我已確認目標遊戲、圖片差異與寫入範圍').check();
  await button('↥ 套用全部待套用圖片').click();
  await page.getByText('操作已完成並保存紀錄').waitFor({ timeout: 60000 });
  const written = await readFile(join(game, 'img/pictures/a.png'));
  if (sha(written) !== sha(await readFile(replacement))) throw Error('the game file was not replaced');

  step('dialogs and page errors');
  const log = await readFile(answers + '.log', 'utf8');
  for (const kind of ['pick_folder', 'pick_image'])
    if (!log.includes(kind + '\t')) throw Error(`no ${kind} dialog in the log:\n${log}`);
  if (errors.length) throw Error('page errors:\n' + errors.join('\n'));
  await browser.close();
  console.log('PASS');
} catch (e) {
  failed = true;
  console.error('FAIL', e instanceof Error ? e.message : e);
} finally {
  spawn('taskkill', ['/PID', String(app.pid), '/T', '/F'], { stdio: 'ignore' }).on('exit', async () => {
    await new Promise((r) => setTimeout(r, 1000));
    await rm(root, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
    process.exit(failed ? 1 : 0);
  });
}
