import { t } from '../i18n';
import { api } from './tauri-bridge';
import React, { useEffect, useEffectEvent, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import type { Preview, Result } from './contracts';
import { cachedPreview, peekPreview, previewKey, type PreviewResult } from './preview-cache';
import common from '../styles/common.module.css';
import layout from '../styles/layout.module.css';
export function value<T>(r: Result<T>): T {
  if (!r.ok) throw Error(r.error);
  return r.value;
}
export function Modal({
  title,
  close,
  busy = false,
  children,
  wide = false,
  full = false,
}: {
  title: string;
  close: () => void;
  busy?: boolean;
  children: React.ReactNode;
  wide?: boolean;
  full?: boolean;
}) {
  const ref = useRef<HTMLElement>(null);
  const onEscape = useEffectEvent(close);
  useEffect(() => {
    const previous = document.activeElement as HTMLElement | null;
    ref.current?.focus();
    const key = (e: KeyboardEvent) => {
      const dialogs = document.querySelectorAll('[role="dialog"]');
      if (dialogs[dialogs.length - 1] !== ref.current) return;
      if (e.key === 'Escape') {
        e.preventDefault();
        e.stopImmediatePropagation();
        if (!busy) onEscape();
      }
      if (e.key === 'Tab') {
        const nodes = Array.from(
          ref.current?.querySelectorAll<HTMLElement>(
            'button:not(:disabled),input:not(:disabled),select:not(:disabled),[tabindex="0"]',
          ) ?? [],
        );
        if (!nodes.length) {
          e.preventDefault();
          return;
        }
        const first = nodes[0];
        const last = nodes[nodes.length - 1];
        if (
          e.shiftKey &&
          (document.activeElement === first || document.activeElement === ref.current)
        ) {
          e.preventDefault();
          last.focus();
        } else if (!e.shiftKey && document.activeElement === last) {
          e.preventDefault();
          first.focus();
        }
      }
    };
    document.addEventListener('keydown', key, true);
    return () => {
      document.removeEventListener('keydown', key, true);
      previous?.focus();
    };
  }, [busy]);
  return createPortal(
    <div className={`${common.app} ${common.overlay} ${full ? common.fullOverlay : ''}`}>
      <section
        ref={ref}
        tabIndex={-1}
        className={`${common.modal} ${wide ? common.wide : ''} ${full ? common.fullModal : ''}`}
        role="dialog"
        aria-modal="true"
        aria-label={title}
      >
        <div className={common.modalHeading}>
          <h2>{title}</h2>
          <button disabled={busy} aria-label={t('關閉彈窗')} onClick={close}>
            <Icon name="close" />
          </button>
        </div>
        {children}
      </section>
    </div>,
    document.body,
  );
}
export function ImageViewer({ preview, close }: { preview: Preview; close: () => void }) {
  const box = useRef<HTMLDivElement>(null);
  const drag = useRef<{ x: number; y: number; left: number; top: number } | null>(null);
  const [scale, setScale] = useState<number | null>(null);
  const fitting = useRef(true);
  const fit = () => {
    const b = box.current;
    if (b) {
      setScale(
        Math.max(
          0.01,
          Math.min((b.clientWidth - 32) / preview.width, (b.clientHeight - 32) / preview.height),
        ),
      );
    }
  };
  const fitToBox = useEffectEvent(fit);
  // Fit a new image, and keep fitting while the window resizes until the user zooms.
  useEffect(() => {
    fitToBox();
    const observer = new ResizeObserver(() => {
      if (fitting.current) fitToBox();
    });
    if (box.current) observer.observe(box.current);
    return () => observer.disconnect();
  }, [preview]);
  const zoom = (fn: (z: number | null) => number) => {
    fitting.current = false;
    setScale(fn);
  };
  return (
    <Modal title={preview.name} close={close} full>
      <div className={common.viewerTools}>
        <button aria-label={t('縮小')} onClick={() => zoom((z) => Math.max(0.05, (z ?? 1) / 1.25))}>
          <Icon name="minus" />
        </button>
        <span>{Math.round((scale ?? 1) * 100)}%</span>
        <button aria-label={t('放大')} onClick={() => zoom((z) => Math.min(8, (z ?? 1) * 1.25))}>
          <Icon name="plus" />
        </button>
        <button onClick={() => zoom(() => 1)}>100%</button>
        <button
          onClick={() => {
            fitting.current = true;
            fit();
          }}
        >
          {t('適合畫面')}
        </button>
        <small>
          {preview.width} × {preview.height}
          {t('· 拖曳／滾輪縮放')}
        </small>
      </div>
      <div
        ref={box}
        className={common.viewer}
        onWheel={(e) =>
          zoom((z) => Math.min(8, Math.max(0.05, (z ?? 1) * (e.deltaY > 0 ? 0.9 : 1.1))))
        }
        onPointerDown={(e) => {
          if (e.button !== 0) return;
          const b = box.current!;
          drag.current = { x: e.clientX, y: e.clientY, left: b.scrollLeft, top: b.scrollTop };
          e.currentTarget.setPointerCapture(e.pointerId);
        }}
        onPointerMove={(e) => {
          if (drag.current) {
            box.current!.scrollLeft = drag.current.left - (e.clientX - drag.current.x);
            box.current!.scrollTop = drag.current.top - (e.clientY - drag.current.y);
          }
        }}
        onPointerUp={() => (drag.current = null)}
        onPointerCancel={() => (drag.current = null)}
      >
        <img
          draggable={false}
          src={preview.dataUrl}
          alt={preview.name}
          style={{
            width: preview.width * (scale ?? 1),
            height: preview.height * (scale ?? 1),
            maxWidth: 'none',
          }}
        />
      </div>
    </Modal>
  );
}
/** What the toast shows; `undo` makes the action reversible from the toast or with Ctrl+Z. */
export interface ToastState {
  text: string;
  undo?: () => Promise<void>;
}
export function Toast({ toast, close }: { toast: ToastState; close: () => void }) {
  const onTimeout = useEffectEvent(close);
  // Each new toast gets its own 8 s.
  useEffect(() => {
    const timer = setTimeout(() => onTimeout(), 8000);
    return () => clearTimeout(timer);
  }, [toast]);
  return (
    <div className={layout.toast} role="status">
      <span>{toast.text}</span>
      {toast.undo && (
        <button
          className={layout.toastUndo}
          onClick={() => {
            const undo = toast.undo!;
            close();
            void undo();
          }}
        >
          {t('復原')}
        </button>
      )}
      <button className={layout.toastClose} aria-label={t('關閉提示')} onClick={close}>
        <Icon name="close" />
      </button>
    </div>
  );
}
/** A button that opens a small list of actions; closes on choice, Escape or a click elsewhere. */
export function Menu({
  label,
  items,
  disabled = false,
}: {
  label: React.ReactNode;
  items: { label: string; run: () => void; disabled?: boolean }[];
  disabled?: boolean;
}) {
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const away = (e: MouseEvent) => {
      if (!ref.current?.contains(e.target as Node)) setOpen(false);
    };
    const key = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setOpen(false);
    };
    document.addEventListener('mousedown', away);
    document.addEventListener('keydown', key);
    return () => {
      document.removeEventListener('mousedown', away);
      document.removeEventListener('keydown', key);
    };
  }, [open]);
  return (
    <div className={layout.menu} ref={ref}>
      <button
        aria-haspopup="menu"
        aria-expanded={open}
        disabled={disabled}
        onClick={() => setOpen((o) => !o)}
      >
        {label}
      </button>
      {open && (
        <div className={layout.menuList} role="menu">
          {items.map((item) => (
            <button
              key={item.label}
              role="menuitem"
              disabled={item.disabled}
              onClick={() => {
                setOpen(false);
                item.run();
              }}
            >
              {item.label}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
/** One image of an asset (null version = the fixed original), loaded once through the cache. */
export function usePreview(assetId: string | null, version: string | null) {
  const key = assetId ? previewKey(assetId, version) : '';
  const cached = () => ({ key, src: key ? (peekPreview(key) ?? '') : '' });
  const [loaded, setLoaded] = useState(cached);
  // Another image: show what the cache has at once, not the previous image.
  if (loaded.key !== key) setLoaded(cached());
  useEffect(() => {
    if (!assetId) return;
    let alive = true;
    void cachedPreview(key, () =>
      api.versions
        .preview(assetId, version)
        .then((r): PreviewResult => (r.ok ? { ok: true, url: r.value.dataUrl } : r)),
    ).then((r) => {
      if (alive) setLoaded({ key, src: r.ok ? r.url : '' });
    });
    return () => {
      alive = false;
    };
  }, [key, assetId, version]);
  return loaded.src;
}
const iconPaths = {
  more: 'M5 12h.01 M12 12h.01 M19 12h.01',
  minimize: 'M5 12h14',
  maximize: 'M5 5h14v14H5z',
  restore: 'M8 8h11v11H8z M5 16V5h11',
  close: 'M6 6l12 12 M18 6L6 18',
  language: 'M3 5h12 M9 3v2 M12 5c-1 6-4 9-9 11 M5 8c1 3 3 5 6 7 M13 21l4-10 4 10 M15 17h4',
  image: 'M3 3h18v18H3z M3 17l6-6 4 4 3-3 5 5 M8 7h.01',
  folder: 'M3 6h7l2 2h9v12H3z',
  group: 'M4 7h10l3 3v9H4z M8 4h9l3 3v9',
  upload: 'M12 16V3 M7 8l5-5 5 5 M4 14v7h16v-7',
  download: 'M12 3v13 M7 11l5 5 5-5 M4 14v7h16v-7',
  home: 'M3 11l9-8 9 8 M6 9v12h12V9 M10 21v-7h4v7',
  check: 'M4 12l5 5L20 6',
  plus: 'M12 5v14 M5 12h14',
  minus: 'M5 12h14',
  search: 'M11 4a7 7 0 1 0 0 14a7 7 0 0 0 0-14 M16 16l5 5',
  alert: 'M12 3l10 18H2z M12 10v5 M12 18h.01',
  arrowLeft: 'M19 12H5 M11 6l-6 6 6 6',
  arrowRight: 'M5 12h14 M13 6l6 6-6 6',
  chevronLeft: 'M15 6l-6 6 6 6',
  chevronRight: 'M9 6l6 6-6 6',
  chevronDown: 'M6 9l6 6 6-6',
  filter: 'M4 5h16l-6 8v6l-4-2v-4z',
  settings:
    'M12 8a4 4 0 1 0 0 8a4 4 0 0 0 0-8 M12 2v3 M12 19v3 M2 12h3 M19 12h3 M5 5l2 2 M17 17l2 2 M5 19l2-2 M17 7l2-2',
  // Filled status marks.
  dot: 'M12 7a5 5 0 1 0 0 10a5 5 0 0 0 0-10',
  diamond: 'M12 5l7 7-7 7-7-7z',
};
export type IconName = keyof typeof iconPaths;
/** Line icons in one style (24 grid, 1.7 stroke, current text color); `dot` and `diamond` are filled. */
export function Icon({ name, size = 18 }: { name: IconName; size?: number }) {
  const filled = name === 'dot' || name === 'diamond';
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill={filled ? 'currentColor' : 'none'}
      stroke="currentColor"
      strokeWidth="1.7"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      style={{ flex: 'none' }}
    >
      <path d={iconPaths[name]} />
    </svg>
  );
}
