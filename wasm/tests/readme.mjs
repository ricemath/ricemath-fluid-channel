// npm page test: node --test wasm/tests/readme.mjs
// Runs the first "## Example (Node)" code block of wasm/js/README.md on the built package (packed with
// npm pack and installed offline into a temporary folder, as wasm/tests/package.mjs does) and compares
// its output with the "// output:" comments. Also checks the section order and the links of the page.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdir, mkdtemp, readFile, rm, writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {after, test} from 'node:test';
import {fileURLToPath} from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const packageDir = join(root, 'wasm', 'js');
const run = (command, args, cwd) => execFileSync(command, args, {cwd, encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit']});
const readme = await readFile(join(packageDir, 'README.md'), 'utf8');

const sections = ['# @ricemath/fluid-channel', '## Install', '## Example (Node)', '## Example (browser)',
  '## Functions', '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];
const oldName = 'ricemath-fluid-channel-rust';

/** Heading lines of levels 1 and 2 outside fenced code blocks. */
function headings(text) {
  let fenced = false;
  return text.split('\n').filter(line => {
    if (line.startsWith('```')) fenced = !fenced;
    return !fenced && /^##? /u.test(line);
  });
}

/** One message for each line that names the old repository. */
const oldNameLines = text => text.split('\n').flatMap((line, index) =>
  line.includes(oldName) ? [`line ${index + 1} names ${oldName}: ${line}`] : []);

/** Targets of inline links, reference definitions, HTML links and URLs with a scheme. */
const links = text => [
  /\]\(\s*<?([^)\s>]*)/gu, /^\s*\[[^\]]+\]:\s*<?([^\s>]+)/gmu,
  /\b(?:href|src)\s*=\s*["']([^"']*)/gu, /\b([a-z][a-z0-9+.-]*:\/\/[^\s)>'"`]*)/giu,
].flatMap(pattern => [...text.matchAll(pattern)].map(match => match[1]));

let work = '';
after(async () => { if (work) await rm(work, {recursive: true, force: true}); });

test('the first Node example runs on the built package and prints the output of its comments', async () => {
  const section = readme.split('\n## Example (Node)\n')[1]?.split('\n## ')[0];
  assert(section, 'README has no "## Example (Node)" section');
  const code = section.match(/^```js\n([\s\S]*?)^```$/mu)?.[1];
  assert(code, '"## Example (Node)" has no js code block');
  const expected = [...code.matchAll(/^\/\/ output: (.*)$/gmu)].map(match => match[1]);
  assert(expected.length > 0, 'the example has no "// output:" comment');

  run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
  work = await mkdtemp(join(tmpdir(), 'fluid-channel-readme-'));
  const packDir = join(work, 'pack');
  await mkdir(packDir);
  const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', packDir], packageDir));
  const consumer = join(work, 'consumer');
  await mkdir(consumer);
  await writeFile(join(consumer, 'package.json'), '{"name": "consumer", "private": true, "type": "module"}\n');
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
    join(packDir, packed.filename)], consumer);
  await writeFile(join(consumer, 'example.mjs'), code);
  const actual = run(process.execPath, ['example.mjs'], consumer).trimEnd().split('\n');
  assert.deepEqual(actual, expected);
});

test('the sections are in order', () => {
  assert.deepEqual(headings(readme), sections);
});

test('every link starts with https://', () => {
  const found = links(readme);
  assert(found.length > 0, 'README has no link');
  for (const link of found) assert(link.startsWith('https://'), `link does not start with https://: ${link}`);
  assert.deepEqual(links('[a](docs/wasm.md)\n<http://example.org>'), ['docs/wasm.md', 'http://example.org']);
});

test('no line names the old repository, and a line that does is reported', () => {
  assert.deepEqual(oldNameLines(readme), []);
  assert.deepEqual(oldNameLines(`a\nsee ${oldName}\n`), [`line 2 names ${oldName}: see ${oldName}`]);
});

test('the Functions table names load and every member of the .d.ts Functions interface', async () => {
  const declarations = (await readFile(join(packageDir, 'fluid-channel.d.ts'), 'utf8'))
    .split('export interface Functions {')[1].split('\n}')[0];
  const members = [...declarations.matchAll(/^ {2}(\w+)\(/gmu)].map(match => match[1]);
  const table = readme.split('\n## Functions\n')[1].split('\n## ')[0]
    .split('\n').filter(line => line.startsWith('|')).join('\n');
  for (const name of ['load', ...members]) assert(table.includes(`\`${name}\``), `Functions table has no ${name}`);
});
