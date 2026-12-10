import { randomUUID } from 'node:crypto';
import { lstat, realpath, readdir, mkdir } from 'node:fs/promises';
import { join, basename } from 'node:path';
import { Store } from '../infra/store';
import { decodePng, validatePng } from '../infra/png';
import { decodeGame, encodeGame, pngPath, validateKey, encryptedPath } from '../infra/codec';
import {
  confined,
  stableRead,
  sha256,
  overlaps,
  writeNewVerified,
  isGameImage,
  listGameImages,
} from '../infra/fs';
import type { Asset, Project, ScanProgress, ScanPlan } from '../../shared/contracts';
const key = (s: string) => (process.platform === 'win32' ? s.toLowerCase() : s);
const message = (e: unknown) => (e instanceof Error ? e.message : String(e));
const BOOT_LIMIT = 8 * 1024 * 1024;
// Read standard boot references without evaluating any game scripts.
async function bootEngine(root: string) {
  try {
    const html = (await stableRead(await confined(root, 'index.html'), BOOT_LIMIT))
      .toString('utf8')
      .replace(/<!--[\s\S]*?-->/g, '');
    const scripts = [...html.matchAll(/<script\b[^>]*\bsrc\s*=\s*['"]([^'"]+)['"][^>]*>/gi)].map(
      (match) => match[1],
    );
    if (scripts.includes('js/main.js')) {
      const main = (await stableRead(await confined(root, 'js/main.js'), BOOT_LIMIT))
        .toString('utf8')
        .replace(/\/\*[\s\S]*?\*\/|\/\/[^\r\n]*/g, '');
      const urls = main.match(/\b(?:const|let|var)\s+scriptUrls\s*=\s*\[([^\]]*)\]/)?.[1];
      if (urls) scripts.push(...[...urls.matchAll(/['"]([^'"]+)['"]/g)].map((match) => match[1]));
    }
    const mv = scripts.includes('js/rpg_core.js'),
      mz = scripts.includes('js/rmmz_core.js');
    if (mv !== mz) return mv ? 'MV' : 'MZ';
  } catch {
    // Missing or unreadable boot evidence must leave detection ambiguous.
  }
  return null;
}
export async function detectGame(selected: string) {
  const base = await realpath(selected),
    found: {
      root: string;
      engine: 'MV' | 'MZ';
      name: string;
      encryptionKey: string | null;
      systemHash: string;
    }[] = [];
  for (const candidate of [base, join(base, 'www')]) {
    const start = found.length;
    try {
      const root = await realpath(candidate);
      if (candidate !== base && (await lstat(candidate)).isSymbolicLink()) continue;
      const systemBytes = await stableRead(await confined(root, 'data/System.json'), BOOT_LIMIT);
      const system = JSON.parse(systemBytes.toString('utf8'));
      if (!system || typeof system !== 'object') continue;
      for (const [engine, file] of [
        ['MV', 'rpg_core.js'],
        ['MZ', 'rmmz_core.js'],
      ] as const) {
        try {
          const code = (await stableRead(await confined(root, 'js/' + file), BOOT_LIMIT)).toString(
            'utf8',
          );
          if (!new RegExp('Utils\\.RPGMAKER_NAME\\s*=\\s*[\'"]' + engine + '[\'"]').test(code))
            continue;
          if (!(await lstat(await confined(root, 'img'))).isDirectory()) continue;
          const encryptionKey =
            system.hasEncryptedImages === true ? validateKey(system.encryptionKey) : null;
          found.push({
            root,
            engine,
            encryptionKey,
            systemHash: sha256(systemBytes),
            name: typeof system.gameTitle === 'string' ? system.gameTitle : basename(base),
          });
        } catch (e) {
          if (e instanceof Error && e.message.includes('金鑰')) throw e;
        }
      }
      if (found.length - start === 2) {
        const engine = await bootEngine(root);
        if (engine) {
          const selected = found.slice(start).find((game) => game.engine === engine)!;
          found.splice(start, 2, selected);
        }
      }
    } catch (e) {
      if (e instanceof Error && e.message.includes('金鑰')) throw e;
    }
  }
  if (found.length !== 1)
    throw Error(
      found.length
        ? '找到多個引擎位置，請直接選擇正確的素材根目錄'
        : '無法辨識標準 MV／MZ 遊戲；需要 data/System.json、核心腳本及 img 資料夾',
    );
  return found[0];
}
export class Catalog {
  private scanDrafts = new Map<
    string,
    { id: string; root: string; hashes: Map<string, string>; plan: ScanPlan }
  >();
  private previewTail: Promise<unknown> = Promise.resolve();
  private busy = false;
  private aborted = false;
  progress: ScanProgress = { running: false, processed: 0, errors: 0, current: '' };
  constructor(
    private store: Store,
    private dataRoot: string,
  ) {
    store.db.prepare("UPDATE projects SET status='interrupted' WHERE status='scanning'").run();
  }
  list() {
    return this.store.db
      .prepare('SELECT id,name,root,engine,status,created FROM projects ORDER BY created DESC')
      .all() as Project[];
  }
  assets(id: unknown) {
    this.project(id);
    return this.store.db
      .prepare(
        'SELECT id,project_id AS projectId,path,hash,width,height,alpha,error FROM assets WHERE project_id=? ORDER BY path',
      )
      .all(id) as Asset[];
  }
  private project(id: unknown) {
    if (typeof id !== 'string') throw Error('專案 ID 無效');
    const p = this.store.db
      .prepare('SELECT id,name,root,engine,status,created FROM projects WHERE id=?')
      .get(id) as Project | undefined;
    if (!p) throw Error('找不到專案');
    return p;
  }
  cancel() {
    this.aborted = true;
  }
  private async assertSeparate(root: string, failure: string) {
    if (overlaps(await realpath(this.dataRoot), root)) throw Error(failure);
  }
  private recordError(projectId: string, path: string, error: string) {
    this.store.db
      .prepare('INSERT INTO assets(id,project_id,path,error) VALUES(?,?,?,?)')
      .run(randomUUID(), projectId, path, error);
    this.progress.errors++;
  }
  /** Validate one game image (extension, container, PNG) without storing anything. */
  private inspectImage(path: string, engine: string, codecKey: string | null, bytes: Buffer) {
    if (encryptedPath(path) && !path.toLowerCase().endsWith(engine === 'MV' ? '.rpgmvp' : '.png_'))
      throw Error('加密副檔名與引擎不符');
    return validatePng(decodeGame(bytes, path, codecKey), pngPath(basename(path)));
  }
  /** Keep verified game bytes as the fixed original and register the asset. */
  private async storeOriginal(
    projectId: string,
    folder: string,
    path: string,
    bytes: Buffer,
    preview: { width: number; height: number; hasAlpha: boolean },
  ) {
    // Storage failures abort the scan instead of being disguised as invalid images.
    const assetId = randomUUID();
    await writeNewVerified(join(folder, assetId + '.png'), bytes, '原始備份驗證失敗');
    this.store.db
      .prepare(
        'INSERT INTO assets(id,project_id,path,hash,width,height,alpha) VALUES(?,?,?,?,?,?,?)',
      )
      .run(
        assetId,
        projectId,
        path,
        sha256(bytes),
        preview.width,
        preview.height,
        Number(preview.hasAlpha),
      );
    this.progress.processed++;
  }
  async create(selected: string, name: string, confirmed: boolean) {
    if (this.busy) throw Error('已有掃描正在執行');
    if (confirmed !== true) throw Error('請先確認來源為未修改的測試副本');
    if (typeof name !== 'string' || name.trim().length > 100) throw Error('專案名稱最多 100 字');
    this.busy = true;
    this.aborted = false;
    this.progress = { running: true, processed: 0, errors: 0, current: '辨識遊戲…' };
    let id: string | undefined;
    try {
      const game = await detectGame(selected);
      await this.assertSeparate(game.root, '遊戲位置與工具資料目錄不可重疊');
      if (this.store.db.prepare('SELECT id FROM projects WHERE root_key=?').get(key(game.root)))
        throw Error('這個遊戲位置已有專案，請開啟原專案');
      id = randomUUID();
      const folder = join(this.dataRoot, 'projects', id, 'originals');
      await mkdir(folder, { recursive: true });
      this.store.db
        .prepare('INSERT INTO projects VALUES(?,?,?,?,?,?,?)')
        .run(
          id,
          name.trim() || game.name,
          game.root,
          key(game.root),
          game.engine,
          'scanning',
          new Date().toISOString(),
        );
      const projectId = id;
      this.store.db
        .prepare('INSERT INTO project_codecs VALUES(?,?,?)')
        .run(id, game.encryptionKey, game.systemHash);
      // The first scan records unreadable folders and links as asset errors and keeps going.
      const visit = async (rel: string): Promise<void> => {
        if (this.aborted) return;
        let entries;
        try {
          entries = await readdir(await confined(game.root, rel), { withFileTypes: true });
        } catch (e) {
          this.recordError(projectId, rel, String(e));
          return;
        }
        for (const entry of entries) {
          if (this.aborted) return;
          const path = rel + '/' + entry.name;
          this.progress.current = path;
          if (entry.isSymbolicLink()) {
            this.recordError(projectId, path, '跳過符號連結／接合點');
            continue;
          }
          if (entry.isDirectory()) {
            await visit(path);
            continue;
          }
          if (!isGameImage(path)) continue;
          let bytes: Buffer, preview;
          try {
            bytes = await stableRead(await confined(game.root, path));
            preview = await this.inspectImage(path, game.engine, game.encryptionKey, bytes);
            const current = await stableRead(await confined(game.root, path));
            if (sha256(current) !== sha256(bytes)) throw Error('掃描時來源變更，未建立基準');
          } catch (e) {
            this.recordError(projectId, path, message(e));
            this.progress.processed++;
            continue;
          }
          await this.storeOriginal(projectId, folder, path, bytes, preview);
        }
      };
      await visit('img');
      this.store.db
        .prepare('UPDATE projects SET status=? WHERE id=?')
        .run(this.aborted ? 'cancelled' : this.progress.errors ? 'warnings' : 'ready', id);
      return this.project(id);
    } catch (e) {
      if (id) this.store.db.prepare("UPDATE projects SET status='failed' WHERE id=?").run(id);
      throw e;
    } finally {
      this.busy = false;
      this.progress.running = false;
      this.progress.current = '';
    }
  }
  codec(id: string) {
    return this.store.db
      .prepare(
        'SELECT encryption_key AS key,system_hash AS systemHash FROM project_codecs WHERE project_id=?',
      )
      .get(id) as { key: string | null; systemHash: string } | undefined;
  }
  decode(id: string, path: string, bytes: Buffer) {
    return decodeGame(bytes, path, this.codec(id)?.key ?? null);
  }
  encode(id: string, path: string, bytes: Buffer) {
    return encodeGame(bytes, path, this.codec(id)?.key ?? null);
  }
  async validateGame(id: string) {
    const project = this.project(id),
      codec = this.codec(id);
    const game = await detectGame(project.root);
    if (game.engine !== project.engine || (codec && game.encryptionKey !== codec.key))
      throw Error('遊戲引擎或加密設定與原專案不一致');
    if (
      codec &&
      sha256(await stableRead(await confined(project.root, 'data/System.json'), BOOT_LIMIT)) !==
        codec.systemHash
    )
      throw Error('遊戲設定自建立後已變更，禁止寫入');
  }
  async availability(id: string) {
    try {
      await this.validateGame(id);
      return { online: true, error: null };
    } catch (e) {
      return {
        online: false,
        error: '找不到或無法驗證遊戲資料夾，請重新連結遊戲位置。' + String(e),
      };
    }
  }
  /** Hash the game file is expected to have now: the original, or the deployed version. */
  private async expectedHash(a: Asset) {
    if (!a.hash || a.error) throw Error('素材沒有可驗證基準：' + a.path);
    const managed = await realpath(this.dataRoot);
    const original = await stableRead(
      await confined(managed, `projects/${a.projectId}/originals/${a.id}.png`),
    );
    if (sha256(original) !== a.hash) throw Error('原始備份損壞：' + a.path);
    const state = this.store.db.prepare('SELECT deployed FROM selections WHERE asset_id=?').get(a.id) as
      | { deployed: string | null }
      | undefined;
    if (!state?.deployed) return a.hash;
    const version = this.store.db
      .prepare('SELECT hash FROM versions WHERE id=? AND asset_id=?')
      .get(state.deployed, a.id) as { hash: string } | undefined;
    if (!version) throw Error('部署紀錄不完整');
    const bytes = await stableRead(
      await confined(managed, `projects/${a.projectId}/versions/${state.deployed}.png`),
    );
    if (sha256(bytes) !== version.hash) throw Error('版本備份損壞');
    return sha256(this.encode(a.projectId, a.path, bytes));
  }
  async scanPlan(id: string): Promise<ScanPlan> {
    if (this.busy) throw Error('掃描中');
    await this.validateGame(id);
    const project = this.project(id),
      assets = this.assets(id),
      paths = await listGameImages(project.root);
    const plan: ScanPlan = { token: randomUUID(), added: [], changed: [], missing: [] };
    const hashes = new Map<string, string>(),
      byPath = new Map(assets.map((a) => [a.path, a]));
    for (const path of paths) {
      const current = sha256(await stableRead(await confined(project.root, path)));
      hashes.set(path, current);
      const asset = byPath.get(path);
      if (!asset) plan.added.push(path);
      else if (asset.error || !asset.hash || current !== (await this.expectedHash(asset)))
        plan.changed.push(path);
    }
    plan.missing = assets.filter((a) => !hashes.has(a.path)).map((a) => a.path);
    this.scanDrafts.clear();
    this.scanDrafts.set(plan.token, { id, root: project.root, hashes, plan });
    return plan;
  }
  async scanCommit(id: string, token: string) {
    if (this.busy) throw Error('掃描中');
    const draft = this.scanDrafts.get(token);
    this.scanDrafts.delete(token);
    if (!draft || draft.id !== id || draft.root !== this.project(id).root)
      throw Error('掃描確認已過期');
    const previous = this.project(id).status;
    const resume = !['ready', 'warnings'].includes(previous);
    if (resume && (draft.plan.changed.length || draft.plan.missing.length))
      throw Error('已保存素材與來源不一致，不能續掃；基準保持不變');
    this.busy = true;
    this.aborted = false;
    this.progress = { running: true, processed: 0, errors: 0, current: '核對來源…' };
    try {
      await this.validateGame(id);
      const paths = await listGameImages(draft.root);
      for (const asset of this.assets(id).filter((a) => a.hash && !a.error))
        await this.expectedHash(asset);
      if (paths.length !== draft.hashes.size || paths.some((p) => !draft.hashes.has(p)))
        throw Error('來源清單已變更，請重新掃描確認');
      for (const path of paths) {
        if (sha256(await stableRead(await confined(draft.root, path))) !== draft.hashes.get(path))
          throw Error('來源已變更，請重新確認：' + path);
      }
      if (resume) this.store.db.prepare("UPDATE projects SET status='scanning' WHERE id=?").run(id);
      const folder = await confined(await realpath(this.dataRoot), `projects/${id}/originals`);
      const engine = this.project(id).engine,
        codecKey = this.codec(id)?.key ?? null;
      for (const path of draft.plan.added) {
        if (this.aborted) break;
        this.progress.current = path;
        const bytes = await stableRead(await confined(draft.root, path));
        if (sha256(bytes) !== draft.hashes.get(path)) throw Error('新增來源已變更：' + path);
        let preview;
        try {
          preview = await this.inspectImage(path, engine, codecKey, bytes);
        } catch (e) {
          this.recordError(id, path, message(e));
          this.progress.processed++;
          continue;
        }
        await this.storeOriginal(id, folder, path, bytes, preview);
      }
      const status =
        resume && this.aborted
          ? 'cancelled'
          : this.assets(id).some((a) => a.error)
            ? 'warnings'
            : 'ready';
      this.store.db.prepare('UPDATE projects SET status=? WHERE id=?').run(status, id);
      return this.project(id);
    } catch (e) {
      if (resume) this.store.db.prepare("UPDATE projects SET status='failed' WHERE id=?").run(id);
      throw e;
    } finally {
      this.busy = false;
      this.progress.running = false;
      this.progress.current = '';
    }
  }
  async relink(id: string, selected: string) {
    if (this.busy) throw Error('掃描中不可重新連結');
    const project = this.project(id),
      game = await detectGame(selected);
    if (game.engine !== project.engine) throw Error('引擎與原專案不一致');
    const codec = this.codec(id);
    if (codec && (codec.key !== game.encryptionKey || codec.systemHash !== game.systemHash))
      throw Error('遊戲設定與原專案不一致');
    await this.assertSeparate(game.root, '不可連結到工具資料位置');
    const existing = this.list().find((p) => key(p.root) === key(game.root) && p.id !== id);
    if (existing) throw Error('此位置已有其他專案');
    const assets = this.assets(id);
    if (!assets.length || assets.some((a) => a.error || !a.hash))
      throw Error('專案掃描不完整，無法安全重新連結');
    const found = await listGameImages(game.root, () => {
      throw Error('新位置含連結');
    });
    const foundSet = new Set(found),
      known = new Set(assets.map((a) => a.path));
    const missing = assets.filter((a) => !foundSet.has(a.path)).map((a) => a.path);
    const added = found.filter((path) => !known.has(path));
    if (missing.length)
      throw Error(
        '素材路徑清單與原專案不一致。缺少：' +
          (missing.join('、') || '無') +
          '；新增：' +
          (added.join('、') || '無'),
      );
    for (const a of assets) {
      const expected = await this.expectedHash(a);
      if (sha256(await stableRead(await confined(game.root, a.path))) !== expected)
        throw Error('素材內容不一致：' + a.path);
    }
    this.store.db
      .prepare('UPDATE projects SET root=?,root_key=? WHERE id=?')
      .run(game.root, key(game.root), id);
    return this.project(id);
  }
  preview(id: unknown) {
    const result = this.previewTail.then(() => this.previewOne(id));
    this.previewTail = result.catch(() => undefined);
    return result;
  }
  private async previewOne(id: unknown) {
    if (typeof id !== 'string') throw Error('素材 ID 無效');
    const asset = this.store.db
      .prepare('SELECT id,project_id AS projectId,path,hash,error FROM assets WHERE id=?')
      .get(id) as Asset | undefined;
    if (!asset || asset.error || !asset.hash) throw Error('素材沒有可用的原始基準');
    const path = await confined(
      await realpath(this.dataRoot),
      'projects/' + asset.projectId + '/originals/' + asset.id + '.png',
    );
    const bytes = await stableRead(path);
    if (sha256(bytes) !== asset.hash) throw Error('原始備份損壞，禁止使用');
    return decodePng(
      this.decode(asset.projectId, asset.path, bytes),
      pngPath(basename(asset.path)),
    );
  }
}
