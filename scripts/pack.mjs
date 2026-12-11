// Package the Tauri build as a portable ZIP: the EXE, user documentation, license texts of
// everything compiled into it, and a SHA-256 file. Run `npm run pack` (it builds first).
//
// Third-party components:
// - Rust crates linked into the EXE: every package reachable from `raw-app` through normal
//   dependencies for the Windows x64 target (`cargo metadata`). Build scripts and dev-only crates
//   are not shipped and are left out.
// - npm packages bundled into the page by Vite.
// License files are copied from each package as published. Packages that publish none are listed
// as such rather than given a guessed text.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { cp, mkdir, readdir, readFile, rm, stat, utimes, writeFile } from 'node:fs/promises';
import { dirname, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const TARGET = 'x86_64-pc-windows-msvc';
const BUNDLED_NPM = ['react', 'react-dom', 'scheduler', '@tauri-apps/api'];
const LICENSE_FILE = /^(licen[cs]e|copying|notice|copyright|unlicense)([-._].*)?$/i;

const version = JSON.parse(await readFile(join(root, 'package.json'), 'utf8')).version;
const exe = join(root, 'target', 'release', 'RPG Asset Workbench.exe');
const release = join(root, 'release');
const name = `R-aW_RPG-asset-workbench-${version}-win-x64`;
const out = join(release, name);
const docs = join(out, 'Documentation');
// Never remove anything outside release/.
if (!out.startsWith(release + sep)) throw Error('Invalid release path');

await stat(exe).catch(() => {
  throw Error('Build first: npm run build');
});
await rm(out, { recursive: true, force: true });
await mkdir(docs, { recursive: true });
await cp(exe, join(out, 'RPG Asset Workbench.exe'));

// ---- user documentation ----
const copyDoc = async (source) => {
  await mkdir(dirname(join(docs, source)), { recursive: true });
  await cp(join(root, source), join(docs, source));
};
const readmes = [
  'README.md',
  'docs/user/README.zh-TW.md',
  'docs/user/README.zh-CN.md',
  'docs/user/README.ja.md',
];
const guides = [
  'docs/user/GUIDE.en.md',
  'docs/user/GUIDE.zh-TW.md',
  'docs/user/GUIDE.zh-CN.md',
  'docs/user/GUIDE.ja.md',
];
for (const f of [
  'LICENSE',
  ...readmes,
  ...guides,
  `docs/updates/UPDATE_${version}.md`,
  'resources/icon.png',
]) {
  await copyDoc(f);
}
for (const f of readmes) {
  const body = await readFile(join(docs, f), 'utf8');
  // Developer documentation is not part of the user package.
  await writeFile(
    join(docs, f),
    body.replace(/\s*·\s*\[[^\]]+\]\((?:\.\.\/|docs\/)README\.md\)/g, ''),
  );
}

// ---- third-party components ----
async function copyLicenses(dir, target) {
  const files = (await readdir(dir, { withFileTypes: true }))
    .filter((e) => e.isFile() && LICENSE_FILE.test(e.name))
    .map((e) => e.name)
    .toSorted();
  if (files.length) await mkdir(target, { recursive: true });
  for (const f of files) await cp(join(dir, f), join(target, f));
  return files;
}

const metadata = JSON.parse(
  execFileSync(
    'cargo',
    ['metadata', '--format-version', '1', '--locked', '--filter-platform', TARGET],
    {
      cwd: root,
      maxBuffer: 256 * 1024 * 1024,
      encoding: 'utf8',
    },
  ),
);
const packages = new Map(metadata.packages.map((p) => [p.id, p]));
const nodes = new Map(metadata.resolve.nodes.map((n) => [n.id, n]));
const start = metadata.packages.find((p) => p.name === 'raw-app').id;
const shipped = new Set([start]);
for (const queue = [start]; queue.length;) {
  for (const dep of nodes.get(queue.pop()).deps) {
    if (dep.dep_kinds.some((k) => k.kind === null) && !shipped.has(dep.pkg)) {
      shipped.add(dep.pkg);
      queue.push(dep.pkg);
    }
  }
}

const rows = [];
const missing = [];
const own = new Set(['raw-app', 'raw-core']);
const crates = [...shipped].map((id) => packages.get(id)).filter((p) => !own.has(p.name));
crates.sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));
for (const p of crates) {
  const folder = `${p.name}-${p.version}`;
  const files = await copyLicenses(
    dirname(p.manifest_path),
    join(docs, 'third-party', 'rust', folder),
  );
  if (!files.length && p.license_file) {
    const target = join(docs, 'third-party', 'rust', folder);
    await mkdir(target, { recursive: true });
    await cp(join(dirname(p.manifest_path), p.license_file), join(target, 'LICENSE'));
    files.push('LICENSE');
  }
  if (!files.length) missing.push(`${p.name} ${p.version}`);
  rows.push(
    `| ${p.name} | ${p.version} | ${p.license ?? p.license_file ?? '?'} | ${files.length ? `rust/${folder}/` : '—'} |`,
  );
}
for (const pkg of BUNDLED_NPM) {
  const dir = join(root, 'node_modules', ...pkg.split('/'));
  const manifest = JSON.parse(await readFile(join(dir, 'package.json'), 'utf8'));
  const folder = pkg.replace('/', '__');
  const files = await copyLicenses(dir, join(docs, 'third-party', 'npm', folder));
  if (!files.length) missing.push(`${pkg} ${manifest.version}`);
  rows.push(
    `| ${pkg} (npm) | ${manifest.version} | ${manifest.license} | ${files.length ? `npm/${folder}/` : '—'} |`,
  );
}

const notice = [
  '# Third-party notices',
  '',
  'R-aW is licensed under the MIT License with the Commons Clause (no selling the software); see LICENSE in this folder.',
  'The components below are compiled into RPG Asset Workbench.exe or bundled into its interface. License texts, as each package publishes them, are under third-party/.',
  'The page is shown by Microsoft Edge WebView2, which is part of Windows and is not distributed with this package.',
  '',
  '| Component | Version | Declared license | License files |',
  '|---|---|---|---|',
  ...rows,
  '',
];
const mpl = crates.filter((p) => /MPL/.test(p.license ?? ''));
if (mpl.length) {
  notice.push(
    'Components under the Mozilla Public License 2.0 are used unmodified. Their source code is available at:',
    '',
    ...mpl.map((p) => `- ${p.name} ${p.version}: https://crates.io/crates/${p.name}/${p.version}`),
    '',
  );
}
if (missing.length) {
  notice.push(
    'These packages publish no license file; their declared license (above) applies, and the standard text of that license is available from https://spdx.org/licenses/ :',
    '',
    ...missing.map((m) => `- ${m}`),
    '',
  );
}
await writeFile(join(docs, 'THIRD_PARTY_NOTICES.md'), notice.join('\n'));

// ---- archive ----
// Copies keep their source times, and some crates ship files dated 1970, which ZIP (from 1980)
// cannot store. Stamp everything with the packaging time.
const now = new Date();
for (const entry of await readdir(out, { recursive: true, withFileTypes: true })) {
  if (entry.isFile()) await utimes(join(entry.parentPath, entry.name), now, now);
}
const zip = join(release, `${name}.zip`);
await rm(zip, { force: true });
execFileSync(
  'powershell',
  [
    '-NoProfile',
    '-Command',
    "$ErrorActionPreference = 'Stop'; Compress-Archive -Path $env:RAW_PACK_SRC -DestinationPath $env:RAW_PACK_ZIP -CompressionLevel Optimal",
  ],
  { env: { ...process.env, RAW_PACK_SRC: out, RAW_PACK_ZIP: zip }, stdio: 'inherit' },
);
const hash = createHash('sha256')
  .update(await readFile(zip))
  .digest('hex');
await writeFile(`${zip}.sha256`, `${hash}  ${name}.zip\n`);
console.log(
  `${relative(root, zip)}  (${crates.length} crates, ${BUNDLED_NPM.length} npm packages, ${missing.length} without license files)`,
);
console.log(`SHA-256 ${hash}`);
