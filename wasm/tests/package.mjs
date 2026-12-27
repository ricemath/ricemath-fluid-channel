// npm package test: node --test wasm/tests/package.mjs [fixture_results.tsv]
// Runs wasm/build-npm.sh, packs wasm/js with npm pack, installs the tarball offline into a temporary
// folder, imports @ricemath/fluid-channel from there and replays one recorded fixture result with
// load() (no argument) and with load(bytes).
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {existsSync} from 'node:fs';
import {mkdir, mkdtemp, readFile, rm, writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {after, before, test} from 'node:test';
import {fileURLToPath, pathToFileURL} from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const packageDir = join(root, 'wasm', 'js');
const built = ['fluid-channel.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];
const run = (command, args, cwd) => execFileSync(command, args, {cwd, encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit']});

let work = '';
let packed;
let installed = '';
before(async () => {
  run('bash', [join(root, 'wasm', 'build-npm.sh')], root);
  work = await mkdtemp(join(tmpdir(), 'fluid-channel-npm-'));
  const packDir = join(work, 'pack');
  await mkdir(packDir);
  [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', packDir], packageDir));
  const consumer = join(work, 'consumer');
  await mkdir(consumer);
  await writeFile(join(consumer, 'package.json'), '{"name": "consumer", "private": true, "type": "module"}\n');
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
    join(packDir, packed.filename)], consumer);
  installed = join(consumer, 'node_modules', '@ricemath', 'fluid-channel');
});
after(async () => { if (work) await rm(work, {recursive: true, force: true}); });

/** First f64 row of the recorded results with status 0 and a scalar result. */
async function recordedRow() {
  const path = process.argv[2] ?? join(root, 'target', 'wasm', 'fixture_results.tsv');
  const text = existsSync(path) ? await readFile(path, 'utf8')
    : run('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-fluid-channel-wasm', '--example', 'fixture_results'], root);
  for (const line of text.split('\n')) {
    const [tag, precision, id, label, args, expected, status] = line.split('\t');
    if (tag === 'R' && precision === 'f64' && status === '0' && /^[0-9a-f]{16}$/u.test(expected ?? '')) {
      return {id: Number(id), label, args: args === '-' ? [] : args.split(',').map(fromBits), expected};
    }
  }
  assert.fail('no f64 row with status 0 in the recorded results');
}
const view = new DataView(new ArrayBuffer(8));
const fromBits = text => { view.setBigUint64(0, BigInt(`0x${text}`), true); return view.getFloat64(0, true); };
const bits = value => { view.setFloat64(0, value, true); return view.getBigUint64(0, true).toString(16).padStart(16, '0'); };

test('wasm/build-npm.sh writes the module and the licence files, and git ignores them', () => {
  for (const file of built) {
    assert(existsSync(join(packageDir, file)), `${file} missing after wasm/build-npm.sh`);
    run('git', ['check-ignore', '--quiet', join('wasm', 'js', file)], root);
  }
});

// The repository fields name the GitHub repository of the root Cargo.toml, and no file of the tarball
// names the old repository name.
const cargoField = async key => {
  const match = (await readFile(join(root, 'Cargo.toml'), 'utf8')).match(new RegExp(`^${key} = "([^"]+)"`, 'mu'));
  assert(match, `root Cargo.toml has no ${key}`);
  return match[1];
};

test('package.json names the repository, homepage, bugs and version of the root Cargo.toml', async () => {
  const pkg = JSON.parse(await readFile(join(packageDir, 'package.json'), 'utf8'));
  const repository = await cargoField('repository');
  assert.equal(pkg.repository?.url, `git+${repository}.git`, 'repository.url must be "git+" + root Cargo.toml repository + ".git"');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'repository.directory must be "wasm/js"');
  assert(pkg.homepage?.startsWith(repository), `homepage must start with the root Cargo.toml repository ${repository}`);
  assert(pkg.bugs?.url?.startsWith(repository), `bugs.url must start with the root Cargo.toml repository ${repository}`);
  assert(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'keywords must be a non-empty list');
  assert.equal(pkg.version, await cargoField('version'), 'version must equal the root Cargo.toml version');
});

test('no file of the tarball names the old repository ricemath-fluid-channel-rust', async () => {
  const extract = join(work, 'extract');
  await mkdir(extract);
  run('tar', ['-xzf', join(work, 'pack', packed.filename), '-C', extract], root);
  for (const file of packed.files.map(entry => entry.path)) {
    const text = await readFile(join(extract, 'package', file), 'latin1');
    assert(!text.includes('ricemath-fluid-channel-rust'), `${file} names ricemath-fluid-channel-rust`);
  }
});

test('the tarball lists the .wasm file and no file outside the "files" list', async () => {
  const pkg = JSON.parse(await readFile(join(packageDir, 'package.json'), 'utf8'));
  const paths = packed.files.map(file => file.path).sort();
  assert(paths.includes('fluid-channel.wasm'), 'tarball has no .wasm file');
  // npm always adds package.json.
  assert.deepEqual(paths, [...pkg.files, 'package.json'].sort(), 'tarball file list');
  assert.equal(packed.name, '@ricemath/fluid-channel');
  assert.equal(packed.version, pkg.version);
});

test('the npm package carries the root licence files byte-for-byte', async () => {
  for (const file of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.deepEqual(
      await readFile(join(installed, file)),
      await readFile(join(root, file)),
      `${file} differs from the root file`,
    );
  }
});

test('load() with no argument and load(bytes) give the recorded result', async () => {
  const row = await recordedRow();
  const wrapper = await import(pathToFileURL(join(installed, 'fluid-channel.js')).href);
  const viaFile = await wrapper.load();
  const name = viaFile.functionNames[row.id];
  assert.equal(bits(viaFile.f64.call(name, row.args)), row.expected, `${name} (${row.label}) with load()`);
  const bytes = await readFile(join(installed, 'fluid-channel.wasm'));
  const viaBytes = await wrapper.load(bytes);
  assert.equal(bits(viaBytes.f64.call(name, row.args)), row.expected, `${name} (${row.label}) with load(bytes)`);
  assert.equal(viaBytes.version, viaFile.version);
});
