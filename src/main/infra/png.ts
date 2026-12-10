import sharp from 'sharp';
import { createHash } from 'node:crypto';
import { crc32 as zlibCrc32 } from 'node:zlib';
import { Writable } from 'node:stream';
import { pipeline } from 'node:stream/promises';
import type { Preview } from '../../shared/contracts';
export const MAX_BYTES = 32 * 1024 * 1024;
export const MAX_PIXELS = 16_777_216;
// Above the regular limit, imports require explicit consent; never decode without a hard cap.
export const MAX_LARGE_PIXELS = 33_554_432;
export function imageSize(bytes: Buffer) {
  checkStructure(bytes);
  const width = bytes.readUInt32BE(16),
    height = bytes.readUInt32BE(20),
    pixels = width * height;
  if (!width || !height || pixels > MAX_LARGE_PIXELS)
    throw Error(`圖片 ${width} × ${height} 超過安全上限 ${MAX_LARGE_PIXELS} 像素`);
  return { width, height, pixels };
}
/** PNG chunk CRC (IEEE 802.3), using the runtime's native zlib implementation. */
export function crc32(b: Uint8Array): number {
  return zlibCrc32(b) >>> 0;
}
export function checkStructure(b: Buffer) {
  if (b.length > MAX_BYTES) throw new Error('超過本次 PoC 32 MiB 檢查上限');
  if (!b.subarray(0, 8).equals(Buffer.from([137, 80, 78, 71, 13, 10, 26, 10])))
    throw new Error('只能使用靜態 PNG，檔案內容不是 PNG');
  let p = 8,
    first = true,
    idat = false,
    end = false;
  while (p < b.length) {
    if (p + 12 > b.length) throw new Error('PNG 區塊截斷');
    const n = b.readUInt32BE(p);
    if (n > b.length - p - 12) throw new Error('PNG 區塊長度錯誤');
    const type = b.toString('ascii', p + 4, p + 8);
    if (!/^[A-Za-z]{4}$/.test(type)) throw new Error('PNG 區塊名稱錯誤');
    if (['acTL', 'fcTL', 'fdAT'].includes(type)) throw new Error('不支援 APNG 動態圖片');
    if (crc32(b.subarray(p + 4, p + 8 + n)) !== b.readUInt32BE(p + 8 + n))
      throw new Error('PNG CRC 損毀');
    if (first) {
      if (type !== 'IHDR' || n !== 13) throw new Error('PNG 缺少有效 IHDR');
      first = false;
    } else if (type === 'IHDR') throw new Error('PNG 重複 IHDR');
    if (type === 'IDAT') idat = true;
    p += 12 + n;
    if (type === 'IEND') {
      if (n !== 0 || !idat || p !== b.length) throw new Error('PNG 結尾錯誤');
      end = true;
      break;
    }
  }
  if (!end) throw new Error('PNG 不完整');
}
export type ImageInfo = Omit<Preview, 'dataUrl'>;

/** Shared gate for every decode: extension, structure, pixel limits, then a strict pipeline. */
async function open(bytes: Buffer, name: string, allowLarge: boolean) {
  if (!name.toLowerCase().endsWith('.png')) throw new Error('只接受 .png 圖片，其他格式不能匯入');
  const { width, height, pixels } = imageSize(bytes);
  if (pixels > MAX_PIXELS && !allowLarge)
    throw Error(`圖片 ${width} × ${height} 超過一般上限 ${MAX_PIXELS} 像素，需確認大圖處理`);
  const image = sharp(bytes, {
    failOn: 'warning',
    limitInputPixels: allowLarge ? MAX_LARGE_PIXELS : MAX_PIXELS,
  });
  const metadata = await image.metadata();
  const info: ImageInfo = {
    name,
    width,
    height,
    hasAlpha: metadata.hasAlpha ?? false,
    sha256: createHash('sha256').update(bytes).digest('hex'),
  };
  return { image, info };
}

async function decodeOne(bytes: Buffer, name: string, allowLarge: boolean): Promise<Preview> {
  const { image, info } = await open(bytes, name, allowLarge);
  const thumb = await image
    .resize({ width: 1200, height: 800, fit: 'inside', withoutEnlargement: true })
    .png()
    .toBuffer();
  return { ...info, dataUrl: 'data:image/png;base64,' + thumb.toString('base64') };
}

async function validateOne(bytes: Buffer, name: string, allowLarge: boolean): Promise<ImageInfo> {
  const { image, info } = await open(bytes, name, allowLarge);
  // Decode every pixel row so corrupt data still fails, but discard rows as they stream.
  await pipeline(
    image.raw(),
    new Writable({
      write(_chunk, _encoding, done) {
        done();
      },
    }),
  );
  return info;
}

// Bound simultaneous native decodes across scan and preview requests.
let decodeTail: Promise<unknown> = Promise.resolve();
function queue<T>(job: () => Promise<T>): Promise<T> {
  const result = decodeTail.then(job);
  decodeTail = result.catch(() => undefined);
  return result;
}

/** Fully decode and build a display thumbnail. */
export function decodePng(bytes: Buffer, name: string, allowLarge = false): Promise<Preview> {
  return queue(() => decodeOne(bytes, name, allowLarge));
}

/** The same checks as decodePng, without building a thumbnail; for scans and prechecks. */
export function validatePng(bytes: Buffer, name: string, allowLarge = false): Promise<ImageInfo> {
  return queue(() => validateOne(bytes, name, allowLarge));
}
