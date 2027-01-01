// npm page test: node --test wasm/tests/readme.mjs
// Runs the Quick start programs and every function example of wasm/js/README.md on the built package (packed with
// npm pack and installed offline into a temporary folder, as wasm/tests/package.mjs does) and compares
// its output with the "// output:" comments. Also checks the section order and the links of the page.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {writeFileSync} from 'node:fs';
import {mkdir, mkdtemp, readFile, rm, writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {after, test} from 'node:test';
import {fileURLToPath} from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const packageDir = join(root, 'wasm', 'js');
const run = (command, args, cwd) => execFileSync(command, args, {cwd, encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit']});
const readme = await readFile(join(packageDir, 'README.md'), 'utf8');

const sections = ['# @ricemath/fluid-channel, for JavaScript and TypeScript', '## Install', '## Quick start',
  '## Functions', '## Errors', '## Number types', '## Measured inputs and uncertainty', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];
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

/** Pairs of a js block and the text block after it, for each "### " function section of "## Functions". */
function functionExamples() {
  const functions = readme.split('\n## Functions\n')[1].split('\n## ')[0];
  return functions.split('\n### ').slice(1).map(part => {
    const match = part.match(/^```js\n([\s\S]*?)^```\n\n```text\n([\s\S]*?)^```$/mu);
    assert(match, `no example in the section ${part.split('\n')[0]}`);
    return {name: part.split('\n')[0], code: match[1], expected: match[2]};
  });
}

test('every Quick start program and every function example runs on the built package and prints the page output', async () => {
  const quick = readme.split('\n## Quick start\n')[1].split('\n## ')[0];
  const programs = [...quick.matchAll(/^```js\n([\s\S]*?)^```$/gmu)].map(match => match[1])
    .filter(code => /^\s*\/\/ output: /mu.test(code));
  assert.equal(programs.length, 2, 'Quick start needs the Node program and the error program');
  const setup = readme.split('\n## Functions\n')[1].match(/^```js\n([\s\S]*?)^```$/mu)?.[1];
  assert(setup, '"## Functions" has no set-up js block');
  const examples = functionExamples();
  assert(examples.length >= 40, `only ${examples.length} function examples`);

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

  programs.forEach((code, index) => {
    const expected = [...code.matchAll(/^\s*\/\/ output: (.*)$/gmu)].map(match => match[1]);
    writeFileSync(join(consumer, `quick${index}.mjs`), code);
    const actual = run(process.execPath, [`quick${index}.mjs`], consumer).trimEnd().split('\n');
    assert.deepEqual(actual, expected);
  });

  const script = `${setup}${examples.map((example, index) => `console.log('@@${index}');\n${example.code}`).join('')}`;
  writeFileSync(join(consumer, 'functions.mjs'), script);
  const output = run(process.execPath, ['functions.mjs'], consumer).split(/^@@\d+\n/mu).slice(1);
  assert.equal(output.length, examples.length);
  examples.forEach((example, index) => assert.equal(output[index], example.expected, example.name));
  const numberSection = readme.split('\n## Number types\n')[1].split('\n## ')[0];
  const numberCode = numberSection.match(/^```js\n([\s\S]*?)^```$/mu)?.[1];
  assert(numberCode, 'Number types needs an executable example');
  const expectedNumbers = [...numberCode.matchAll(/\/\/ output: (.*)$/gmu)].map(match => match[1]);
  assert(expectedNumbers.length >= 5, 'examples of every number form');
  writeFileSync(join(consumer, 'numbers.mjs'), numberCode);
  assert.deepEqual(run(process.execPath, ['numbers.mjs'], consumer).trimEnd().split('\n'), expectedNumbers);

});

test('the sections are in order', () => {
  assert.deepEqual(headings(readme), sections);
});

test('every link starts with https:// or is a # link inside the page', () => {
  const found = links(readme);
  assert(found.length > 0, 'README has no link');
  for (const link of found) assert(link.startsWith('https://') || link.startsWith('#'), `link does not start with https:// or #: ${link}`);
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
  const table = readme.split('\n## Functions\n')[1].split('\n## ')[0];
  // Number-form suffixes are documented together in Number types.
  for (const name of ['load', ...members.filter(name => !/(F32|Ratio|I64)$/u.test(name))]) assert(table.includes(`\`${name}`), `Functions section has no ${name}`);
});
