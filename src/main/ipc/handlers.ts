import { ipcMain, type BrowserWindow } from 'electron';
import { basename } from 'node:path';
import { randomUUID } from 'node:crypto';
import { t, isLocale, setLocale } from '../../shared/i18n';
import type { Result } from '../../shared/contracts';
import { pngPath } from '../infra/codec';
import { decodePng } from '../infra/png';
import { stableRead } from '../infra/fs';
import { conversionNote, upload } from '../infra/upload';
import { ProjectDrafts } from '../core/project-drafts';
import type { Services } from '../services';
import { confirmLarge, pickImage, pickFolder, askExportConflicts } from './dialogs';
import {
  checkArgs,
  str,
  bool,
  isTrue,
  strOrNull,
  strArray,
  optional,
  oneOf,
  singlePath,
  coverChoice,
  batchPairs,
  type Checks,
} from './validate';

interface Spec<A extends unknown[]> {
  /** State-changing: serialized, blocked while storage is failing, failures recorded. */
  mutation?: boolean;
  args?: Checks<A>;
  /** Message when arguments fail validation. */
  invalid?: string;
}

const BUSY = '另有操作正在執行，請稍候';
const message = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** Register every renderer-facing channel. Returns hooks the window lifecycle needs. */
export function registerIpc(win: BrowserWindow, allowedUrl: string, s: Services) {
  const projectDrafts = new ProjectDrafts();
  const drafts = new Map<
    string,
    { assetId: string; bytes: Buffer; name: string; largeAccepted: boolean }
  >();
  const coverDrafts = new Map<string, { projectId: string; bytes: Buffer }>();

  function handle<A extends unknown[], T>(
    channel: string,
    spec: Spec<A>,
    fn: (...args: A) => T | Promise<T>,
  ) {
    ipcMain.handle(channel, async (event, ...args): Promise<Result<T>> => {
      if (
        event.sender !== win.webContents ||
        event.senderFrame !== win.webContents.mainFrame ||
        event.senderFrame.url !== allowedUrl
      )
        return { ok: false, error: t('拒絕未授權的操作來源') };
      const { mutation = false } = spec;
      if (mutation && s.taskBusy) return { ok: false, error: t(BUSY) };
      if (mutation) {
        try {
          s.writeGuard.assertWritable();
        } catch (e) {
          return { ok: false, error: t(message(e)) };
        }
        s.taskBusy = true;
      }
      try {
        if (spec.args) checkArgs<A>(args, spec.args, spec.invalid ?? '參數無效');
        return { ok: true, value: await fn(...(args as A)) };
      } catch (e) {
        if (mutation) s.writeGuard.record(e);
        return { ok: false, error: e instanceof Error ? t(e.message) : t('操作失敗') };
      } finally {
        if (mutation) s.taskBusy = false;
      }
    });
  }

  /** Read a chosen replacement image, confirm large sizes, and stage it as a draft. */
  async function stageReplacement(assetId: string, path: string) {
    // JPG and WebP become PNG here; everything after sees an ordinary PNG.
    const { png: bytes, name, convertedFrom } = await upload(await stableRead(path), basename(path));
    const largeAccepted = await confirmLarge(win, bytes, name);
    const checked = await s.versions.check(assetId, bytes, name, largeAccepted),
      token = randomUUID();
    if (convertedFrom) checked.differences.unshift(conversionNote(convertedFrom));
    drafts.clear();
    drafts.set(token, { assetId, bytes, name, largeAccepted });
    return { token, ...checked };
  }

  const projectId = { args: [str] as Checks<[string]>, invalid: '專案 ID 無效' };

  // ---- catalog ----
  handle('catalog:projects', {}, () => s.catalog.list());
  handle('catalog:availability', projectId, (id) => s.catalog.availability(id));
  handle('catalog:assets', {}, (id) => s.catalog.assets(id));
  handle('catalog:preview', {}, (id) => s.catalog.preview(id));
  handle('catalog:progress', {}, () => ({ ...s.catalog.progress }));
  handle('catalog:cancel', {}, () => s.catalog.cancel());
  handle('catalog:scan-plan', { mutation: true, ...projectId }, (id) => {
    s.operations.assertEditable(id);
    return s.catalog.scanPlan(id);
  });
  handle('catalog:scan-commit', { mutation: true, args: [str, str] }, (id, token) => {
    s.operations.assertEditable(id);
    return s.catalog.scanCommit(id, token);
  });
  handle('catalog:choose', { mutation: true }, async () => {
    projectDrafts.clear();
    const folder = await pickFolder(win);
    return folder ? projectDrafts.choose(folder) : null;
  });
  handle(
    'catalog:create',
    { mutation: true, args: [str, str, bool], invalid: '建立專案參數不合法' },
    async (token, name, confirmed) => {
      if (!confirmed) throw Error('請先確認未修改來源');
      const root = await projectDrafts.consume(token);
      return s.catalog.create(root, name, confirmed);
    },
  );

  // ---- versions ----
  handle('version:state', {}, (id) => s.versions.state(id));
  handle(
    'version:drop',
    { mutation: true, args: [str, singlePath], invalid: '詳細頁只接受一張圖片' },
    (id, [path]) => {
      s.assertEditableAsset(id);
      return stageReplacement(id, path);
    },
  );
  handle(
    'version:choose',
    { mutation: true, args: [str], invalid: '素材 ID 無效' },
    async (id) => {
      s.versions.asset(id);
      const path = await pickImage(win);
      return path ? stageReplacement(id, path) : null;
    },
  );
  handle('version:commit', { mutation: true, args: [str, bool] }, async (token, accepted) => {
    const draft = drafts.get(token);
    if (!draft) throw Error('匯入預覽已過期，請重新選圖');
    s.assertEditableAsset(draft.assetId);
    const result = await s.versions.importBatch([{ ...draft, accepted }]);
    drafts.delete(token);
    return result[0];
  });
  handle('version:discard', {}, (token) => {
    if (typeof token === 'string') drafts.delete(token);
  });
  handle('version:preview', { args: [str, strOrNull] }, (id, version) =>
    s.versions.preview(id, version),
  );
  handle('version:select', { mutation: true, args: [str, strOrNull] }, (id, version) => {
    s.assertEditableAsset(id);
    return s.versions.select(id, version);
  });
  handle(
    'version:remove',
    { mutation: true, args: [str, str, optional(bool)] },
    (id, version, cancelActive) => {
      s.assertEditableAsset(id);
      return s.versions.remove(id, version, cancelActive ?? false);
    },
  );
  handle(
    'version:export',
    { mutation: true, args: [strArray, oneOf('original', 'active')], invalid: '匯出參數無效' },
    async (ids, source) => {
      const folder = await pickFolder(win, { create: true });
      if (!folder) return null;
      const exporter = s.exporter(),
        plan = await exporter.prepare(ids, source, folder);
      return exporter.run(plan, await askExportConflicts(win, plan.conflicts));
    },
  );

  // ---- game operations ----
  handle('operation:list', projectId, (id) => s.operations.list(id));
  handle(
    'operation:execute',
    {
      mutation: true,
      args: [str, oneOf('apply', 'restore'), strArray, isTrue],
      invalid: '請確認操作清單',
    },
    (id, kind, selected, _confirmed) => s.operations.execute(id, kind, selected),
  );
  handle(
    'operation:recover',
    { mutation: true, args: [str, str, isTrue], invalid: '請確認恢復' },
    (id, operationId, _confirmed) => s.operations.recover(id, operationId),
  );

  // ---- project manager ----
  handle('manager:locale', {}, (locale) => {
    if (!isLocale(locale)) throw Error('Invalid locale');
    if (s.taskBusy) throw Error(BUSY);
    setLocale(locale);
  });
  handle('manager:groups', projectId, (id) => s.groups.list(id));
  handle('manager:cover', projectId, (id) => s.projects.cover(id));
  handle('manager:cover-discard', { mutation: true }, () => {
    coverDrafts.clear();
  });
  handle('manager:cover-choose', { mutation: true }, async (id) => {
    if (typeof id !== 'string' || !s.catalog.list().some((p) => p.id === id))
      throw Error('專案不存在');
    s.operations.assertEditable(id);
    const path = await pickImage(win);
    if (!path) return null;
    const { png: bytes, name } = await upload(await stableRead(path), basename(path));
    const preview = await decodePng(bytes, name);
    const token = randomUUID();
    coverDrafts.clear();
    coverDrafts.set(token, { projectId: id, bytes });
    return { token, preview };
  });
  handle(
    'manager:project-save',
    {
      mutation: true,
      args: [str, str, (v): v is object => !!v && typeof v === 'object' && 'kind' in v],
    },
    async (id, name, choice) => {
      if (!coverChoice(choice)) throw Error('封面參數無效');
      let bytes: Buffer | null | undefined;
      if (choice.kind === 'asset') {
        if (s.versions.asset(choice.id).projectId !== id) throw Error('素材不屬於此專案');
        bytes = await s.versions.bytes(choice.id, null);
      } else if (choice.kind === 'import') {
        const draft = coverDrafts.get(choice.token);
        if (!draft || draft.projectId !== id) throw Error('封面預覽已過期，請重新選圖');
        bytes = draft.bytes;
      } else if (choice.kind === 'reset') bytes = null;
      const saved = await s.projects.save(id, name, bytes);
      coverDrafts.clear();
      return saved;
    },
  );
  handle(
    'manager:project-delete',
    { mutation: true, args: [str, bool, bool], invalid: '刪除參數無效' },
    async (id, confirmed, abandonRecovery) => {
      await s.projects.remove(id, confirmed, abandonRecovery);
      drafts.clear();
      coverDrafts.clear();
      s.batch.clear();
    },
  );
  handle('manager:group-create', { mutation: true, args: [str, str] }, (id, name) => {
    s.operations.assertEditable(id);
    return s.groups.create(id, name);
  });
  handle(
    'manager:group-rename',
    { mutation: true, args: [str, str, str] },
    (project, id, name) => {
      s.operations.assertEditable(project);
      return s.groups.rename(project, id, name);
    },
  );
  handle(
    'manager:group-change',
    { mutation: true, args: [str, str, oneOf('add', 'remove', 'delete'), strArray] },
    (project, id, action, ids) => {
      s.operations.assertEditable(project);
      return s.groups.change(project, id, action, ids);
    },
  );
  handle('manager:states', projectId, (id) =>
    Object.fromEntries(
      s.catalog
        .assets(id)
        .filter((a) => !a.error)
        .map((a) => [a.id, s.versions.state(a.id)]),
    ),
  );
  handle('manager:batch-choose', { mutation: true, ...projectId }, async (id) => {
    s.operations.assertEditable(id);
    const folder = await pickFolder(win, {
      title: t('選擇匯入資料夾（內含 img 相對路徑可自動配對）'),
    });
    return folder ? s.batch.choose(id, folder) : null;
  });
  handle(
    'manager:batch-drop',
    { mutation: true, args: [str, strArray], invalid: '拖放參數無效' },
    (id, paths) => {
      s.operations.assertEditable(id);
      return s.batch.chooseFiles(id, paths);
    },
  );
  handle('manager:batch-inspect', { mutation: true, args: [str, str] }, (token, id) =>
    s.batch.inspect(token, id),
  );
  handle('manager:batch-preview', { args: [str, bool] }, (token, full) =>
    s.batch.preview(token, full),
  );
  handle('manager:batch-commit', { mutation: true, args: [str, batchPairs] }, (id, items) => {
    s.operations.assertEditable(id);
    return s.batch.commit(id, items);
  });
  handle('manager:batch-discard', { mutation: true }, () => s.batch.clear());
  handle('manager:relink', { mutation: true, ...projectId }, async (id) => {
    s.operations.assertEditable(id);
    const folder = await pickFolder(win);
    return folder ? s.catalog.relink(id, folder) : null;
  });
  handle('manager:full-preview', { args: [str, strOrNull] }, async (id, version) => {
    const bytes = await s.versions.bytes(id, version),
      p = await decodePng(bytes, pngPath(basename(s.versions.asset(id).path)), version !== null);
    return { ...p, dataUrl: 'data:image/png;base64,' + bytes.toString('base64') };
  });
  handle('manager:storage', {}, () => s.writeGuard.status());
  handle('manager:retry', {}, async () => {
    if (s.taskBusy) throw Error('請等候目前操作結束');
    s.taskBusy = true;
    try {
      return await s.writeGuard.retry(s.store);
    } finally {
      s.taskBusy = false;
    }
  });

  return {
    /** Drop unsaved import drafts (used when closing with a storage failure). */
    discardDrafts() {
      drafts.clear();
      s.batch.clear();
    },
  };
}
