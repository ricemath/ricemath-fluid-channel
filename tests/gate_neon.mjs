import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const gate = readFileSync(new URL('../tools/gate.sh', import.meta.url), 'utf8');
const start = gate.indexOf('step "ARM64 SIMD prerequisites"');
const end = gate.indexOf('\nstep ', start + 1);
const helpers = gate.slice(gate.indexOf('fail()'), gate.indexOf('\nfor tool'));

for (const missing of [null, 'qemu-aarch64', 'aarch64-linux-gnu-gcc', 'aarch64-unknown-linux-gnu']) {
  test(`ARM64 prerequisites: ${missing ?? 'all present'}`, () => {
    // Given each missing ARM64 prerequisite, when checked, then the gate names it and fails.
    assert.ok(start >= 0, 'gate has a separate ARM64 prerequisite step');
    const definitions = ['qemu-aarch64', 'aarch64-linux-gnu-gcc']
      .filter(tool => tool !== missing)
      .map(tool => `function ${tool}() { :; }`).join('\n');
    const target = missing === 'aarch64-unknown-linux-gnu' ? '' : 'aarch64-unknown-linux-gnu';
    const result = spawnSync('/bin/bash', ['-c', `
set -euo pipefail
step() { :; }
${helpers}
${definitions}
rustup() { printf '%s\\n' '${target}'; }
${gate.slice(start, end)}
`], { env: { PATH: '/nonexistent' }, encoding: 'utf8', timeout: 5000 });
    assert.equal(result.error, undefined);
    assert.equal(result.status, missing === null ? 0 : 1, result.stderr);
    if (missing !== null) assert.ok(result.stderr.includes(missing), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  });
}
