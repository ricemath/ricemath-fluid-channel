import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { cargoConfigPwdPaths } from './check_cargo_workflow_paths.mjs';

const workflow = readFileSync('.github/workflows/release-ci.yml', 'utf8');

test('the old Cargo $PWD patch path is refused', () => {
  const oldText = `cargo package --config "patch.crates-io.ricemath-core.path='$PWD/vendor/generated/num-core'"`;
  assert.equal(cargoConfigPwdPaths(oldText).length, 1);
});

test('a relative Cargo patch path is accepted', () => {
  const text = `cargo package --config 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"'`;
  assert.deepEqual(cargoConfigPwdPaths(text), []);
});

test('the release workflow has no Cargo --config path using $PWD', () => {
  assert.deepEqual(cargoConfigPwdPaths(workflow), []);
});
