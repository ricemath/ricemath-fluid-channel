import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync, copyFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = ['c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'fpm', 'g++', 'gcc', 'gfortran', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'nm', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'prove',
  'python3', 'R', 'Rscript', 'ruff', 'rustup', 'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc'];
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
  assert.equal(skips.length, 5);
  for (const line of skips) assert.match(line, /SKIPPED: (?:no (?:C|JavaScript) files|excel\/[a-z./]+ does not exist yet)/);
});

const repoRoot = fileURLToPath(new URL('../../', import.meta.url));
const releaseStep = 'step "release files: CITATION.cff and .zenodo.json"';

for (const [label, native, capi, valid, status, message] of [
  ['large valid wheel', true, true, true, 0, null],
  ['missing native module', false, true, true, 1, /has no pyo3 module/],
  ['missing C library', true, false, true, 1, /has no C library/],
  ['invalid archive', true, true, false, 1, /has no pyo3 module/],
]) {
  test(`wheel contents: ${label}`, t => {
    // Given a wheel, when the gate checks its contents, then it drains output and rejects missing libraries.
    const root = sandbox(t);
    const wheel = join(root, 'test.whl');
    // The gate compares the wheel's licence files with the root files, so the sandbox holds copies of them.
    const licences = ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];
    for (const name of licences) copyFileSync(join(repoRoot, name), join(root, name));
    const created = spawnSync('python3', ['-I', '-c', `
import sys
import zipfile
licences = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]
with zipfile.ZipFile(sys.argv[1], "w") as wheel:
    if sys.argv[2] == "true":
        wheel.writestr("pyrmathfluidchannel/_native_pyo3.abi3.so", b"")
    if sys.argv[3] == "true":
        wheel.writestr("pyrmathfluidchannel/_lib/libricemath_fluid_channel_capi.so", b"")
    for name in licences:
        with open(name, "rb") as source:
            wheel.writestr("pyrmathfluidchannel/" + name, source.read())
    for index in range(2000):
        wheel.writestr(f"padding/{index:04d}/" + "x" * 100, b"")
`, wheel, String(native), String(capi)], { encoding: 'utf8', timeout: 5000, cwd: root });
    assert.equal(created.status, 0, created.stderr);
    if (!valid) writeFileSync(wheel, 'invalid archive');
    const start = gate.indexOf('  python3 -m zipfile -l');
    const end = gate.indexOf('  python3 -m venv', start);
    assert.ok(start >= 0 && end > start, 'gate must check wheel contents before installation');
    const result = runSection(`
fail() { printf '%s\\n' "$*" >&2; exit 1; }
WHEELS=("${wheel}")
${gate.slice(start, end)}`, root);
    assert.equal(result.error, undefined);
    assert.equal(result.status, status, result.stdout + result.stderr);
    assert.doesNotMatch(result.stderr, /BrokenPipeError/);
    if (message) assert.match(result.stderr, message);
  });
}

test('standalone Go copy preserves archive bytes through a text command transport', t => {
  // Given a text-only command transport, when copying Go, then all tracked module files survive.
  const root = sandbox(t);
  const step = 'step "Go: the module alone (a copy of go/ outside the repository)"';
  const section = gateSection(step).split('(cd "$tmp/go"')[0];
  const result = runSection(`
mktemp() { printf '%s\\n' '${root}'; }
git() {
  case "$*" in
    *--output=*) command git "$@" ;;
    *) printf 'binary stdout is unavailable\\n' ;;
  esac
}
${section}`, repoRoot);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  for (const path of ['go.mod', 'testdata/fixtures/values.tsv', 'testdata/fixtures/values_f32.tsv']) {
    assert.deepEqual(readFileSync(join(root, 'go', path)), readFileSync(join(repoRoot, 'go', path)));
  }
});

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
  assert.match(text, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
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
    '      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1',
    '      - uses: actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7.2.0',
    '      - uses: actions/setup-go@d8cbb8045d7f43706b9177cceb36c1f91a6644d5 # v7.1.0',
  ]);
  const pinStep = 'step "workflow actions are pinned by full commit hash"';
  const result = runSection(gateSection(pinStep), repoRoot);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('gate-setup installs prerequisite tools and fetches locked crates', () => {
  const text = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
  const needles = [
    'sudo apt-get install -y --no-install-recommends python3-pip python3-venv binutils build-essential clang-tidy cppcheck libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl octave perltidy gcc-mingw-w64-x86-64 wine',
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
    'python3 -m pip install --user --break-system-packages maturin==1.9.4 PyYAML==6.0.2',
    'cargo fetch --locked --manifest-path python/pyo3/Cargo.toml',
  ];
  for (const needle of needles) assert.ok(text.includes(needle), needle);
});

const packageStep = 'step "crates.io package: file list and size"';

function packageRun(t, list, status = 0) {
  const root = mkdtempSync(join(tmpdir(), 'gate-package-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(join(root, 'bin'));
  writeFileSync(join(root, 'list.txt'), list.map(path => `${path}\n`).join(''));
  writeFileSync(join(root, 'bin/cargo'), `#!/bin/sh\ncat "${join(root, 'list.txt')}"\nexit ${status}\n`);
  chmodSync(join(root, 'bin/cargo'), 0o755);
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${gateSection(packageStep)}`], {
    cwd: root, encoding: 'utf8', timeout: 10000,
    env: { ...process.env, PATH: `${join(root, 'bin')}:${process.env.PATH}` },
  });
}

function repositoryList() {
  const listed = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
    cwd: repoRoot, encoding: 'utf8', timeout: 30000,
  });
  assert.equal(listed.status, 0, listed.stderr);
  return listed.stdout.split('\n').filter(line => line !== '');
}

test('crates.io package: the list of this repository passes', t => {
  const result = packageRun(t, repositoryList());
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test('crates.io package: an extra path fails and is named', t => {
  const result = packageRun(t, [...repositoryList(), 'tools/gate.sh']);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /path not allowed in the package: tools\/gate\.sh/);
});

test('crates.io package: a list without LICENSE-MIT fails', t => {
  const result = packageRun(t, repositoryList().filter(path => path !== 'LICENSE-MIT'));
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /required file not in the package: LICENSE-MIT/);
});

test('crates.io package: a failing cargo fails', t => {
  const result = packageRun(t, ['Cargo.toml'], 1);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /cargo package --list failed/);
});

function checkReleaseWorkflow(text) {
  assert.match(text, /^name: release$/m);
  assert.match(text, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m);
  assert.doesNotMatch(text, /pull_request|schedule|branches/);
  assert.doesNotMatch(text, /secrets\./);
  assert.match(text, /^permissions:\n  contents: read\n/m);
  const jobs = text.split(/^ {2}(?=[a-z-]+:\n)/m);
  const publish = jobs.find(job => job.startsWith('publish-crate:'));
  const check = jobs.find(job => job.startsWith('check:'));
  assert.ok(publish && check);
  assert.match(publish, /needs: check/);
  assert.match(publish, /if: startsWith\(github\.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: crates-io/);
  assert.match(publish, /^ {6}id-token: write$/m);
  assert.doesNotMatch(check, /id-token/);
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.match(publish, /id: exists/);
  assert.match(publish, /crates-io-auth-action@[0-9a-f]{40} # v\S+/);
  assert.match(publish, /CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo package --locked/);
  for (const line of text.split('\n').filter(line => /^\s*(?:-\s*)?uses:/.test(line))) {
    assert.match(line, /@[0-9a-f]{40} # \S+$/, line);
  }
}

test('release workflow: trusted publishing, tag trigger, pinned actions, no secret', () => {
  // Given the release workflow, when checked, then it uses OpenID Connect and no stored secret.
  checkReleaseWorkflow(readFileSync(new URL('./release.yml', import.meta.url), 'utf8'));
});

test('release workflow: a stored secret or a check job that runs the gate is rejected', () => {
  // Given a valid workflow, when a secret reference or the gate is added, then checking fails.
  const text = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
  checkReleaseWorkflow(text);
  const secretStep = text + '      - name: Other step\n        run: echo ${{ secrets.CARGO_REGISTRY_TOKEN }}\n';
  const gateStep = text.replace('      - run: cargo package --locked\n',
    '      - run: nice -n 10 tools/gate.sh\n      - run: cargo package --locked\n');
  assert.notEqual(gateStep, text);
  assert.throws(() => checkReleaseWorkflow(secretStep), /secrets\./);
  assert.throws(() => checkReleaseWorkflow(gateStep), /tools/);
});

test('release workflow: id-token moved to the check job is rejected', () => {
  // Given a valid workflow, when id-token: write moves into the check job, then checking fails.
  const text = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
  checkReleaseWorkflow(text);
  const moved = text.replace('      contents: read\n      id-token: write\n', '      contents: read\n')
    .replace('  check:\n    runs-on: ubuntu-24.04\n', '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n');
  assert.notEqual(moved, text);
  assert.throws(() => checkReleaseWorkflow(moved), /id-token/);
});

test('release workflow: removing the crates-io environment is rejected', () => {
  // Given a valid workflow, when the environment line is removed, then checking fails.
  const text = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
  checkReleaseWorkflow(text);
  const noEnvironment = text.replace('    environment: crates-io\n', '');
  assert.notEqual(noEnvironment, text);
  assert.throws(() => checkReleaseWorkflow(noEnvironment), /environment: crates-io/);
});

// Tools that the runner image ubuntu-24.04 has already.
const imageTools = ['c++', 'cargo', 'cc', 'g++', 'gcc', 'go', 'node', 'nm', 'perl', 'prove',
  'python3', 'rustup'];
const setupText = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
const installedBySetup = {
  'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck', gofumpt: 'mvdan.cc/gofumpt',
  goimports: 'golang.org/x/tools/cmd/goimports', 'golangci-lint': 'github.com/golangci/golangci-lint/v2/cmd/golangci-lint',
  mh_lint: 'miss_hit==', mh_metric: 'miss_hit==', mh_style: 'miss_hit==',
  mkoctfile: 'octave-dev', octave: 'octave', perlcritic: 'libperl-critic-perl',
  perltidy: 'perltidy', ruff: 'ruff==', staticcheck: 'honnef.co/go/tools/cmd/staticcheck',
  tsc: 'typescript', wine: 'wine', 'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64',
  gfortran: 'gfortran', fpm: 'fortran-fpm', R: 'r-base-core', Rscript: 'r-base-core', maturin: 'maturin==', yaml: 'PyYAML==', pytest: 'pytest==',
};
const gateNeeds = [...tools, 'maturin', 'yaml', 'pytest', 'FFI::Platypus', 'Test2::V0'];
installedBySetup['FFI::Platypus'] = 'libffi-platypus-perl';
installedBySetup['Test2::V0'] = 'libtest2-suite-perl';

function requireSetupTool(text, tool) {
  if (imageTools.includes(tool)) return;
  const needle = installedBySetup[tool];
  assert.ok(needle, `tool ${tool} has no entry in the setup list`);
  const tokens = text.split('\n').filter(line => /\binstall\b/.test(line) && !line.startsWith('#'))
    .flatMap(line => line.split(/\s+/));
  assert.ok(tokens.some(token => token === needle || token.startsWith(`${needle}@`)
    || (needle.endsWith('==') && token.startsWith(needle))),
  `gate-setup.sh does not install ${tool}`);
}

for (const tool of gateNeeds) {
  test(`setup provides tool ${tool}`, () => {
    // Given a gate dependency, when setup is checked, then its install command is present.
    requireSetupTool(setupText, tool);
  });
}

test('every tool of the gate loop is known to this test', () => {
  const loop = gate.match(/for tool in ([^;]*); do/)[1].replace(/\\\n/g, ' ').split(/\s+/).filter(Boolean);
  for (const tool of loop) assert.ok(tools.includes(tool), `tool ${tool} missing in tools`);
  assert.ok(gate.includes('command -v maturin'), 'gate must check maturin');
});

test('setup fetches every Cargo.lock of the repository', () => {
  const listed = spawnSync('git', ['ls-files', '--', 'Cargo.lock', '*/Cargo.lock'], {
    cwd: repoRoot, encoding: 'utf8' });
  assert.equal(listed.status, 0, listed.stderr);
  for (const lock of listed.stdout.split('\n').filter(Boolean)) {
    const dir = lock.slice(0, -'Cargo.lock'.length);
    const want = dir === '' ? 'cargo fetch --locked\n' : `cargo fetch --locked --manifest-path ${dir}Cargo.toml`;
    assert.ok(setupText.includes(want), `gate-setup.sh does not fetch ${lock}`);
  }
});

for (const tool of gateNeeds.filter(tool => !imageTools.includes(tool))) {
  test(`setup without ${tool} fails and names it`, () => {
    // Given a removed install, when prerequisites are checked, then the missing tool is named.
    const needle = installedBySetup[tool];
    const changed = setupText.replaceAll(needle, 'removed-package');
    assert.throws(() => requireSetupTool(changed, tool), {
      message: `gate-setup.sh does not install ${tool}`,
    });
  });
}

for (const target of targets) {
  test(`setup installs Rust target ${target}`, () => {
    // Given a Rust target used by the gate, when setup is checked, then it adds the target.
    const line = setupText.split('\n').find(line => line.startsWith('rustup target add '));
    assert.ok(line?.split(/\s+/).includes(target), `setup does not add ${target}`);
  });
}

test('setup installs Python wheel prerequisites', () => {
  // Given wheel creation and installation, when setup is checked, then pip and venv are available.
  assert.match(setupText, /^sudo apt-get update$/m);
  assert.match(setupText, /^sudo apt-get install .*--no-install-recommends.*\bpython3-pip\b.*\bpython3-venv\b/m);
});

for (const custom of [false, true]) {
  test(`setup installs Excel lint tools in the ${custom ? 'configured' : 'default'} directory`, t => {
    // Given an empty runner, when setup runs, then Excel's tools share the gate's external prefix.
    const root = sandbox(t);
    mkdirSync(join(root, '.github/workflows'), { recursive: true });
    writeFileSync(join(root, '.github/workflows/gate-setup.sh'), setupText);
    for (const tool of ['sudo', 'rustup', 'python3', 'go', 'cargo', 'npm']) {
      const path = join(root, 'bin', tool);
      writeFileSync(path, `#!/bin/bash\n${tool === 'npm' ? 'printf "npm-arg:%s\\n" "$@"' : 'exit 0'}\n`);
      chmodSync(path, 0o755);
    }
    const env = { HOME: root, PATH: `${join(root, 'bin')}:/usr/bin:/bin` };
    const prefix = custom ? join(root, 'custom-tools') : join(root, '.local/share/ricemath-js-tools');
    if (custom) env.RICEMATH_JS_TOOLS = prefix;
    const result = spawnSync('/bin/bash', ['.github/workflows/gate-setup.sh'], {
      cwd: root, env, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    const args = result.stdout.split('\n').filter(line => line.startsWith('npm-arg:'))
      .map(line => line.slice('npm-arg:'.length));
    assert.equal(args[args.indexOf('--prefix') + 1], prefix);
    for (const name of ['eslint', 'prettier', 'typescript-eslint', 'typescript', '@types/node']) {
      assert.ok(args.some(arg => arg.startsWith(`${name}@`)), `setup must install ${name}`);
    }
  });
}
