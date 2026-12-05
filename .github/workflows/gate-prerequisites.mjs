import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = ['c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'nm', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'prove',
  'python3', 'ruff', 'rustup', 'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc'];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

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

const repoRoot = fileURLToPath(new URL('../../', import.meta.url));
const releaseStep = 'step "release files: CITATION.cff and .zenodo.json"';

function gateSection(stepName) {
  const at = gate.indexOf(stepName);
  assert.notEqual(at, -1, `gate must contain ${stepName}`);
  return gate.slice(at + stepName.length).split('\nstep ')[0];
}

function runSection(section, cwd) {
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${section}`], {
    cwd, encoding: 'utf8', timeout: 10000,
  });
}

function releaseFixture(t, mutate) {
  const root = mkdtempSync(join(tmpdir(), 'gate-release-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  writeFileSync(join(root, 'CITATION.cff'), readFileSync(join(repoRoot, 'CITATION.cff')));
  writeFileSync(join(root, '.zenodo.json'), readFileSync(join(repoRoot, '.zenodo.json')));
  mutate(root);
  return root;
}

function appendCitation(directory, line) {
  const path = join(directory, 'CITATION.cff');
  const text = readFileSync(path, 'utf8').replace(/\s*$/, '');
  writeFileSync(path, `${text}\n${line}\n`);
}

function editZenodo(directory, edit) {
  const path = join(directory, '.zenodo.json');
  const data = JSON.parse(readFileSync(path, 'utf8'));
  edit(data);
  writeFileSync(path, `${JSON.stringify(data, null, 2)}\n`);
}

function assertReleaseFails(root, field) {
  const result = runSection(gateSection(releaseStep), root);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, new RegExp(field));
  assert.doesNotMatch(result.stdout + result.stderr, /GATE GREEN/);
}

test('release files: real CITATION.cff and .zenodo.json pass', () => {
  const section = gateSection(releaseStep);
  assert.match(section, /python3 -I/);
  const result = runSection(section, repoRoot);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('release files: a filled doi in .zenodo.json fails', t => {
  const root = releaseFixture(t, directory => {
    editZenodo(directory, data => {
      data.doi = '10.5281/zenodo.1';
    });
  });
  assertReleaseFails(root, 'doi');
});

test('release files: a filled doi in CITATION.cff fails', t => {
  const root = releaseFixture(t, directory => {
    appendCitation(directory, 'doi: "10.5281/zenodo.1"');
  });
  assertReleaseFails(root, 'doi');
});

test('release files: an empty doi string in CITATION.cff passes', t => {
  const root = releaseFixture(t, directory => {
    appendCitation(directory, 'doi: ""');
  });
  const result = runSection(gateSection(releaseStep), root);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('release files: a filled creator orcid in .zenodo.json fails', t => {
  const root = releaseFixture(t, directory => {
    editZenodo(directory, data => {
      data.creators[0].orcid = '0000-0001-2345-6789';
    });
  });
  assertReleaseFails(root, 'orcid');
});

test('release files: a filled publication_date in .zenodo.json fails', t => {
  const root = releaseFixture(t, directory => {
    editZenodo(directory, data => {
      data.publication_date = '2026-12-04';
    });
  });
  assertReleaseFails(root, 'publication_date');
});

test('release files: a filled date-released in CITATION.cff fails', t => {
  const root = releaseFixture(t, directory => {
    appendCitation(directory, 'date-released: "2026-12-04"');
  });
  assertReleaseFails(root, 'date-released');
});

test('release files: a filled orcid in CITATION.cff fails', t => {
  const root = releaseFixture(t, directory => {
    appendCitation(directory, '    orcid: "0000-0001-2345-6789"');
  });
  assertReleaseFails(root, 'orcid');
});

test('ci workflow runs the gate on push and pull request with pinned actions', () => {
  const text = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(text, /^name: gate$/m);
  assert.match(text, /^on: \[push, pull_request\]$/m);
  assert.match(text, /^permissions:\n  contents: read$/m);
  assert.match(text, /runs-on: ubuntu-24\.04/);
  assert.match(text, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt/);
  assert.match(text, /rustup default 1\.100\.1/);
  assert.doesNotMatch(text, /dtolnay\/rust-toolchain/);
  assert.match(text, /bash \.github\/workflows\/gate-setup\.sh/);
  assert.match(text, /node --test \.github\/workflows\/gate-prerequisites\.mjs/);
  assert.match(text, /nice -n 10 tools\/gate\.sh/);
  assert.match(text, /node-version: 22/);
  assert.match(text, /go-version: '1\.26\.11'/);
  assert.match(text, /cache: false/);
  const uses = text.split('\n').filter(line => /^\s*(?:-\s*)?uses:/.test(line));
  assert.deepEqual(uses, [
    '      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2',
    '      - uses: actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4.4.0',
    '      - uses: actions/setup-go@0a12ed9d6a96ab950c8f026ed9f722fe0da7ef32 # v5.0.2',
  ]);
  const pinStep = 'step "workflow actions are pinned by full commit hash"';
  const result = runSection(gateSection(pinStep), repoRoot);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('gate-setup installs prerequisite tools and fetches locked crates', () => {
  const text = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
  const needles = [
    'sudo apt-get install -y binutils build-essential clang-tidy cppcheck libffi-platypus-perl liboctave-dev libperl-critic-perl libtest2-suite-perl octave perltidy gcc-mingw-w64-x86-64 wine',
    'rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu',
    'sudo npm install --global typescript@5.9.3',
    'python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0',
    'python3 -m pip install --user --break-system-packages miss_hit==0.9.44',
    'go install mvdan.cc/gofumpt@v0.8.0',
    'go install golang.org/x/tools/cmd/goimports@v0.31.0',
    'go install honnef.co/go/tools/cmd/staticcheck@v0.8.2',
    'go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0',
    'cargo fetch --locked',
    'cargo fetch --locked --manifest-path capi/Cargo.toml',
  ];
  for (const needle of needles) assert.ok(text.includes(needle), needle);
});
