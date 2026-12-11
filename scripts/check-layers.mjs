// Layer check: dependencies must follow the direction in docs/architecture/ARCHITECTURE.md
// (src → src-tauri → crates/raw-core). Run by .githooks/pre-commit.
// - The core crate knows nothing of the shell: no tauri dependency, no use of raw_app.
// - The interface (src/) runs in the WebView: no Node built-ins, it reaches the core only through
//   the Tauri commands. The translation tables (src/i18n/) do not import the interface or React.
// `import type` is allowed everywhere because types vanish at build time.
// Adapted from morph_media-browser's scripts/check-layers.mjs.
import fs from 'node:fs';
import { builtinModules } from 'node:module';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..');
const builtins = new Set(builtinModules.flatMap((name) => [name, `node:${name}`]));
const problems = [];

const files = (target, extension) => {
  const full = path.join(root, target);
  if (!fs.existsSync(full)) return [];
  return fs.readdirSync(full, { withFileTypes: true }).flatMap((e) => {
    if (e.isDirectory()) return files(path.join(target, e.name), extension);
    return extension.test(e.name) ? [path.join(full, e.name)] : [];
  });
};
const rel = (file) => path.relative(root, file).replaceAll('\\', '/');

// ---- Rust ----
const coreManifest = fs.readFileSync(path.join(root, 'crates/raw-core/Cargo.toml'), 'utf8');
if (/^\s*tauri[\w-]*\s*=/m.test(coreManifest)) {
  problems.push('crates/raw-core/Cargo.toml depends on tauri');
}
for (const file of files('crates/raw-core/src', /\.rs$/)) {
  const text = fs.readFileSync(file, 'utf8');
  text.split('\n').forEach((line, i) => {
    if (/\b(tauri|raw_app)::/.test(line.replace(/\/\/.*$/, ''))) {
      problems.push(`${rel(file)}:${i + 1} uses the shell`);
    }
  });
}

// ---- TypeScript ----
// Static imports and re-exports (`import type` / `export type` skipped), side-effect imports and import().
const pattern =
  /(?:^|[;\n])\s*(?:import|export)\s+(type\s+)?(?:[^'"`;]*?\sfrom\s+)?['"]([^'"]+)['"]|\bimport\(\s*['"]([^'"]+)['"]\s*\)/g;
const rules = [
  { layer: 'src', selfOnly: false, packages: (n) => builtins.has(n) },
  {
    layer: 'src/i18n',
    selfOnly: true,
    packages: (n) => builtins.has(n) || /^react(-dom)?(\/|$)/.test(n),
  },
];
for (const rule of rules) {
  for (const file of files(rule.layer, /\.(ts|tsx|mts)$/)) {
    const text = fs.readFileSync(file, 'utf8');
    for (const match of text.matchAll(pattern)) {
      if (match[1]) continue;
      const spec = match[2] ?? match[3];
      const at = match.index + match[0].search(/\b(import|export)\b/);
      const where = `${rel(file)}:${text.slice(0, at).split('\n').length}`;
      if (spec.startsWith('.')) {
        const target = rel(path.resolve(path.dirname(file), spec));
        if (rule.selfOnly && !target.startsWith(`${rule.layer}/`)) {
          problems.push(`${where} imports ${target} (${spec})`);
        }
      } else if (rule.packages(spec)) problems.push(`${where} imports ${spec}`);
    }
  }
}

if (problems.length) {
  console.error(
    `Layer check failed (see docs/architecture/ARCHITECTURE.md):\n${problems.join('\n')}`,
  );
  process.exit(1);
}
