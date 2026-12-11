// Every Traditional Chinese text the Rust core or the Tauri shell can show (errors, progress, dialog texts) must
// translate. Rust returns the source text and the renderer translates it with t(), so a missing entry would show
// Chinese in the English or Japanese interface. Test modules (after `#[cfg(test)]`) are not shipped and are skipped.
import { it, expect, afterEach } from 'vitest';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { t, setLocale } from '../src/i18n';

afterEach(() => setLocale('zh-Hant'));

const CJK = /[\u3400-\u9fff]/;
/** Literals that need no translation: a file name, and a startup notice. */
// ALREADY_RUNNING in state.rs is shown before the renderer sends its locale, so it already
// carries all four languages.
const NOT_MESSAGES = new Set([
  '專案封面.png',
  'R-aW 已在執行，請使用已開啟的視窗。\nR-aW 已在运行，请使用已打开的窗口。\nR-aW is already running. Please use the open window.\nR-aW は既に起動しています。開いているウィンドウを使用してください。',
]);

/** Escapes in a Rust string literal that stand for another character; others keep the character. */
const escapes: Record<string, string> = { n: '\n', t: '\t' };
/** String literals of Rust code, skipping comments, char literals and raw strings without CJK. */
export function rustStrings(code: string): string[] {
  const found: string[] = [];
  let i = 0;
  while (i < code.length) {
    const rest = code.slice(i, i + 3);
    if (rest.startsWith('//')) {
      i = code.indexOf('\n', i) === -1 ? code.length : code.indexOf('\n', i);
    } else if (rest.startsWith('/*')) {
      i = code.indexOf('*/', i + 2) + 2;
    } else if (/^r#*"/.test(code.slice(i, i + 8)) && !/\w/.test(code[i - 1] ?? '')) {
      const hashes = /^r(#*)"/.exec(code.slice(i, i + 8))![1];
      const end = code.indexOf(`"${hashes}`, i + hashes.length + 2);
      found.push(code.slice(i + hashes.length + 2, end));
      i = end + 1 + hashes.length;
    } else if (code[i] === '"') {
      let j = i + 1;
      let text = '';
      while (code[j] !== '"') {
        if (code[j] === '\\') {
          const next = code[j + 1];
          text += escapes[next] ?? next;
          j += 2;
        } else text += code[j++];
      }
      found.push(text);
      i = j + 1;
    } else if (code[i] === "'" && /^'(?:\\.|[^'\\])'/.test(code.slice(i, i + 4))) {
      i += code[i + 1] === '\\' ? 4 : 3;
    } else i++;
  }
  return found;
}

function shipped(dir: string) {
  return readdirSync(dir)
    .filter((f) => f.endsWith('.rs') && f !== 'testing.rs')
    .map((f) => {
      const code = readFileSync(join(dir, f), 'utf8');
      // \r?: a Windows checkout with core.autocrlf has CRLF line endings.
      const cut = code.search(/#\[cfg\(test\)\]\r?\nmod tests/);
      return { file: join(dir, f), code: cut === -1 ? code : code.slice(0, cut) };
    });
}

/** Escaped braces of a Rust format string. */
const braces: Record<string, string> = { '{{': '{', '}}': '}' };
/** Turn a Rust format string into an example message: `{}`, `{name}`, `{0}` become a value without CJK. */
const example = (template: string) =>
  template.replace(/\{\{|\}\}|\{[^{}]*\}/g, (m) => braces[m] ?? '7');

it('extracts Rust string literals the way the compiler sees them', () => {
  const code = `bail!("甲：{}", x); // "註解"\nlet c = b'"'; let d = '\\''; f(r"原始");\n/* "區塊" */ g("乙\\n丙");`;
  expect(rustStrings(code)).toEqual(['甲：{}', '原始', '乙\n丙']);
});

it('every message from the Rust core and the Tauri shell has an English translation', () => {
  const missing = new Set<string>();
  setLocale('en');
  for (const { file, code } of [...shipped('crates/raw-core/src'), ...shipped('src-tauri/src')]) {
    for (const text of rustStrings(code)) {
      if (!CJK.test(text) || NOT_MESSAGES.has(text)) continue;
      if (CJK.test(t(example(text)))) missing.add(`${file}: ${text}`);
    }
  }
  expect([...missing]).toEqual([]);
});
