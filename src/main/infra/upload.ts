import sharp from 'sharp';
import { MAX_LARGE_PIXELS } from './png';

/**
 * Images the user brings in (replacement versions, batch imports, project covers).
 *
 * The game only ever receives PNG, so a JPG or WebP is decoded here, turned upright by its EXIF
 * orientation and stored as PNG; everything after this step (limits, validation, differences,
 * storage) sees an ordinary PNG. A PNG passes through untouched and is validated as before.
 * The extension must match the content, and animated images are refused.
 * (Decision 2026-12-11; the original spec refused JPG and WebP outright.)
 * Mirrored by `crates/raw-core/src/upload.rs`; messages must stay identical.
 */
export interface Upload {
  png: Buffer;
  /** The file name with a `.png` extension. */
  name: string;
  /** 'JPG' or 'WebP' when the file was converted. */
  convertedFrom: 'JPG' | 'WebP' | null;
}

const CONVERTED = [
  ['.jpeg', 'JPG'],
  ['.jpg', 'JPG'],
  ['.webp', 'WebP'],
] as const;

const convertedKind = (name: string) =>
  CONVERTED.find(([ext]) => name.toLowerCase().endsWith(ext));

/** Whether `name` has an extension the import accepts. */
export const isUploadName = (name: string) =>
  name.toLowerCase().endsWith('.png') || !!convertedKind(name);

/** `name` with a JPG or WebP extension replaced by `.png` (used for pairing and storage). */
export function pngName(name: string) {
  const kind = convertedKind(name);
  return kind ? name.slice(0, -kind[0].length) + '.png' : name;
}

/** The note shown with the image differences when a file was converted. */
export const conversionNote = (from: string) => `格式：${from} → PNG`;

/** Animation flag of a WebP `VP8X` header. */
const animatedWebp = (b: Buffer) =>
  b.length > 20 && b.toString('latin1', 12, 16) === 'VP8X' && (b[20] & 0x02) !== 0;

/** Turn an uploaded file into PNG bytes. Non-PNG content behind a `.png` name is left for the
 * PNG validation to refuse, exactly as before. */
export async function upload(bytes: Buffer, name: string): Promise<Upload> {
  if (name.toLowerCase().endsWith('.png')) return { png: bytes, name, convertedFrom: null };
  const kind = convertedKind(name);
  if (!kind) throw Error('只接受 PNG、JPG、WebP 圖片');
  const from = kind[1];
  const jpeg = bytes.length >= 3 && bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff;
  const webp =
    bytes.length >= 16 &&
    bytes.toString('latin1', 0, 4) === 'RIFF' &&
    bytes.toString('latin1', 8, 12) === 'WEBP';
  if (from === 'JPG' ? !jpeg : !webp) throw Error('檔案內容與副檔名不符');
  if (from === 'WebP' && animatedWebp(bytes)) throw Error('不支援 WebP 動態圖片');
  try {
    const meta = await sharp(bytes, { failOn: 'warning', limitInputPixels: false }).metadata();
    const width = meta.width ?? 0,
      height = meta.height ?? 0;
    // Refuse oversized images before decoding their pixels.
    if (!width || !height || width * height > MAX_LARGE_PIXELS)
      throw Error(`圖片 ${width} × ${height} 超過安全上限 ${MAX_LARGE_PIXELS} 像素`);
    // rotate() without arguments applies the EXIF orientation. 8 bits per channel, keeping
    // transparency only when the source has it (JPG never does).
    let image = sharp(bytes, { failOn: 'warning', limitInputPixels: MAX_LARGE_PIXELS }).rotate();
    image = meta.hasAlpha ? image.ensureAlpha() : image.removeAlpha();
    const png = await image.toColourspace('srgb').png().toBuffer();
    return { png, name: pngName(name), convertedFrom: from };
  } catch (e) {
    const message = e instanceof Error ? e.message : String(e);
    if (message.startsWith('圖片 ')) throw e;
    throw Error('圖片解碼失敗：' + message);
  }
}
