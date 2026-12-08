// Tests for tools/check_wheels_publish.mjs: the real workflow passes; broken copies fail.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import test from 'node:test';
import { checkRetiredRunners, checkWheelsPublish } from './check_wheels_publish.mjs';

const workflow = readFileSync(new URL('../.github/workflows/wheels.yml', import.meta.url), 'utf8');

test('the workflow in the repository passes', () => {
  assert.deepEqual(checkWheelsPublish(workflow), []);
});

test('a v* tag trigger is rejected', () => {
  const broken = workflow.replace('tags: ["py-v*"]', 'tags: ["v*", "py-v*"]');
  assert.ok(checkWheelsPublish(broken).some(e => e.includes('v* tag')));
});

test('a missing publish job is rejected', () => {
  const broken = workflow.slice(0, workflow.search(/^  publish:\s*$/m));
  assert.ok(checkWheelsPublish(broken).includes('no job publish'));
});

test('an unpinned action is rejected', () => {
  const broken = workflow.replace('pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b # v1.14.3',
    'pypa/gh-action-pypi-publish@v1.14.3');
  assert.ok(checkWheelsPublish(broken).some(e => e.includes('40-hex')));
});

test('id-token outside the publish job is rejected', () => {
  const broken = workflow.replace('permissions:\n  contents: read\njobs:', 'permissions:\n  contents: read\n  id-token: write\njobs:');
  assert.ok(checkWheelsPublish(broken).some(e => e.includes('id-token')));
});

test('a publish job without the build dependency is rejected', () => {
  const broken = workflow.replace('needs: [wheels]', 'needs: []');
  assert.ok(checkWheelsPublish(broken).some(e => e.includes('need the build job')));
});

test('a retired macOS runner in any workflow file is rejected', () => {
  assert.equal(checkRetiredRunners('other.yml', 'runs-on: macos-13\n').length, 1);
  assert.equal(checkRetiredRunners('other.yml', 'os: macos-14\n').length, 1);
});

test('the current macOS runners are accepted', () => {
  assert.deepEqual(checkRetiredRunners('other.yml', 'os: macos-15-intel\nos: macos-15\nos: macos-latest\n'), []);
});

test('the workflow files in the repository name no retired macOS runner', () => {
  const dir = new URL('../.github/workflows/', import.meta.url);
  for (const file of readdirSync(dir).filter(f => /\.ya?ml$/.test(f))) {
    assert.deepEqual(checkRetiredRunners(file, readFileSync(new URL(file, dir), 'utf8')), []);
  }
  assert.ok(checkRetiredRunners('wheels.yml', workflow.replace('os: macos-15-intel', 'os: macos-13')).length > 0);
});
