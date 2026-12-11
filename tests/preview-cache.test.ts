import { it, expect, afterEach } from 'vitest';
import {
  cachedPreview,
  forgetPreviews,
  peekPreview,
  previewKey,
  type PreviewResult,
} from '../src/renderer/preview-cache';

afterEach(() => forgetPreviews());

it('loads each image once, shares a request on its way and keeps the result', async () => {
  let calls = 0;
  const load = async (): Promise<PreviewResult> => {
    calls++;
    return { ok: true, url: 'data:a' };
  };
  const key = previewKey('asset', null);
  const [a, b] = await Promise.all([cachedPreview(key, load), cachedPreview(key, load)]);
  expect([a, b]).toEqual([
    { ok: true, url: 'data:a' },
    { ok: true, url: 'data:a' },
  ]);
  expect(await cachedPreview(key, load)).toEqual({ ok: true, url: 'data:a' });
  expect(calls).toBe(1);
  expect(peekPreview(key)).toBe('data:a');
  // The original and each version are separate images.
  expect(previewKey('asset', null)).not.toBe(previewKey('asset', 'v1'));
});

it('does not keep failures, so the next request tries again', async () => {
  let calls = 0;
  const load = async (): Promise<PreviewResult> =>
    ++calls === 1 ? { ok: false, error: '圖片備份損壞，禁止使用' } : { ok: true, url: 'data:b' };
  expect(await cachedPreview('k', load)).toEqual({ ok: false, error: '圖片備份損壞，禁止使用' });
  expect(peekPreview('k')).toBeUndefined();
  expect(await cachedPreview('k', load)).toEqual({ ok: true, url: 'data:b' });
  expect(calls).toBe(2);
});

it('drops the least recently used images past the size budget', async () => {
  const big = 'x'.repeat(20 * 1024 * 1024);
  const load = (url: string) => async (): Promise<PreviewResult> => ({ ok: true, url });
  await cachedPreview('first', load(big + '1'));
  await cachedPreview('second', load(big + '2'));
  peekPreview('first'); // used again: now the newest
  await cachedPreview('third', load(big + '3'));
  expect(peekPreview('second')).toBeUndefined();
  expect(peekPreview('first')).toBe(big + '1');
  expect(peekPreview('third')).toBe(big + '3');
});
