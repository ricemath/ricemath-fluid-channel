// Tests for tools/check_wheels_publish.mjs: the real workflow passes; broken copies fail.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import test from 'node:test';
import { checkActionPins, checkExtraJobs, checkRetiredRunners, checkWheelsPublish } from './check_wheels_publish.mjs';

const workflow = readFileSync(new URL('../.github/workflows/wheels.yml', import.meta.url), 'utf8');
const OLD_PIN = 'pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b';
const GOOD_PIN = 'pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086';

test('the bad publish pin is rejected and names the line', () => {
  const errors = checkActionPins('.github/workflows/wheels.yml', `x:\n  - uses: ${OLD_PIN} # v1.14.3\n`);
  assert.equal(errors.length, 1);
  assert.ok(errors[0].startsWith('.github/workflows/wheels.yml: line 2:'));
});

test('a short sha in a uses line is rejected', () => {
  const errors = checkActionPins('other.yml', 'steps:\n  - uses: actions/checkout@7245906\n');
  assert.equal(errors.length, 1);
  assert.ok(errors[0].includes('40-character'));
});

test('an uppercase sha in a uses line is rejected', () => {
  assert.equal(checkActionPins('other.yml', `uses: owner/repo@${'A'.repeat(40)}\n`).length, 1);
});

test('a correct file with 40-hex pins is accepted', () => {
  assert.deepEqual(checkActionPins('other.yml', `- uses: ${GOOD_PIN} # v1.14.3\n- uses: actions/checkout@${'a'.repeat(40)} # v4\n`), []);
});

test('the workflow in the repository has no bad pin and no short sha', () => {
  assert.deepEqual(checkActionPins('wheels.yml', workflow), []);
  assert.ok(workflow.includes(GOOD_PIN));
});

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
  const broken = workflow.replace(`${GOOD_PIN} # v1.14.3`,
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

test('the workflow has the jobs sdist and freethreaded with extra- artifacts', () => {
  assert.match(workflow, /^  sdist:\s*$/m);
  assert.match(workflow, /^  freethreaded:\s*$/m);
  assert.match(workflow, /name: extra-sdist/);
  assert.match(workflow, /name: extra-freethreaded-/);
  assert.deepEqual(checkExtraJobs(workflow.slice(0, workflow.search(/^  publish:\s*$/m))), []);
});

test('an extra job that uploads a wheels- artifact is rejected', () => {
  const broken = workflow.replace('name: extra-sdist', 'name: wheels-sdist');
  assert.ok(checkWheelsPublish(broken).some(error => error.includes('job sdist')));
});
