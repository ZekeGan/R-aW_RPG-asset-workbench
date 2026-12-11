import { t } from './i18n';
import React, { useEffect, useState } from 'react';
import { Icon } from './ui';
import { version as appVersion } from '../package.json';
import l from './layout.module.css';
/**
 * The frameless window's title bar. Empty space and plain text drag the window and a double
 * click maximizes it (`data-tauri-drag-region`); buttons and inputs inside do not drag. The
 * window controls stay usable while the app is busy.
 */
export function TitleBar({ children }: { children?: React.ReactNode }) {
  const [maximized, setMaximized] = useState(false);
  useEffect(() => {
    if (!window.shell) return;
    let off: (() => void) | undefined,
      alive = true;
    const check = () => void window.shell.isMaximized().then((m) => alive && setMaximized(m));
    check();
    void window.shell.onResized(check).then((f) => {
      if (alive) off = f;
      else f();
    });
    return () => {
      alive = false;
      off?.();
    };
  }, []);
  return (
    <header className={l.titleBar} data-tauri-drag-region>
      <div className={l.brand} data-tauri-drag-region title="RPG Asset Workbench">
        <img
          src={new URL('../resources/icon.png', import.meta.url).href}
          width="22"
          height="22"
          alt=""
          data-tauri-drag-region
        />
        <strong data-tauri-drag-region>R-aW</strong>
        <small data-tauri-drag-region>{appVersion}</small>
      </div>
      {children}
      <div className={l.dragFill} data-tauri-drag-region />
      <div className={l.windowControls}>
        <button aria-label={t('最小化')} onClick={() => void window.shell?.minimize()}>
          <Icon name="minimize" />
        </button>
        <button
          aria-label={maximized ? t('還原視窗') : t('最大化')}
          onClick={() => void window.shell?.toggleMaximize()}
        >
          <Icon name={maximized ? 'restore' : 'maximize'} />
        </button>
        <button
          className={l.closeWindow}
          aria-label={t('關閉')}
          onClick={() => void window.shell?.close()}
        >
          <Icon name="close" />
        </button>
      </div>
    </header>
  );
}
