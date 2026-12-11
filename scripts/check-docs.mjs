// Doc link check: relative links in the given Markdown files must point to files that exist.
// Usage: node scripts/check-docs.mjs <file.md>…  (the pre-commit hook passes the staged ones).
// Anchors are not checked; external links (http, mailto) are skipped.
import fs from 'node:fs';
import path from 'node:path';

const problems = [];
for (const file of process.argv.slice(2)) {
  if (!fs.existsSync(file)) continue;
  const text = fs.readFileSync(file, 'utf8').replace(/```[\s\S]*?```/g, '');
  for (const match of text.matchAll(/\]\(([^)\s]+)(?:\s+"[^"]*")?\)/g)) {
    const target = decodeURI(match[1].split('#')[0]);
    if (!target || /^[a-z]+:/i.test(target)) continue;
    if (!fs.existsSync(path.resolve(path.dirname(file), target))) {
      const line = text.slice(0, match.index).split('\n').length;
      problems.push(`${file}:${line} → ${match[1]}`);
    }
  }
}
if (problems.length) {
  console.error(`Broken links:\n${problems.join('\n')}`);
  process.exit(1);
}
