// Saved data samples (tests/compat/<version>/data) and the summary both implementations must produce from them.
// The Rust side builds the same summary in crates/raw-core/tests/compat.rs; expected.json is the shared answer.
import { createHash } from 'node:crypto';
import { readdir, readFile } from 'node:fs/promises';
import { join, relative } from 'node:path';
import { Store } from '../../src/main/infra/store';
import { Catalog } from '../../src/main/core/catalog';
import { Versions } from '../../src/main/core/versions';
import { Operations } from '../../src/main/core/operations';
import { Groups } from '../../src/main/core/groups';
import { Projects } from '../../src/main/core/projects';

export const sha256 = (b: Buffer) => createHash('sha256').update(b).digest('hex');

/** SHA-256 of every file under `dir`, except SQLite's transient WAL and shared-memory files. */
export async function digest(dir: string): Promise<Record<string, string>> {
  const out: Record<string, string> = {};
  const walk = async (d: string) => {
    for (const e of await readdir(d, { withFileTypes: true })) {
      const p = join(d, e.name);
      if (e.isDirectory()) await walk(p);
      else if (!/\.sqlite-(wal|shm)$/.test(e.name))
        out[relative(dir, p).replaceAll('\\', '/')] = sha256(await readFile(p));
    }
  };
  await walk(dir);
  return Object.fromEntries(Object.entries(out).sort(([a], [b]) => a.localeCompare(b)));
}

/** Everything a user would see of their data, read through the services (never the raw tables). */
export async function summarize(data: string) {
  const store = new Store(join(data, 'catalog.sqlite'));
  try {
    const catalog = new Catalog(store, data),
      versions = new Versions(store, catalog, data),
      operations = new Operations(store, catalog, versions, data),
      groups = new Groups(store, catalog),
      projects = new Projects(store, catalog, versions, operations, data);
    const byId = <T extends { id: string }>(list: T[]) =>
      [...list].sort((a, b) => a.id.localeCompare(b.id));
    const summary = [];
    for (const p of byId(catalog.list())) {
      const codec = store.db
        .prepare('SELECT encryption_key AS key FROM project_codecs WHERE project_id=?')
        .get(p.id) as { key: string | null } | undefined;
      const assets = [];
      for (const a of catalog.assets(p.id)) {
        const usable = !a.error && a.hash;
        const state = usable ? versions.state(a.id) : null;
        assets.push({
          id: a.id,
          path: a.path,
          hash: a.hash,
          width: a.width,
          height: a.height,
          alpha: a.alpha,
          error: a.error,
          original: usable ? sha256(await versions.bytes(a.id, null)) : null,
          active: state?.active ?? null,
          deployed: state?.deployed ?? null,
          versions: await Promise.all(
            (state?.versions ?? []).map(async (v) => ({
              id: v.id,
              number: v.number,
              hash: v.hash,
              width: v.width,
              height: v.height,
              alpha: v.alpha,
              name: v.name,
              created: v.created,
              differences: v.differences,
              bytes: sha256(await versions.bytes(a.id, v.id)),
            })),
          ),
        });
      }
      summary.push({
        id: p.id,
        name: p.name,
        root: p.root,
        engine: p.engine,
        status: p.status,
        created: p.created,
        encrypted: !!codec?.key,
        cover: (await projects.cover(p.id))?.sha256 ?? null,
        groups: byId(groups.list(p.id)).map((g) => ({ id: g.id, name: g.name, assetIds: g.assetIds })),
        operations: byId(operations.list(p.id)).map((o) => ({
          id: o.id,
          kind: o.kind,
          status: o.status,
          items: o.items.length,
        })),
        assets,
      });
    }
    return { projects: summary };
  } finally {
    store.close();
  }
}
