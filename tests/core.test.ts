import { describe, it, expect } from 'vitest';
import { mkdtempSync, rmSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import sharp from 'sharp';
import Database from 'better-sqlite3';
import { Store } from '../src/main/infra/store';
import { SCHEMA_VERSION } from '../src/main/infra/schema';
import { checkStructure, decodePng, validatePng, crc32 } from '../src/main/infra/png';
function chunk(type: string, data: Buffer) {
  const b = Buffer.alloc(data.length + 12);
  b.writeUInt32BE(data.length);
  b.write(type, 4);
  data.copy(b, 8);
  b.writeUInt32BE(crc32(b.subarray(4, -4)), b.length - 4);
  return b;
}
const png = () =>
  sharp({
    create: { width: 8, height: 6, channels: 4, background: { r: 30, g: 120, b: 90, alpha: 0.5 } },
  })
    .png()
    .toBuffer();
const tables = (s: Store) =>
  (
    s.db.prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name").all() as {
      name: string;
    }[]
  ).map((t) => t.name);
describe('SQLite store and schema', () => {
  it('creates the full schema and persists Unicode across connections', () => {
    const root = mkdtempSync(join(tmpdir(), 'raw-db-'));
    try {
      let s = new Store(join(root, 'test.sqlite'));
      expect(s.db.pragma('user_version', { simple: true })).toBe(SCHEMA_VERSION);
      expect(tables(s)).toEqual(
        expect.arrayContaining(['projects', 'assets', 'versions', 'selections', 'operations']),
      );
      s.db
        .prepare('INSERT INTO projects VALUES(?,?,?,?,?,?,?)')
        .run('p', '重新啟動測試 ✓', 'r', 'r', 'MV', 'ready', 'now');
      s.close();
      s = new Store(join(root, 'test.sqlite'));
      try {
        expect(s.db.prepare('SELECT name FROM projects').get()).toEqual({ name: '重新啟動測試 ✓' });
        expect(s.settings()).toEqual({ journal: 'wal', synchronous: 2, foreignKeys: 1 });
      } finally {
        s.close();
      }
    } finally {
      rmSync(root, { recursive: true });
    }
  });
  it('upgrades a legacy version-1 file that lacks lazily created tables', () => {
    const root = mkdtempSync(join(tmpdir(), 'raw-db-'));
    try {
      const path = join(root, 'legacy.sqlite');
      const legacy = new Database(path);
      legacy.exec(
        'CREATE TABLE poc_note(id INTEGER PRIMARY KEY CHECK(id=1), note TEXT NOT NULL, updated_at TEXT NOT NULL); PRAGMA user_version=1',
      );
      legacy.close();
      const s = new Store(path);
      try {
        expect(tables(s)).toEqual(expect.arrayContaining(['poc_note', 'groups', 'storage_probe']));
      } finally {
        s.close();
      }
    } finally {
      rmSync(root, { recursive: true });
    }
  });
  it('refuses a database written by a newer schema', () => {
    const root = mkdtempSync(join(tmpdir(), 'raw-db-'));
    try {
      const path = join(root, 'newer.sqlite');
      const newer = new Database(path);
      newer.pragma(`user_version = ${SCHEMA_VERSION + 1}`);
      newer.close();
      expect(() => new Store(path)).toThrow('資料庫版本較新');
    } finally {
      rmSync(root, { recursive: true });
    }
  });
});
describe('POC-03 PNG decoder — FR-008 partial', () => {
  it('fully decodes transparency and leaves original file bytes unchanged', async () => {
    const root = mkdtempSync(join(tmpdir(), 'poc-png-'));
    try {
      const b = await png();
      const file = join(root, 'sample.png');
      writeFileSync(file, b);
      const r = await decodePng(readFileSync(file), 'sample.png');
      expect([r.width, r.height, r.hasAlpha]).toEqual([8, 6, true]);
      expect(readFileSync(file).equals(b)).toBe(true);
      expect(r.dataUrl.startsWith('data:image/png;base64,')).toBe(true);
    } finally {
      rmSync(root, { recursive: true });
    }
  });
  it('rejects JPEG disguised with PNG extension', async () => {
    const b = await sharp(await png())
      .jpeg()
      .toBuffer();
    await expect(decodePng(b, 'fake.png')).rejects.toThrow('不是 PNG');
  });
  it('rejects PNG under unsupported extension', async () => {
    await expect(decodePng(await png(), 'x.jpg')).rejects.toThrow('只接受');
  });
  it('rejects truncation and CRC corruption', async () => {
    const b = await png();
    expect(() => checkStructure(b.subarray(0, -5))).toThrow();
    b[45] ^= 1;
    expect(() => checkStructure(b)).toThrow();
  });
  it.each(['acTL', 'fcTL', 'fdAT'])('rejects animation chunk %s', async (type) => {
    const b = await png();
    const animated = Buffer.concat([
      b.subarray(0, 33),
      chunk(type, Buffer.alloc(8)),
      b.subarray(33),
    ]);
    await expect(decodePng(animated, 'animated.png')).rejects.toThrow('APNG');
  });
  it.each([
    ['decodePng', decodePng],
    ['validatePng', validatePng],
  ] as const)(
    '%s rejects invalid compressed pixel data even with correct CRC and metadata',
    async (_name, decode) => {
      const b = await png();
      const parts = [b.subarray(0, 8)];
      for (let p = 8; p < b.length; ) {
        const n = b.readUInt32BE(p),
          t = b.toString('ascii', p + 4, p + 8);
        parts.push(t === 'IDAT' ? chunk(t, Buffer.from([1, 2, 3, 4])) : b.subarray(p, p + n + 12));
        p += n + 12;
      }
      await expect(decode(Buffer.concat(parts), 'bad.png')).rejects.toThrow();
    },
  );
  it('validatePng reports the same metadata as decodePng without a thumbnail', async () => {
    const b = await png();
    const { dataUrl, ...full } = await decodePng(b, 'sample.png');
    expect(dataUrl).toBeTruthy();
    expect(await validatePng(b, 'sample.png')).toEqual(full);
    await expect(validatePng(b, 'x.jpg')).rejects.toThrow('只接受');
  });
  it('native CRC matches the PNG reference value', () => {
    expect(crc32(Buffer.from('IEND'))).toBe(0xae426082);
  });
});
