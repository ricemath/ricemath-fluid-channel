// Tests of tools/check_links.mjs: a template mark and a link to a missing own file each fail;
// code (fenced and inline) is not checked; the repository itself passes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { checkRepo, pageFaults, stripCode } from '../tools/check_links.mjs';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');

function tree(files) {
  const root = mkdtempSync(join(tmpdir(), 'check-links-'));
  for (const [rel, text] of Object.entries(files)) {
    mkdirSync(dirname(join(root, rel)), { recursive: true });
    writeFileSync(join(root, rel), text);
  }
  return root;
}

const REPO = 'https://github.com/ricemath/ricemath-fluid-channel/blob/main/';

test('a template mark in a page is a fault', () => {
  const root = tree({ 'README.md': '# t\n\nSee @@NAME@@ here.\n', 'docs/a.md': 'ok\n' });
  const errs = checkRepo(root);
  assert.equal(errs.length, 1);
  assert.match(errs[0], /^README\.md:3: template mark @@NAME@@/);
});

test('a link to a missing own file is a fault, by relative path and by repository URL', () => {
  const root = tree({
    'README.md': `# t\n\n[a](${REPO}docs/missing.md) and [b](docs/nothere.md)\n`,
    'docs/have.md': 'x\n',
  });
  const errs = checkRepo(root);
  assert.equal(errs.length, 2);
  assert.match(errs[0], /missing own file docs\/missing\.md/);
  assert.match(errs[1], /missing own file docs\/nothere\.md/);
});

test('a link to an existing own file and an external link pass', () => {
  const root = tree({
    'README.md': `# t\n\n[a](${REPO}docs/have.md#top) [b](docs/have.md) [c](https://example.org/x) [d](#sec)\n`,
    'docs/have.md': 'x\n',
  });
  assert.deepEqual(checkRepo(root), []);
});

test('code is left out: fenced blocks and inline code are not links or marks', () => {
  const text = [
    '# t',
    '',
    'Call `f(x)[n](y)` in code, and `@@NAME@@` too.',
    '',
    '```',
    '[bad](docs/gone.md) @@NAME@@',
    '```',
    '',
  ].join('\n');
  assert.deepEqual(pageFaults(tree({}), 'README.md', text), []);
  assert.doesNotMatch(stripCode(text), /@@|gone/);
});

test('the repository pages pass the check', () => {
  assert.deepEqual(checkRepo(ROOT), []);
});
