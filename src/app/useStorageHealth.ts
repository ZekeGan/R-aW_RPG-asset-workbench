import { api } from '../shared/tauri-bridge';
import { useEffect, useState } from 'react';

export interface StorageHealth {
  /** A failed save locks every change until the check passes again. */
  blocked: boolean;
  error: string | null;
}

/** Polls the tool's storage health every 1.5 s. The setter takes the result of a manual retry. */
export function useStorageHealth() {
  const [storage, setStorage] = useState<StorageHealth>({ blocked: false, error: null });
  useEffect(() => {
    let alive = true;
    const check = () =>
      void api.manager
        .storage()
        .then((r) => {
          if (alive && r.ok) setStorage(r.value);
        })
        .catch(() => {});
    check();
    const timer = setInterval(check, 1500);
    return () => {
      alive = false;
      clearInterval(timer);
    };
  }, []);
  return [storage, setStorage] as const;
}
