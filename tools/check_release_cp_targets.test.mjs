import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { wildcardTargets } from './check_release_cp_targets.mjs';

const workflow = readFileSync('.github/workflows/release-ci.yml', 'utf8');

test('the old wildcard cp and >> targets are refused', () => {
  const oldText = [
    'cp -R vendor/generated/num-core "$pkg_dir"/${LIB_CRATE}-*/num-core',
    'printf x >> "$pkg_dir"/${LIB_CRATE}-*/Cargo.toml',
  ].join('\n');
  assert.equal(wildcardTargets(oldText).length, 2);
});

test('a cp into a resolved folder variable is accepted', () => {
  const newText = [
    'crate_dir=$(echo "$pkg_dir"/"$LIB_CRATE"-*)',
    'cp -R vendor/generated/num-core "$crate_dir"/num-core',
    'printf x >> "$crate_dir"/Cargo.toml',
  ].join('\n');
  assert.deepEqual(wildcardTargets(newText), []);
});

test('the release workflow has no cp or >> target with a wildcard', () => {
  assert.deepEqual(wildcardTargets(workflow), []);
});
