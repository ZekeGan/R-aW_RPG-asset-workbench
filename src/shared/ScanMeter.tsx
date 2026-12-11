import { t, getLocale } from '../i18n';
import { api } from './tauri-bridge';
import { useEffect, useState } from 'react';
import type { ScanProgress } from './contracts';
import layout from '../styles/layout.module.css';

/**
 * Scan progress, polled every 400 ms while `scanning` is true. `clear` forgets the last value
 * (the poll only ever sets it).
 */
export function useScanProgress(scanning: boolean) {
  const [progress, setProgress] = useState<ScanProgress | null>(null);
  useEffect(() => {
    if (!scanning) return;
    const timer = setInterval(() => {
      void api.catalog.progress().then((r) => {
        if (r.ok) setProgress(r.value);
      });
    }, 400);
    return () => clearInterval(timer);
  }, [scanning]);
  return { progress, clear: () => setProgress(null) };
}

/** A count in the interface language's digit grouping. */
const n = (x: number) => x.toLocaleString(getLocale());

/** Scan progress: a bar and "done / total"; numbers are tabular so nothing shifts. */
export function ScanMeter({ progress }: { progress: ScanProgress }) {
  const { processed, total, errors } = progress;
  return (
    <div className={layout.meter}>
      <div
        className={layout.meterTrack}
        role="progressbar"
        aria-label={t('掃描進度')}
        aria-valuemin={0}
        aria-valuemax={total || undefined}
        aria-valuenow={total ? processed : undefined}
      >
        <div
          className={layout.meterFill}
          data-indeterminate={total ? undefined : ''}
          style={total ? { width: `${Math.min(100, (processed / total) * 100)}%` } : undefined}
        />
      </div>
      <small>
        {total ? t('{0} / {1} 張', [n(processed), n(total)]) : t('正在列出圖片…')}
        {errors > 0 && ` · ${t('注意 {0} 張', [n(errors)])}`}
      </small>
    </div>
  );
}
