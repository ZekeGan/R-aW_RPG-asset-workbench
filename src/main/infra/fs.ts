import { createHash } from 'node:crypto';
import { lstat, realpath, readdir, open } from 'node:fs/promises';
import { join, relative, isAbsolute, sep } from 'node:path';
import { MAX_BYTES } from './png';

export const sha256 = (b: Buffer) => createHash('sha256').update(b).digest('hex');

/** True when `child` is `parent` itself or lies inside it. */
export function inside(parent: string, child: string) {
  const d = relative(parent, child);
  return !d || (!d.startsWith('..' + sep) && d !== '..' && !isAbsolute(d));
}

/** Two locations overlap when either one contains the other. */
export const overlaps = (a: string, b: string) => inside(a, b) || inside(b, a);

/** Resolve a relative path under `root`, refusing `..`, links and junctions on every segment. */
export async function confined(root: string, rel: string) {
  if (!rel || isAbsolute(rel) || rel.split(/[\\/]/).some((p) => p === '..' || p === ''))
    throw Error('不合法的相對路徑');
  let p = root;
  for (const part of rel.split(/[\\/]/)) {
    p = join(p, part);
    if ((await lstat(p)).isSymbolicLink()) throw Error('不讀取連結或接合點');
  }
  const resolved = await realpath(p),
    delta = relative(root, resolved);
  if (delta.startsWith('..' + sep) || delta === '..' || isAbsolute(delta))
    throw Error('路徑超出專案範圍');
  return resolved;
}

/** Bounded read that fails if the file changes while being read. */
export async function stableRead(path: string, max = MAX_BYTES) {
  const f = await open(path, 'r');
  try {
    const before = await f.stat();
    if (!before.isFile() || before.size > max) throw Error('檔案非一般檔案，或超過大小限制');
    const b = Buffer.alloc(before.size + 1);
    let n = 0;
    while (n < b.length) {
      const r = await f.read(b, n, b.length - n, n);
      if (!r.bytesRead) break;
      n += r.bytesRead;
    }
    const after = await f.stat();
    if (
      n !== before.size ||
      before.size !== after.size ||
      before.mtimeMs !== after.mtimeMs ||
      before.ctimeMs !== after.ctimeMs
    )
      throw Error('讀取期間檔案變更，請關閉其他修改程式');
    return b.subarray(0, n);
  } finally {
    await f.close();
  }
}

/**
 * Create a new file (never overwrite) and flush it to disk. `onCreated` runs once the file
 * exists, so callers can track it for cleanup without ever claiming a pre-existing file.
 */
export async function writeNew(path: string, bytes: Buffer | string, onCreated?: () => void) {
  const f = await open(path, 'wx');
  onCreated?.();
  try {
    await f.writeFile(bytes);
    await f.sync();
  } finally {
    await f.close();
  }
}

/** writeNew, then read back and compare hashes; throws `failure` on mismatch. */
export async function writeNewVerified(path: string, bytes: Buffer, failure: string) {
  await writeNew(path, bytes);
  if (sha256(await stableRead(path)) !== sha256(bytes)) throw Error(failure);
}

const IMAGE = /\.(png|rpgmvp|png_)$/i;
export const isGameImage = (path: string) => IMAGE.test(path);

/**
 * List game images under `img/` (relative, `/`-separated, sorted).
 * `onLink` decides what a link means: throw to refuse the tree, or return to skip it.
 */
export async function listGameImages(
  root: string,
  onLink: (path: string) => void = (path) => {
    throw Error('來源含連結：' + path);
  },
) {
  const paths: string[] = [];
  const visit = async (rel: string): Promise<void> => {
    for (const e of await readdir(await confined(root, rel), { withFileTypes: true })) {
      const path = rel + '/' + e.name;
      if (e.isSymbolicLink()) onLink(path);
      else if (e.isDirectory()) await visit(path);
      else if (e.isFile() && IMAGE.test(path)) paths.push(path);
    }
  };
  await visit('img');
  return paths.sort();
}
