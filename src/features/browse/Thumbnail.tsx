import { t } from '../../i18n';
import { api } from '../../shared/tauri-bridge';
import React, { useEffect, useRef, useState } from 'react';
import type { Asset } from '../../shared/contracts';
import { Icon } from '../../shared/ui';
import {
  cachedPreview,
  peekPreview,
  previewKey,
  type PreviewResult,
} from '../../shared/preview-cache';
import common from '../../styles/common.module.css';
export function Thumbnail({
  asset,
  version = null,
  onOpen,
  className = '',
}: {
  asset: Asset;
  version?: string | null;
  onOpen?: () => void;
  /** Extra class for the image box, to size it for where it is shown. */
  className?: string;
}) {
  const key = previewKey(asset.id, version),
    ref = useRef<HTMLDivElement>(null),
    // A thumbnail seen before shows at once, without waiting to scroll into view.
    [src, setSrc] = useState(() => peekPreview(key) ?? ''),
    [error, setError] = useState('');
  useEffect(() => {
    let alive = true,
      started = false;
    const cached = peekPreview(key);
    setSrc(cached ?? '');
    setError('');
    if (cached !== undefined) return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (!entries.some((e) => e.isIntersecting) || started || asset.error) return;
        started = true;
        void cachedPreview(key, () =>
          api.versions
            .preview(asset.id, version)
            .then((r): PreviewResult => (r.ok ? { ok: true, url: r.value.dataUrl } : r)),
        )
          .then((r) => {
            if (alive) {
              if (r.ok) setSrc(r.url);
              else setError(r.error);
            }
          })
          .catch((e) => {
            if (alive) setError(t(String(e)));
          });
      },
      { rootMargin: '100px' },
    );
    if (ref.current) observer.observe(ref.current);
    return () => {
      alive = false;
      observer.disconnect();
    };
  }, [key, asset.error]);
  const content = (
    <div ref={ref} className={`${common.image} ${className}`}>
      {src ? (
        <img src={src} alt={asset.path} />
      ) : (
        <span>{asset.error ? t('無法預覽') : error || <Icon name="image" />}</span>
      )}
    </div>
  );
  return onOpen ? (
    <button
      className={common.thumbnailButton}
      disabled={!!asset.error || !src}
      onClick={onOpen}
      aria-label={t('放大圖片 ') + asset.path}
    >
      {content}
    </button>
  ) : (
    content
  );
}
