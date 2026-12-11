// Saved data from earlier versions (tests/compat/<version>/) must open with the same projects, assets, versions,
// groups, covers and operation records, and opening it must write nothing. The Rust core checks the same samples
// against the same expected.json (crates/raw-core/tests/compat.rs).
//
// `$env:UPDATE_COMPAT='<version>'` builds a new sample with the TypeScript (Electron) code of this checkout:
// two fake games (MZ plain, MV encrypted), imports, one applied version, a group and a custom cover.
import { it, expect } from 'vitest';
import { cp, mkdir, mkdtemp, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import sharp from 'sharp';
import { Store } from '../src/main/infra/store';
import { Catalog } from '../src/main/core/catalog';
import { Versions } from '../src/main/core/versions';
import { Operations } from '../src/main/core/operations';
import { Groups } from '../src/main/core/groups';
import { Projects } from '../src/main/core/projects';
import { digest, summarize } from './support/compat-sample';

const samples = join('tests', 'compat');
const KEY = '0123456789abcdef0123456789abcdef';

function encode(png: Buffer) {
  const out = Buffer.alloc(png.length + 16);
  [82, 80, 71, 77, 86, 0, 0, 0, 0, 3, 1, 0, 0, 0, 0, 0].forEach((n, i) => (out[i] = n));
  png.copy(out, 16);
  for (let i = 0; i < 16; i++) out[i + 16] = png[i] ^ Number.parseInt(KEY.slice(i * 2, i * 2 + 2), 16);
  return out;
}

const image = (r: number, g: number, b: number, alpha = 1) =>
  sharp({ create: { width: 12, height: 8, channels: 4, background: { r, g, b, alpha } } }).png().toBuffer();

async function game(dir: string, engine: 'MV' | 'MZ', encrypted: boolean, files: Record<string, Buffer>) {
  for (const d of ['js', 'data', 'img/pictures', 'img/faces']) await mkdir(join(dir, d), { recursive: true });
  await writeFile(
    join(dir, 'js', engine === 'MV' ? 'rpg_core.js' : 'rmmz_core.js'),
    `Utils.RPGMAKER_NAME = '${engine}';`,
  );
  await writeFile(
    join(dir, 'data/System.json'),
    JSON.stringify({ gameTitle: `相容樣本 ${engine}`, hasEncryptedImages: encrypted, encryptionKey: KEY }),
  );
  for (const [path, bytes] of Object.entries(files)) await writeFile(join(dir, path), bytes);
}

async function build(version: string) {
  const work = await mkdtemp(join(tmpdir(), 'raw-compat-'));
  try {
    const data = join(work, 'data'),
      mz = join(work, 'mz'),
      mv = join(work, 'mv');
    await mkdir(data);
    const red = await image(255, 0, 0),
      blue = await image(0, 0, 255, 0.5);
    await game(mz, 'MZ', false, {
      'img/pictures/a.png': red,
      'img/faces/a.png': blue,
      'img/pictures/bad.png': Buffer.from('broken'),
    });
    await game(mv, 'MV', true, { 'img/pictures/hero.rpgmvp': encode(red) });
    const store = new Store(join(data, 'catalog.sqlite'));
    try {
      const catalog = new Catalog(store, data),
        versions = new Versions(store, catalog, data),
        operations = new Operations(store, catalog, versions, data),
        groups = new Groups(store, catalog),
        projects = new Projects(store, catalog, versions, operations, data);
      const p1 = await catalog.create(mz, '', true);
      const [face, picture] = catalog.assets(p1.id).filter((a) => !a.error);
      await versions.importBatch([
        { assetId: picture.id, bytes: await image(0, 255, 0), name: '綠.png', accepted: false },
      ]);
      await operations.execute(p1.id, 'apply');
      await versions.importBatch([
        { assetId: picture.id, bytes: await image(255, 255, 0), name: 'yellow.png', accepted: false },
        { assetId: face.id, bytes: await image(9, 9, 9), name: 'face.png', accepted: true },
      ]);
      const group = groups.create(p1.id, '角色')[0];
      groups.change(p1.id, group.id, 'add', [face.id]);
      await projects.save(p1.id, '相容樣本 MZ', await image(1, 2, 3));
      const p2 = await catalog.create(mv, '', true);
      const [hero] = catalog.assets(p2.id);
      await versions.importBatch([
        { assetId: hero.id, bytes: await image(0, 0, 0), name: 'hero-dark.png', accepted: false },
      ]);
      // Keep machine paths out of the sample: the games are not shipped, so projects open offline.
      for (const [p, root] of [
        [p1.id, 'C:\\R-aW-compat\\MZ'],
        [p2.id, 'C:\\R-aW-compat\\MV\\www'],
      ])
        store.db.prepare('UPDATE projects SET root=?,root_key=? WHERE id=?').run(root, root.toLowerCase(), p);
    } finally {
      store.close();
    }
    const target = join(samples, version);
    await rm(target, { recursive: true, force: true });
    await cp(data, join(target, 'data'), { recursive: true });
    return target;
  } finally {
    await rm(work, { recursive: true, force: true });
  }
}

const update = process.env.UPDATE_COMPAT;
if (update) it(`builds the compatibility sample ${update}`, async () => {
  const target = await build(update);
  const copy = await mkdtemp(join(tmpdir(), 'raw-compat-read-'));
  try {
    await cp(join(target, 'data'), copy, { recursive: true });
    await writeFile(join(target, 'expected.json'), JSON.stringify(await summarize(copy), null, 2) + '\n');
  } finally {
    await rm(copy, { recursive: true, force: true });
  }
}, 60000);

const versions = existsSync(samples) ? (await readdir(samples)).sort() : [];

it('has at least one saved sample', () => {
  expect(versions.length, 'run with UPDATE_COMPAT=<version> to create one').toBeGreaterThan(0);
});

for (const version of versions)
  it(`data saved by ${version} opens unchanged`, async () => {
    const dir = await mkdtemp(join(tmpdir(), `raw-compat-${version}-`));
    try {
      await cp(join(samples, version, 'data'), dir, { recursive: true });
      const before = await digest(dir);
      const expected = JSON.parse(await readFile(join(samples, version, 'expected.json'), 'utf8'));
      expect(await summarize(dir)).toEqual(expected);
      expect(await digest(dir), 'opening old data must not rewrite it').toEqual(before);
    } finally {
      await rm(dir, { recursive: true, force: true });
    }
  }, 60000);
