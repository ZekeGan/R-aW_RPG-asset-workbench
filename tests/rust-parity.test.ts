/**
 * Cross-language parity fixtures shared with crates/raw-core/tests/parity.rs.
 *
 * `UPDATE_PARITY=1 npx vitest run tests/rust-parity.test.ts` regenerates the fixture images
 * and records what the TypeScript implementation answers in expected.tsv. A normal run
 * checks that TypeScript still gives exactly the recorded answers; `cargo test` checks the
 * Rust port against the same file. Decode failures compare by category only, because the
 * underlying decoders word their errors differently.
 */
import { it, expect } from 'vitest';
import { mkdirSync, readFileSync, writeFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import sharp from 'sharp';
import { validatePng, crc32 } from '../src/main/infra/png';
import { encodeGame, decodeGame } from '../src/main/infra/codec';
import { sha256 } from '../src/main/infra/fs';

const DIR = 'crates/raw-core/tests/fixtures/parity';
const KEY = '0123456789abcdef0123456789abcdef';
const update = process.env.UPDATE_PARITY === '1';

function chunk(type: string, data: Buffer) {
  const b = Buffer.alloc(data.length + 12);
  b.writeUInt32BE(data.length);
  b.write(type, 4);
  data.copy(b, 8);
  b.writeUInt32BE(crc32(b.subarray(4, -4)), b.length - 4);
  return b;
}
function mapChunks(png: Buffer, f: (type: string, whole: Buffer) => Buffer[]) {
  const parts = [png.subarray(0, 8)];
  for (let p = 8; p < png.length; ) {
    const n = png.readUInt32BE(p),
      t = png.toString('ascii', p + 4, p + 8);
    parts.push(...f(t, png.subarray(p, p + n + 12)));
    p += n + 12;
  }
  return Buffer.concat(parts);
}
/** Deterministic pseudo-random pixels (LCG) so regenerated noise is reproducible. */
function noise(width: number, height: number, channels: 3 | 4) {
  const raw = Buffer.alloc(width * height * channels);
  let s = 12345;
  for (let i = 0; i < raw.length; i++) raw[i] = (s = (s * 1103515245 + 12345) >>> 0) >>> 24;
  return sharp(raw, { raw: { width, height, channels } });
}

async function generate(): Promise<Record<string, Buffer>> {
  const rgba = await sharp({
    create: { width: 8, height: 6, channels: 4, background: { r: 30, g: 120, b: 90, alpha: 0.5 } },
  })
    .png()
    .toBuffer();
  const solid = (w: number, h: number) =>
    sharp({ create: { width: w, height: h, channels: 3, background: '#808080' } })
      .greyscale()
      .png({ compressionLevel: 9 })
      .toBuffer();
  return {
    'rgba.png': rgba,
    'rgb.png': await sharp(rgba).removeAlpha().png().toBuffer(),
    'gray.png': await sharp(rgba).removeAlpha().greyscale().png().toBuffer(),
    'palette-trns.png': await sharp(rgba).png({ palette: true }).toBuffer(),
    'interlaced.png': await noise(33, 17, 4).png({ progressive: true }).toBuffer(),
    'rgb16.png': await sharp(rgba).removeAlpha().toColourspace('rgb16').png().toBuffer(),
    'noise.png': await noise(64, 48, 3).png().toBuffer(),
    'large.png': await solid(4100, 4100),
    'huge.png': await solid(5800, 5800),
    'bad-idat.png': mapChunks(rgba, (t, whole) =>
      t === 'IDAT' ? [chunk('IDAT', Buffer.from([1, 2, 3, 4]))] : [whole],
    ),
    'truncated.png': rgba.subarray(0, -5),
    'bad-crc.png': (() => {
      const b = Buffer.from(rgba);
      b[b.length - 20] ^= 1;
      return b;
    })(),
    'apng.png': Buffer.concat([rgba.subarray(0, 33), chunk('acTL', Buffer.alloc(8)), rgba.subarray(33)]),
    'jpeg.png': await sharp(rgba).jpeg().toBuffer(),
  };
}

const VALIDATE: [file: string, name: string, allowLarge: boolean][] = [
  ['rgba.png', 'rgba.png', false],
  ['rgb.png', 'rgb.png', false],
  ['gray.png', 'gray.png', false],
  ['palette-trns.png', 'palette-trns.png', false],
  ['interlaced.png', 'interlaced.png', false],
  ['rgb16.png', 'rgb16.png', false],
  ['noise.png', 'noise.png', false],
  ['rgba.png', 'wrong.jpg', false],
  ['large.png', 'large.png', false],
  ['large.png', 'large.png', true],
  ['huge.png', 'huge.png', true],
  ['bad-idat.png', 'bad-idat.png', false],
  ['truncated.png', 'truncated.png', false],
  ['bad-crc.png', 'bad-crc.png', false],
  ['apng.png', 'apng.png', false],
  ['jpeg.png', 'jpeg.png', false],
];
const ENCODE: [file: string, path: string][] = [
  ['rgba.png', 'img/a.rpgmvp'],
  ['noise.png', 'img/b.png_'],
  ['rgb.png', 'img/c.png'],
];

/** Rule messages are Chinese; anything else came from the image decoder. */
const outcome = (e: unknown) => {
  const message = e instanceof Error ? e.message : String(e);
  return /[㐀-鿿]/.test(message) ? `err\t${message}` : 'err\tdecode';
};

it('TypeScript matches the recorded Rust parity fixtures', async () => {
  if (update) {
    mkdirSync(DIR, { recursive: true });
    for (const [name, bytes] of Object.entries(await generate())) writeFileSync(join(DIR, name), bytes);
  }
  const lines: string[] = [];
  for (const [file, name, large] of VALIDATE) {
    const bytes = readFileSync(join(DIR, file));
    let result: string;
    try {
      const i = await validatePng(bytes, name, large);
      result = ['ok', i.width, i.height, Number(i.hasAlpha), i.sha256].join('\t');
    } catch (e) {
      result = outcome(e);
    }
    lines.push(['validate', file, name, Number(large), result].join('\t'));
  }
  for (const [file, path] of ENCODE) {
    const png = readFileSync(join(DIR, file));
    const game = encodeGame(png, path, KEY);
    expect(decodeGame(game, path, KEY).equals(png)).toBe(true);
    lines.push(['encode', file, path, KEY, sha256(game)].join('\t'));
  }
  const text = lines.join('\n') + '\n';
  const expected = join(DIR, 'expected.tsv');
  if (update) writeFileSync(expected, text);
  expect(existsSync(expected), 'run with UPDATE_PARITY=1 first').toBe(true);
  expect(text).toBe(readFileSync(expected, 'utf8'));
}, 60_000);
