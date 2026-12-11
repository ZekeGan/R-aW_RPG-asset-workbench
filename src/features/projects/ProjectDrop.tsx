import { t } from '../../i18n';
import { api } from '../../shared/tauri-bridge';
import React, { useEffect, useEffectEvent, useRef, useState } from 'react';
import type { DropCheck, ProjectDraft } from '../../shared/contracts';
import { Icon, value } from '../../shared/ui';
import layout from '../../styles/layout.module.css';

type Shown = DropCheck | { kind: 'checking' } | { kind: 'busy' };

/**
 * Dropping a game folder on the project list or the create page (DESIGN, flow 7). While the
 * drag is over the window the folder is checked, so the overlay says what letting go will do.
 * A game becomes the creation candidate (the confirmation screen); a game that already has a
 * project opens it; anything else only explains why nothing happens.
 */
export function ProjectDrop({
  enabled,
  blocked,
  chosen,
  open,
  failed,
}: {
  /** Listen at all (project list or create page). */
  enabled: boolean;
  /** Busy or storage locked: the overlay says so and a drop does nothing. */
  blocked: boolean;
  chosen: (draft: ProjectDraft) => void;
  open: (id: string) => void;
  failed: (error: unknown) => void;
}) {
  const [shown, setShown] = useState<Shown | null>(null);
  // Leaving the pages that listen hides the overlay.
  if (!enabled && shown) setShown(null);
  const state = useRef({ key: '', result: null as DropCheck | null, hide: 0, slow: 0 });
  // The listeners outlive renders; they call the latest callbacks.
  const onOpen = useEffectEvent(open);
  const onChosen = useEffectEvent(chosen);
  const onFailed = useEffectEvent(failed);
  useEffect(() => {
    if (!enabled) return;
    const s = state.current;
    const filesOf = (e: DragEvent) => [...(e.dataTransfer?.files ?? [])];
    const over = (e: DragEvent) => {
      e.preventDefault();
      clearTimeout(s.hide);
      if (blocked) return setShown({ kind: 'busy' });
      const files = filesOf(e);
      const key = files.map((f) => f.name).join('\n');
      if (key === s.key) return;
      s.key = key;
      s.result = null;
      // Detection is usually instant; only a slow location shows "checking".
      clearTimeout(s.slow);
      s.slow = window.setTimeout(
        () => s.key === key && !s.result && setShown({ kind: 'checking' }),
        300,
      );
      void api.catalog.checkDrop(files).then((r) => {
        if (s.key !== key) return;
        const result: DropCheck = r.ok ? r.value : { kind: 'unreadable', error: r.error };
        s.result = result;
        setShown(result);
      });
    };
    const reset = () => {
      clearTimeout(s.slow);
      s.key = '';
      s.result = null;
      setShown(null);
    };
    // Moving between elements sends leave + over; only a leave with no over after it hides.
    const leave = () => {
      clearTimeout(s.hide);
      s.hide = window.setTimeout(reset, 80);
    };
    const drop = (e: DragEvent) => {
      e.preventDefault();
      const result = s.result;
      const files = filesOf(e);
      reset();
      if (blocked || !result) return;
      if (result.kind === 'existing') onOpen(result.id);
      else if (result.kind === 'game') {
        void api.catalog
          .chooseDropped(files)
          .then((r) => onChosen(value(r)))
          .catch((err) => onFailed(err));
      }
    };
    document.addEventListener('dragover', over);
    document.addEventListener('dragleave', leave);
    document.addEventListener('drop', drop);
    return () => {
      document.removeEventListener('dragover', over);
      document.removeEventListener('dragleave', leave);
      document.removeEventListener('drop', drop);
      clearTimeout(s.hide);
      clearTimeout(s.slow);
    };
  }, [enabled, blocked]);
  if (!shown) return null;
  const [tone, icon, title, detail, path] = describe(shown);
  return (
    <div className={layout.dropOverlay} data-tone={tone} role="status" aria-live="polite">
      <div className={layout.dropCard}>
        <Icon name={icon} size={40} />
        <strong>{title}</strong>
        {detail && <span>{detail}</span>}
        {path && <small>{path}</small>}
      </div>
    </div>
  );
}

function describe(
  shown: Shown,
): ['ok' | 'warn' | 'off', 'folder' | 'alert' | 'image' | 'search', string, string, string] {
  switch (shown.kind) {
    case 'game':
      return [
        'ok',
        'folder',
        t('放開以建立專案'),
        `${shown.name} · RPG Maker ${shown.engine}`,
        shown.root,
      ];
    case 'existing':
      return ['ok', 'folder', t('放開以開啟專案'), shown.name, ''];
    case 'trashed':
      return [
        'warn',
        'alert',
        t('這個遊戲在最近刪除裡'),
        t('請先在首頁還原「{0}」或永久刪除', [shown.name]),
        '',
      ];
    case 'notGame':
      return [
        'warn',
        'alert',
        t('這不是 RPG Maker 遊戲資料夾'),
        t('請拖入含有 Game.exe 或 index.html 的遊戲資料夾'),
        '',
      ];
    case 'images':
      return ['warn', 'image', t('圖片要先開啟專案'), t('開啟專案後，再拖到素材上'), ''];
    case 'many':
      return ['warn', 'alert', t('一次只能拖入一個遊戲'), '', ''];
    case 'unreadable':
      return ['warn', 'alert', t('無法讀取這個位置'), shown.error, ''];
    case 'busy':
      return ['off', 'alert', t('目前無法建立專案'), t('請等目前的操作完成'), ''];
    case 'checking':
      return ['ok', 'search', t('正在辨識…'), '', ''];
  }
}
