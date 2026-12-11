import { t } from '../../i18n';
import { api } from '../../shared/tauri-bridge';
import { useEffect, useState } from 'react';

export interface Availability {
  /** The game folder is where the project expects it; writing is allowed. */
  online: boolean;
  error: string | null;
}

const UNKNOWN: Availability = { online: false, error: null };

/**
 * Checks every 5 s whether the open project's game folder is reachable. A changed `root` (after
 * relinking) checks again at once. `reset` goes back to "checking…", as when another project opens.
 */
export function useGameAvailability(projectId: string | undefined, root: string | undefined) {
  const [availability, setAvailability] = useState<Availability>(UNKNOWN);
  useEffect(() => {
    if (!projectId) return;
    let alive = true;
    const check = () =>
      void api.catalog
        .availability(projectId)
        .then((r) => {
          if (alive && r.ok) setAvailability(r.value);
        })
        .catch(() => {
          if (alive) setAvailability({ online: false, error: t('無法檢查遊戲位置') });
        });
    check();
    const timer = setInterval(check, 5000);
    return () => {
      alive = false;
      clearInterval(timer);
    };
  }, [projectId, root]);
  return { availability, reset: () => setAvailability(UNKNOWN) };
}
