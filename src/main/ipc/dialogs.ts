import { dialog, type BrowserWindow } from 'electron';
import { t } from '../../shared/i18n';
import { imageSize, MAX_PIXELS } from '../infra/png';

const IMAGE_FILTER = () => [
  { name: t('圖片（PNG、JPG、WebP）'), extensions: ['png', 'jpg', 'jpeg', 'webp'] },
];

/** Ask before decoding an image above the regular pixel limit. Returns whether it was accepted. */
export async function confirmLarge(win: BrowserWindow, bytes: Buffer, name: string) {
  const size = imageSize(bytes);
  if (size.pixels <= MAX_PIXELS) return false;
  const answer = await dialog.showMessageBox(win, {
    type: 'warning',
    message: t('確認大圖處理'),
    detail: t(
      '{0}\n{1} × {2}\n大圖處理可能使用較多記憶體與時間，將逐張處理並保留原檔。是否繼續？',
      [name, size.width, size.height],
    ),
    buttons: [t('取消'), t('繼續處理大圖')],
    defaultId: 0,
    cancelId: 0,
  });
  if (answer.response !== 1) throw Error(t('已取消大圖處理'));
  return true;
}

/** Native picker for one image (PNG, JPG or WebP); null when cancelled. */
export async function pickImage(win: BrowserWindow) {
  const picked = await dialog.showOpenDialog(win, {
    properties: ['openFile'],
    filters: IMAGE_FILTER(),
  });
  return picked.canceled || !picked.filePaths[0] ? null : picked.filePaths[0];
}

/** Native folder picker; null when cancelled. */
export async function pickFolder(
  win: BrowserWindow,
  options: { create?: boolean; title?: string } = {},
) {
  const picked = await dialog.showOpenDialog(win, {
    properties: options.create ? ['openDirectory', 'createDirectory'] : ['openDirectory'],
    ...(options.title ? { title: options.title } : {}),
  });
  return picked.canceled || !picked.filePaths[0] ? null : picked.filePaths[0];
}

/** Ask how to treat existing files at the export destination. */
export async function askExportConflicts(win: BrowserWindow, conflicts: string[]) {
  if (!conflicts.length) return 'skip' as const;
  const answer = await dialog.showMessageBox(win, {
    type: 'warning',
    message: t('{0} 個同名檔案', [conflicts.length]),
    detail: conflicts.join('\n'),
    buttons: [t('取消'), t('略過同名'), t('覆蓋清單中的同名檔')],
    defaultId: 0,
    cancelId: 0,
  });
  return answer.response === 2 ? 'overwrite' : answer.response === 1 ? 'skip' : 'cancel';
}
