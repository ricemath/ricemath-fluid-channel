// Refuses, in the pages (README.md, README.md of each folder, docs/), a template mark `@@NAME@@`
// and a link to this repository whose path is not in the work tree.
// Code (fenced blocks and inline code spans) is left out: `f(x)[n](y)` in code is not a link.
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const REPO = 'https://github.com/ricemath/ricemath-fluid-channel/blob/main/';
const SKIP = new Set(['.git', 'target', 'vendor', 'node_modules']);

// Returns the page text with fenced code and inline code replaced by spaces (line breaks kept).
export function stripCode(text) {
  const blank = s => s.replace(/[^\n]/g, ' ');
  let out = text.replace(/^(`{3,}|~{3,})[^\n]*\n[\s\S]*?^\1[`~]*[^\n]*$/gm, blank);
  out = out.replace(/(`+)[^`\n]*?\1/g, blank);
  return out;
}

// Returns the faults of one page: { line, text } for each mark, and { line, text } for each bad link.
export function pageFaults(root, rel, text) {
  const faults = [];
  const plain = stripCode(text).split('\n');
  const source = text.split('\n');
  const pageDir = dirname(join(root, rel));
  plain.forEach((line, index) => {
    const shown = source[index].trim();
    for (const m of line.matchAll(/@@[A-Z][A-Z0-9_]*@@/g)) {
      faults.push({ line: index + 1, text: `template mark ${m[0]}: ${shown}` });
    }
    for (const m of line.matchAll(/\]\(([^)\s]+)(?:\s+"[^"]*")?\)/g)) {
      const target = m[1];
      let path;
      if (target.startsWith(REPO)) {
        path = target.slice(REPO.length);
      } else if (/^[a-z][a-z0-9+.-]*:/i.test(target) || target.startsWith('#')) {
        continue;
      } else {
        path = relative(root, resolve(pageDir, target));
        if (path.startsWith('..')) {
          faults.push({ line: index + 1, text: `link outside the repository ${target}: ${shown}` });
          continue;
        }
      }
      path = path.split('#')[0].split('?')[0].replace(/\/$/, '');
      if (path === '') continue;
      if (!existsSync(join(root, path))) {
        faults.push({ line: index + 1, text: `link to missing own file ${path}: ${shown}` });
      }
    }
  });
  return faults;
}

// Lists the pages: root README.md, docs/**/*.md, and README.md at any folder depth.
export function pagePaths(root) {
  const found = [];
  const walk = (dir, rel) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      if (SKIP.has(entry.name)) continue;
      const path = rel ? `${rel}/${entry.name}` : entry.name;
      if (entry.isDirectory()) walk(join(dir, entry.name), path);
      else if (entry.name === 'README.md' || (path.startsWith('docs/') && entry.name.endsWith('.md'))) {
        found.push(path);
      }
    }
  };
  walk(root, '');
  return found.sort();
}

export function checkRepo(root) {
  const errs = [];
  for (const rel of pagePaths(root)) {
    const text = readFileSync(join(root, rel), 'utf8');
    for (const f of pageFaults(root, rel, text)) errs.push(`${rel}:${f.line}: ${f.text}`);
  }
  return errs;
}

const entry = process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1];
if (entry) {
  const root = process.argv[2] ?? resolve(dirname(fileURLToPath(import.meta.url)), '..');
  const errs = checkRepo(root);
  for (const e of errs) console.error(e);
  if (errs.length) {
    console.error(`check_links: ${errs.length} fault(s)`);
    process.exit(1);
  }
  console.log('check_links: ok');
}
