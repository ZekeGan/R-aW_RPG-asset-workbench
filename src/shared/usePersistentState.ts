import { useEffect, useState } from 'react';

/** How a value is read from and written to localStorage. Define it once at module level. */
export interface Setting<T> {
  /** `saved` is null when nothing is stored yet (or storage cannot be read). */
  parse: (saved: string | null) => T;
  format: (value: T) => string;
}

function load(key: string) {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

function save(key: string, value: string) {
  try {
    localStorage.setItem(key, value);
  } catch {}
}

/** useState that remembers its value in localStorage between runs. Storage errors are ignored. */
export function usePersistentState<T>(key: string, setting: Setting<T>) {
  const [value, setValue] = useState(() => setting.parse(load(key)));
  useEffect(() => {
    save(key, setting.format(value));
  }, [key, setting, value]);
  return [value, setValue] as const;
}
