import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = ['c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'nm', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'prove',
  'python3', 'ruff', 'rustup', 'staticcheck', 'tsc'];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];

function sandbox(t) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(join(root, 'tools'));
  mkdirSync(join(root, 'bin'));
  writeFileSync(join(root, 'tools/gate.sh'), gate);
  symlinkSync('/usr/bin/dirname', join(root, 'bin/dirname'));
  return root;
}

function prerequisiteRun(t, { missing, missingTarget, rustupFails, module, component } = {}) {
  const root = sandbox(t);
  for (const tool of tools) {
    if (tool === missing) continue;
    let body = 'exit 0';
    if (tool === 'cargo') body = `
if [ "$2" = --version ]; then
  [ "$1" != '${component ?? ''}' ] || exit 9
  exit 0
fi
printf 'unexpected cargo invocation\\n' >&2
exit 73`;
    if (tool === 'rustup') body = rustupFails ? 'exit 9' :
      `printf '%s\\n' ${targets.filter(target => target !== missingTarget).join(' ')}`;
    if (tool === 'perl' && module?.startsWith('Perl')) {
      body = `[ "$1" != '-M${module.slice(5)}' ]`;
    }
    if (tool === 'python3' && module === 'Python pytest') body = 'exit 9';
    const path = join(root, 'bin', tool);
    writeFileSync(path, `#!/bin/bash\n${body}\n`);
    chmodSync(path, 0o755);
  }
  return spawnSync('/bin/bash', ['tools/gate.sh'], {
    cwd: root, env: { HOME: root, PATH: join(root, 'bin') }, encoding: 'utf8', timeout: 5000,
  });
}

function failsBeforeBuild(result, message) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, t => {
    failsBeforeBuild(prerequisiteRun(t, { missing: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`missing target ${target} fails`, t => {
    failsBeforeBuild(prerequisiteRun(t, { missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('rustup failure is reported', t => {
  failsBeforeBuild(prerequisiteRun(t, { rustupFails: true }), 'cannot list installed Rust targets');
});
for (const module of ['Perl FFI::Platypus', 'Perl Test2::V0', 'Python pytest']) {
  test(`missing ${module} is reported`, t => {
    failsBeforeBuild(prerequisiteRun(t, { module }), `required ${module.split(' ')[0]} module ${module.split(' ')[1]} is missing`);
  });
}
for (const component of ['fmt', 'clippy']) {
  test(`missing ${component} component is reported`, t => {
    failsBeforeBuild(prerequisiteRun(t, { component }),
      `required Rust component ${component === 'fmt' ? 'rustfmt' : 'clippy'} is missing`);
  });
}

test('all prerequisites allow the gate to reach cargo', t => {
  const result = prerequisiteRun(t);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(result.stdout + result.stderr, /gate: ERROR:|SKIPPED|GATE GREEN/);
});

const pinStep = 'step "workflow actions are pinned by full commit hash"';
for (const [label, line, status] of [
  ['unpinned', '      - uses: actions/checkout@v4', 1],
  ['pinned', `      - uses: actions/checkout@${'a'.repeat(40)} # v4`, 0],
  ['local action', '      - uses: ./local-action', 1],
  ['missing tag', `      - uses: actions/checkout@${'a'.repeat(40)}`, 1],
  ['short hash', `      - uses: actions/checkout@${'a'.repeat(39)} # v4`, 1],
  ['no workflows', null, 0],
]) {
  test(`workflow pin check: ${label}`, t => {
    const root = sandbox(t);
    mkdirSync(join(root, '.github/workflows'), { recursive: true });
    if (line !== null) writeFileSync(join(root, '.github/workflows/ci.yml'), `${line}\n`);
    assert.ok(gate.includes(pinStep), 'gate must contain workflow pin step');
    const section = gate.slice(gate.indexOf(pinStep) + pinStep.length).split('\nstep ')[0];
    const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${section}`], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, status, result.stdout + result.stderr);
  });
}

test('only repository-file guards can skip checks', () => {
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|CGO_ENABLED=0 go test/);
  const skips = gate.split('\n').filter(line => line.includes('SKIPPED:'));
  assert.equal(skips.length, 2);
  for (const line of skips) assert.match(line, /SKIPPED: no (?:C|JavaScript) files/);
});
