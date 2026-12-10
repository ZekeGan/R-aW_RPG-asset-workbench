/**
 * Runtime guards for IPC arguments. The renderer is untrusted, so every handler declares the
 * exact shape it accepts; these double as the type each argument has inside the handler.
 */
export type Check<T> = (value: unknown) => value is T;

export const str: Check<string> = (v): v is string => typeof v === 'string';
export const bool: Check<boolean> = (v): v is boolean => typeof v === 'boolean';
export const isTrue: Check<true> = (v): v is true => v === true;
export const strOrNull: Check<string | null> = (v): v is string | null =>
  v === null || typeof v === 'string';
export const strArray: Check<string[]> = (v): v is string[] =>
  Array.isArray(v) && v.every((x) => typeof x === 'string');
export const optional =
  <T>(check: Check<T>): Check<T | undefined> =>
  (v): v is T | undefined =>
    v === undefined || check(v);
export const oneOf =
  <const T extends readonly unknown[]>(...values: T): Check<T[number]> =>
  (v): v is T[number] =>
    values.includes(v);

/** Exactly one non-empty path (the detail page accepts a single dropped image). */
export const singlePath: Check<[string]> = (v): v is [string] =>
  Array.isArray(v) && v.length === 1 && typeof v[0] === 'string' && !!v[0];

export type CoverChoice =
  | { kind: 'keep' }
  | { kind: 'reset' }
  | { kind: 'asset'; id: string }
  | { kind: 'import'; token: string };
export const coverChoice: Check<CoverChoice> = (v): v is CoverChoice => {
  if (!v || typeof v !== 'object' || !('kind' in v)) return false;
  const c = v as Record<string, unknown>;
  if (c.kind === 'keep' || c.kind === 'reset') return true;
  if (c.kind === 'asset') return typeof c.id === 'string';
  if (c.kind === 'import') return typeof c.token === 'string';
  return false;
};

export interface BatchPair {
  token: string;
  assetId: string;
  accepted: boolean;
}
export const batchPairs: Check<BatchPair[]> = (v): v is BatchPair[] =>
  Array.isArray(v) &&
  v.every(
    (i) =>
      !!i &&
      typeof i === 'object' &&
      typeof i.token === 'string' &&
      typeof i.assetId === 'string' &&
      typeof i.accepted === 'boolean',
  );

export type Checks<A extends unknown[]> = { [K in keyof A]: Check<A[K]> };

export function checkArgs<A extends unknown[]>(
  args: unknown[],
  checks: Checks<A>,
  error: string,
): asserts args is A {
  if ((checks as Check<unknown>[]).some((check, i) => !check(args[i]))) throw Error(error);
}
