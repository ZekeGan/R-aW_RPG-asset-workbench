// Thumbnails the renderer already received, so a list shown again (another group, back from a
// detail page) does not ask the backend again. A stored original never changes and a version id
// always names the same bytes, so an entry never goes stale. Least recently used entries are
// dropped once the data URLs together pass the budget; requests for the same image while one is
// on its way share it.

/** What a preview request gives back: a data URL, or the error text to show. */
export type PreviewResult = { ok: true; url: string } | { ok: false; error: string };

/** Total data URL length kept (UTF-16, so about twice this in bytes). */
const BUDGET = 48 * 1024 * 1024;

const done = new Map<string, string>();
const loading = new Map<string, Promise<PreviewResult>>();
let size = 0;

export const previewKey = (asset: string, version: string | null) => `${asset}:${version ?? ''}`;

/** A cached data URL, marked as just used; `undefined` when not loaded yet. */
export function peekPreview(key: string): string | undefined {
  const url = done.get(key);
  if (url !== undefined) {
    done.delete(key);
    done.set(key, url);
  }
  return url;
}

function remember(key: string, url: string) {
  if (url.length > BUDGET) return;
  done.set(key, url);
  size += url.length;
  for (const [old, oldUrl] of done) {
    if (size <= BUDGET) break;
    done.delete(old);
    size -= oldUrl.length;
  }
}

/** The preview for `key`, loading it with `load` only when it is neither cached nor on its way. */
export function cachedPreview(
  key: string,
  load: () => Promise<PreviewResult>,
): Promise<PreviewResult> {
  const url = peekPreview(key);
  if (url !== undefined) return Promise.resolve({ ok: true, url });
  let request = loading.get(key);
  if (!request) {
    request = load()
      .then((result) => {
        if (result.ok) remember(key, result.url);
        return result;
      })
      .finally(() => loading.delete(key));
    loading.set(key, request);
  }
  return request;
}

/** Empty the cache (tests). */
export function forgetPreviews() {
  done.clear();
  loading.clear();
  size = 0;
}
