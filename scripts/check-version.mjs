// Version check: every place the release rules in AGENTS.md list must carry package.json's version.
// Run by .githooks/pre-commit; `node scripts/check-version.mjs` checks by hand.
import fs from 'node:fs';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..');
const read = (file) => fs.readFileSync(path.join(root, file), 'utf8');
const version = JSON.parse(read('package.json')).version;
const problems = [];
const expect = (ok, message) => ok || problems.push(message);

const lock = JSON.parse(read('package-lock.json'));
expect(lock.version === version, `package-lock.json version is ${lock.version}`);
expect(
  lock.packages?.['']?.version === version,
  `package-lock.json packages[""] version is ${lock.packages?.['']?.version}`,
);
if (fs.existsSync(path.join(root, 'Cargo.toml'))) {
  const cargo = /\[workspace\.package\][^[]*?version\s*=\s*"([^"]+)"/.exec(read('Cargo.toml'))?.[1];
  expect(cargo === version, `Cargo.toml workspace version is ${cargo}`);
}
for (const file of [
  'README.md',
  'docs/user/README.zh-TW.md',
  'docs/user/README.zh-CN.md',
  'docs/user/README.ja.md',
]) {
  const text = read(file);
  expect(text.includes(`**${version}**`), `${file} does not state **${version}**`);
  expect(text.includes(`UPDATE_${version}.md`), `${file} does not link UPDATE_${version}.md`);
}
expect(read('docs/README.md').includes(version), `docs/README.md does not mention ${version}`);
expect(read('AGENTS.md').includes(version), `AGENTS.md does not mention ${version}`);
expect(
  fs.existsSync(path.join(root, `docs/updates/UPDATE_${version}.md`)),
  `docs/updates/UPDATE_${version}.md is missing`,
);
expect(
  read('docs/CHANGELOG.md').includes(`| ${version} |`),
  `docs/CHANGELOG.md has no row for ${version}`,
);

if (problems.length) {
  console.error(
    `Version ${version} is not in sync (see AGENTS.md, 升版與提交規則):\n` + problems.join('\n'),
  );
  process.exit(1);
}
