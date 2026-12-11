// Layer check: imports must follow the dependency direction in docs/architecture/ARCHITECTURE.md
// (index → ipc → services → core → infra), and the renderer and shared code stay free of Electron and Node.
// `import type` is allowed everywhere because types vanish at build time. Run by .githooks/pre-commit.
// Adapted from morph_media-browser's scripts/check-layers.mjs.
import fs from 'node:fs';
import { builtinModules } from 'node:module';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..');
const builtins = new Set(builtinModules.flatMap((name) => [name, 'node:' + name]));
const node = (name) => name === 'electron' || builtins.has(name);

/** Folder (relative to root, forward slashes) → folders it may not import, and packages it may not import. */
const rules = [
  { layer: 'src/shared', folders: ['src/main', 'src/renderer', 'src/preload'], packages: (n) => node(n) || /^react(-dom)?(\/|$)/.test(n) },
  { layer: 'src/renderer', folders: ['src/main', 'src/preload'], packages: node },
  { layer: 'src/preload', folders: ['src/main', 'src/renderer'], packages: (n) => builtins.has(n) },
  { layer: 'src/main/infra', folders: ['src/main/core', 'src/main/ipc', 'src/main/services.ts', 'src/main/index.ts', 'src/renderer'], packages: (n) => n === 'electron' },
  { layer: 'src/main/core', folders: ['src/main/ipc', 'src/main/services.ts', 'src/main/index.ts', 'src/renderer'], packages: (n) => n === 'electron' },
  { layer: 'src/main/services.ts', folders: ['src/main/ipc', 'src/main/index.ts', 'src/renderer'], packages: () => false },
  { layer: 'src/main/ipc', folders: ['src/main/index.ts', 'src/renderer'], packages: () => false },
];

const files = (target) => {
  const full = path.join(root, target);
  if (!fs.existsSync(full)) return [];
  if (fs.statSync(full).isFile()) return [full];
  return fs.readdirSync(full, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? files(path.join(target, e.name)) : /\.(ts|tsx|mts|js|mjs)$/.test(e.name) ? [path.join(full, e.name)] : [],
  );
};
const rel = (file) => path.relative(root, file).replaceAll('\\', '/');
// Static imports and re-exports (`import type` / `export type` skipped), side-effect imports and import().
const pattern =
  /(?:^|[;\n])\s*(?:import|export)\s+(type\s+)?(?:[^'"`;]*?\sfrom\s+)?['"]([^'"]+)['"]|\bimport\(\s*['"]([^'"]+)['"]\s*\)/g;

const problems = [];
for (const rule of rules)
  for (const file of files(rule.layer)) {
    const text = fs.readFileSync(file, 'utf8');
    for (const match of text.matchAll(pattern)) {
      if (match[1]) continue;
      const spec = match[2] ?? match[3];
      const at = match.index + match[0].search(/\b(import|export)\b/);
      const line = text.slice(0, at).split('\n').length;
      const where = `${rel(file)}:${line}`;
      if (spec.startsWith('.')) {
        const target = rel(path.resolve(path.dirname(file), spec));
        const hit = rule.folders.find((f) => target === f || target === f.replace(/\.ts$/, '') || target.startsWith(f + '/'));
        if (hit) problems.push(`${where} imports ${hit} (${spec})`);
      } else if (rule.packages(spec)) problems.push(`${where} imports ${spec}`);
    }
  }

if (problems.length) {
  console.error('Layer check failed (see docs/architecture/ARCHITECTURE.md):\n' + problems.join('\n'));
  process.exit(1);
}
