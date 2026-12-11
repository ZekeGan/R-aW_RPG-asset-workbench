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
  const key = previewKey(asset.id, version);
  const ref = useRef<HTMLDivElement>(null);
  // What shows for this image: a thumbnail seen before shows at once, without waiting to scroll
  // into view. Another image (or a changed asset error) starts over.
  const showing = `${key}\n${asset.error ?? ''}`;
  const fresh = () => ({ showing, src: peekPreview(key) ?? '', error: '' });
  const [shown, setShown] = useState(fresh);
  if (shown.showing !== showing) setShown(fresh());
  const { src, error } = shown;
  useEffect(() => {
    let alive = true;
    let started = false;
    if (peekPreview(key) !== undefined) return;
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
            if (!alive) return;
            setShown((s) => (r.ok ? { ...s, src: r.url } : { ...s, error: r.error }));
          })
          .catch((e) => {
            if (alive) setShown((s) => ({ ...s, error: t(String(e)) }));
          });
      },
      { rootMargin: '100px' },
    );
    if (ref.current) observer.observe(ref.current);
    return () => {
      alive = false;
      observer.disconnect();
    };
  }, [key, asset.id, asset.error, version]);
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
