import { app, BrowserWindow, dialog, Menu } from 'electron';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { t } from '../shared/i18n';
import { Services } from './services';
import { registerIpc } from './ipc/handlers';
import { confirmLarge } from './ipc/dialogs';

let win: BrowserWindow | null = null;
let services: Services | undefined;

function createWindow() {
  Menu.setApplicationMenu(null);
  const window = new BrowserWindow({
    title: 'R-aW — RPG Asset Workbench',
    icon: join(app.getAppPath(), 'resources', 'icon.png'),
    width: 1120,
    height: 780,
    minWidth: 760,
    minHeight: 600,
    backgroundColor: '#1b1d21',
    webPreferences: {
      preload: join(__dirname, '../preload/index.js'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
    },
  });
  const allowedUrl = new URL(
    process.env.ELECTRON_RENDERER_URL ||
      pathToFileURL(join(__dirname, '../renderer/index.html')).href,
  ).href;
  window.webContents.setWindowOpenHandler(() => ({ action: 'deny' }));
  window.webContents.on('will-navigate', (event, url) => {
    if (url !== allowedUrl) event.preventDefault();
  });
  window.webContents.session.setPermissionRequestHandler((_web, _permission, callback) =>
    callback(false),
  );
  return { window, allowedUrl };
}

/** Closing never interrupts a write; a storage failure must be retried or discarded first. */
function guardClose(window: BrowserWindow, s: Services, discardDrafts: () => void) {
  let discardAndClose = false,
    closeDialog = false;
  window.on('close', (event) => {
    if (s.scanning) {
      event.preventDefault();
      s.cancelScan();
    } else if (s.taskBusy) {
      event.preventDefault();
      void dialog.showMessageBox(window, {
        message: t('操作尚未完成，請等待保存或恢復結束再關閉。'),
      });
    } else if (!discardAndClose && s.writeGuard.status().blocked) {
      event.preventDefault();
      if (closeDialog) return;
      closeDialog = true;
      void dialog
        .showMessageBox(window, {
          type: 'warning',
          message: t('儲存失敗尚未解除'),
          detail: t(
            '重試儲存檢查，或放棄尚未保存的暫存輸入並關閉。未完成遊戲操作紀錄仍保留，關閉不代表已恢復。',
          ),
          buttons: [t('重試'), t('取消'), t('放棄未儲存變更並關閉')],
          defaultId: 0,
          cancelId: 1,
        })
        .then(async (r) => {
          if (r.response === 0) {
            try {
              await s.writeGuard.retry(s.store);
            } catch (e) {
              await dialog.showMessageBox(window, { type: 'error', message: t(String(e)) });
            }
          } else if (r.response === 2) {
            discardDrafts();
            discardAndClose = true;
            window.close();
          }
        })
        .finally(() => {
          closeDialog = false;
        });
    }
  });
}

// The data folder keeps the original package name so renaming the package (now
// R-aW-rpg-asset-workbench) never orphans existing projects. The Tauri shell uses the same folder.
app.setPath('userData', join(app.getPath('appData'), 'rpg-image-tool-poc'));
if (!app.requestSingleInstanceLock()) app.quit();
else
  app.whenReady().then(() => {
    const { window, allowedUrl } = createWindow();
    win = window;
    services = new Services(app.getPath('userData'), (bytes, name) =>
      confirmLarge(window, bytes, name),
    );
    const { discardDrafts } = registerIpc(window, allowedUrl, services);
    guardClose(window, services, discardDrafts);
    window.loadURL(allowedUrl);
  });
app.on('second-instance', () => {
  win?.show();
  win?.focus();
});
app.on('window-all-closed', () => app.quit());
app.on('will-quit', () => services?.close());
