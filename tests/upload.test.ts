import { it, expect } from 'vitest';
import { readFile } from 'node:fs/promises';
import sharp from 'sharp';
import { upload, pngName, isUploadName } from '../src/main/infra/upload';
import { validatePng } from '../src/main/infra/png';

// The same samples and expectations as `crates/raw-core/src/upload.rs`.
const fixture = (name: string) => readFile('crates/raw-core/tests/fixtures/upload/' + name);
const pixel = async (png: Buffer, x: number, y: number) => {
  const { data, info } = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const i = (y * info.width + x) * 4;
  return [...data.subarray(i, i + 4)];
};

it('turns a JPG into an upright PNG without alpha', async () => {
  // 12 × 8, red left half and blue right half, EXIF "rotate 90° clockwise".
  const jpg = await fixture('rotated.jpg');
  const file = await upload(jpg, 'Hero.JPG');
  expect([file.name, file.convertedFrom]).toEqual(['Hero.png', 'JPG']);
  const info = await validatePng(file.png, file.name);
  expect([info.width, info.height, info.hasAlpha]).toEqual([8, 12, false]);
  const [r1, , b1] = await pixel(file.png, 4, 1);
  expect(r1 > 200 && b1 < 60).toBe(true);
  const [r2, , b2] = await pixel(file.png, 4, 10);
  expect(b2 > 200 && r2 < 60).toBe(true);
  // Converting again gives the same bytes, so batch re-reads keep their hash.
  expect((await upload(jpg, 'Hero.JPG')).png).toEqual(file.png);
});

it('keeps WebP transparency', async () => {
  const file = await upload(await fixture('alpha.webp'), 'glow.webp');
  expect([file.name, file.convertedFrom]).toEqual(['glow.png', 'WebP']);
  const info = await validatePng(file.png, file.name);
  expect([info.width, info.height, info.hasAlpha]).toEqual([12, 8, true]);
  expect((await pixel(file.png, 0, 0))[3]).toBe(0);
  expect(await pixel(file.png, 1, 0)).toEqual([0, 200, 0, 255]);
});

it('passes PNG through and refuses other files with the Rust messages', async () => {
  const png = await sharp({ create: { width: 2, height: 2, channels: 4, background: 'red' } })
    .png()
    .toBuffer();
  const jpg = await fixture('rotated.jpg');
  expect(await upload(png, 'a.png')).toEqual({ png, name: 'a.png', convertedFrom: null });
  await expect(upload(png, 'a.gif')).rejects.toThrow('只接受 PNG、JPG、WebP 圖片');
  await expect(upload(png, 'a.jpg')).rejects.toThrow('檔案內容與副檔名不符');
  await expect(upload(jpg, 'a.webp')).rejects.toThrow('檔案內容與副檔名不符');
  const animated = Buffer.concat([
    Buffer.from('RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0', 'latin1'),
    Buffer.from([0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
  ]);
  await expect(upload(animated, 'a.webp')).rejects.toThrow('不支援 WebP 動態圖片');
  await expect(upload(Buffer.from([0xff, 0xd8, 0xff, 0, 1, 2]), 'a.jpg')).rejects.toThrow(
    /^圖片解碼失敗：/,
  );
  // Fake PNGs are still refused later by the PNG validation, as before.
  const named = await upload(jpg, 'a.png');
  await expect(validatePng(named.png, named.name)).rejects.toThrow();
});

it('maps names for pairing', () => {
  expect(pngName('img/faces/Actor1.jpeg')).toBe('img/faces/Actor1.png');
  expect(pngName('a.WEBP')).toBe('a.png');
  expect(pngName('a.png')).toBe('a.png');
  expect([isUploadName('x.Jpg'), isUploadName('x.webp'), isUploadName('x.gif')]).toEqual([
    true,
    true,
    false,
  ]);
});
