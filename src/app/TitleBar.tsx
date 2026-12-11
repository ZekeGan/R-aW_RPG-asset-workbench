import { t } from '../i18n';
import { api } from '../shared/tauri-bridge';
import React, { useEffect, useState } from 'react';
import { Icon } from '../shared/ui';
import { version as appVersion } from '../../package.json';
import layout from '../styles/layout.module.css';
/**
 * The frameless window's title bar. Empty space and plain text drag the window and a double
 * click maximizes it (`data-tauri-drag-region`); buttons and inputs inside do not drag. The
 * logo returns to the project list. The window controls stay usable while the app is busy.
 */
export function TitleBar({
  home,
  homeDisabled = false,
  children,
}: {
  home?: () => void;
  homeDisabled?: boolean;
  children?: React.ReactNode;
}) {
  const [maximized, setMaximized] = useState(false);
  useEffect(() => {
    let off: (() => void) | undefined;
    let alive = true;
    const check = () =>
      void api.shell.isMaximized().then((m) => {
        if (!alive) return;
        setMaximized(m);
        // A maximized window drops the 1px outline drawn in global.css.
        document.documentElement.toggleAttribute('data-maximized', m);
      });
    check();
    void api.shell.onResized(check).then((f) => {
      if (alive) off = f;
      else f();
    });
    return () => {
      alive = false;
      off?.();
    };
  }, []);
  return (
    <header className={layout.titleBar} data-tauri-drag-region>
      <button
        className={layout.logo}
        title={t('回到專案首頁 · RPG Asset Workbench {0}', [appVersion])}
        aria-label={t('回到專案首頁')}
        disabled={!home || homeDisabled}
        onClick={home}
      >
        <img
          src={new URL('../../resources/icon.png', import.meta.url).href}
          width="22"
          height="22"
          alt=""
        />
      </button>
      {children}
      <div className={layout.dragFill} data-tauri-drag-region />
      <div className={layout.windowControls}>
        <button aria-label={t('最小化')} onClick={() => void api.shell.minimize()}>
          <Icon name="minimize" />
        </button>
        <button
          aria-label={maximized ? t('還原視窗') : t('最大化')}
          onClick={() => void api.shell.toggleMaximize()}
        >
          <Icon name={maximized ? 'restore' : 'maximize'} />
        </button>
        <button
          className={layout.closeWindow}
          aria-label={t('關閉')}
          onClick={() => void api.shell.close()}
        >
          <Icon name="close" />
        </button>
      </div>
    </header>
  );
}
