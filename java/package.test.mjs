// Given the packaging inputs, check observable metadata and release boundaries offline.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const workflow = readFileSync('.github/workflows/maven.yml', 'utf8');
function python(script) {
  const result = spawnSync('python3', ['-c', script], { encoding: 'utf8', timeout: 10000 });
  assert.equal(result.status, 0, result.stdout + result.stderr);
}

test('pom is well formed, matches Cargo, supplies Central metadata and attached jars without dependencies', () => {
  python(`
import tomllib
import xml.etree.ElementTree as E
from pathlib import Path
p = E.parse('java/pom.xml').getroot()
n = {'m': 'http://maven.apache.org/POM/4.0.0'}
def value(path):
    result = p.findtext('/'.join('m:' + part for part in path.split('/')), namespaces=n)
    assert result and result.strip(), path
    return result
assert value('groupId') == 'com.ricemath'
assert value('artifactId') == 'ricemath-fluid-channel'
assert value('version') == tomllib.loads(Path('Cargo.toml').read_text())['package']['version']
for path in ['name', 'description', 'url', 'developers/developer/id', 'developers/developer/name',
             'scm/connection', 'scm/developerConnection', 'scm/url']:
    value(path)
assert value('url') == 'https://ricemath.com'
assert len(p.findall('m:licenses/m:license', n)) == 2
for license in p.findall('m:licenses/m:license', n):
    assert license.findtext('m:name', namespaces=n)
    assert license.findtext('m:url', namespaces=n)
assert not p.findall('.//m:dependency', n)
plugins = {q.findtext('m:artifactId', namespaces=n): q for q in p.findall('m:build/m:plugins/m:plugin', n)}
for plugin, goal in [('maven-source-plugin', 'jar-no-fork'), ('maven-javadoc-plugin', 'jar')]:
    q = plugins[plugin]
    assert q.findtext('m:version', namespaces=n)
    assert goal in [g.text for g in q.findall('m:executions/m:execution/m:goals/m:goal', n)]
`);
});

test('only matching v tags publish after replay, with pinned actions and the protected environment', () => {
  assert.match(workflow, /tags: \['v\*'\]/);
  assert.match(workflow, /^  workflow_dispatch:/m);
  const publish = workflow.slice(workflow.indexOf('\n  publish:'));
  assert.match(publish, /needs: \[assemble, replay\]/);
  assert.match(publish, /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: maven-central/);
  const actions = [...workflow.matchAll(/^\s*- uses: (\S+).*$/gm)].map(m => m[1]);
  assert.ok(actions.length > 0);
  for (const action of actions) {
    assert.match(action, /^[\w-]+\/[\w-]+@[a-f0-9]{40}$/);
    assert.ok(!action.startsWith('ricemath/'));
    assert.ok(!action.includes('/.github/workflows/'));
  }
  assert.equal((workflow.match(/^\s+python3 java\/publish.py$/gm) ?? []).length, 1);
});

test('all C release platforms build natively and replay the same assembled jar', () => {
  const c = readFileSync('.github/workflows/c-release.yml', 'utf8');
  const pairs = text => [...text.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)].map(m => [m[1], m[2]]);
  const baseline = pairs(c).filter(([t, o]) => !(t === 'aarch64-pc-windows-msvc' && o === 'windows-11-arm'));
  const unique = [...new Map(baseline.map(p => [p.join(' '), p])).values()];
  assert.deepEqual(pairs(workflow), unique);
  const replay = workflow.slice(workflow.indexOf('\n  replay:'), workflow.indexOf('\n  publish:'));
  for (const [, os] of unique) assert.ok(replay.includes(os));
  assert.match(workflow, /path: java\/src\/main\/resources\/native/);
  assert.match(replay, /name: java-jars/);
  assert.match(replay, /for test in Coverage Replay Error Thread Loader/);
  assert.match(replay, /unset RICEMATH_FLUID_CHANNEL_LIB JAVA_TOOL_OPTIONS/);
  assert.doesNotMatch(replay, /-Dricemath\.fluid-channel\.lib|LD_LIBRARY_PATH=/);
});

test('publisher refuses manual runs and missing secrets, skips existing versions and propagates lookup failures', () => {
  python(`
import importlib.util, os, urllib.error
from unittest.mock import patch
s = importlib.util.spec_from_file_location('publish', 'java/publish.py')
p = importlib.util.module_from_spec(s)
s.loader.exec_module(p)
version = p.tomllib.loads((p.ROOT.parent / 'Cargo.toml').read_text())['package']['version']
with patch.dict(os.environ, {'GITHUB_EVENT_NAME': 'workflow_dispatch'}, clear=True):
    try: p.main()
    except SystemExit as e: assert 'tag push' in str(e)
    else: raise AssertionError('manual publish accepted')
release = {'GITHUB_EVENT_NAME': 'push', 'GITHUB_REF': 'refs/tags/v' + version}
with patch.dict(os.environ, release, clear=True):
    try: p.main()
    except SystemExit as e: assert 'secrets are not set' in str(e)
    else: raise AssertionError('missing secrets accepted')
release.update({key: 'test-value' for key in p.SECRETS})
with patch.dict(os.environ, release, clear=True), patch.object(p, 'exists', return_value=True), patch.object(p, '_open') as run:
    p.main()
    run.assert_not_called()
for code, expected in [(404, False), (401, None), (429, None), (500, None)]:
    error = urllib.error.HTTPError('https://example.invalid', code, 'test', {}, None)
    with patch.object(p, '_open', side_effect=error):
        try: assert p.exists('https://example.invalid') == expected
        except urllib.error.HTTPError: assert expected is None
`);
});

test('publisher uploads exactly the signed verified jars and POM in a checksummed Central bundle', () => {
  python(`
import importlib.util, io, os, tempfile, zipfile
from pathlib import Path
from unittest.mock import patch
s = importlib.util.spec_from_file_location('publish', 'java/publish.py')
p = importlib.util.module_from_spec(s)
s.loader.exec_module(p)
with tempfile.TemporaryDirectory() as directory:
    root = Path(directory) / 'java'
    root.mkdir()
    (root.parent / 'Cargo.toml').write_bytes((p.ROOT.parent / 'Cargo.toml').read_bytes())
    (root / 'pom.xml').write_bytes((p.ROOT / 'pom.xml').read_bytes())
    version = p.tomllib.loads((root.parent / 'Cargo.toml').read_text())['package']['version']
    artifact = 'ricemath-fluid-channel-' + version
    (root / 'target').mkdir()
    for suffix in ['', '-sources', '-javadoc']:
        (root / 'target' / (artifact + suffix + '.jar')).write_bytes(b'verified jar')
    for name in [artifact + suffix + '.jar' for suffix in ['', '-sources', '-javadoc']] + [artifact + '.pom']:
        (root / 'target' / (name + '.asc')).write_bytes(b'test signature')
    def upload(request, **kwargs):
        assert request.method == 'POST'
        if '/status?' in request.full_url:
            return io.BytesIO(p.json.dumps(status).encode())
        assert request.full_url.startswith('https://central.sonatype.com/api/v1/publisher/upload?')
        assert 'publishingType=AUTOMATIC' in request.full_url
        body = request.data.split(b'\\r\\n\\r\\n', 1)[1].rsplit(b'\\r\\n--', 1)[0]
        with zipfile.ZipFile(io.BytesIO(body)) as bundle:
            assert len(bundle.namelist()) == 40
            for suffix in ['', '-sources', '-javadoc']:
                name = 'com/ricemath/ricemath-fluid-channel/' + version + '/' + artifact + suffix + '.jar'
                assert bundle.read(name) == b'verified jar'
                assert bundle.read(name + '.asc') == b'test signature'
                assert bundle.read(name + '.sha256').decode() == p.hashlib.sha256(b'verified jar').hexdigest()
            for name in bundle.namelist():
                assert name.startswith('com/ricemath/ricemath-fluid-channel/' + version + '/')
        return io.BytesIO(b'deployment-id')
    status = {'deploymentState': 'PUBLISHED'}
    env = {key: 'test-value' for key in p.SECRETS}
    env.update(GITHUB_EVENT_NAME='push', GITHUB_REF='refs/tags/v' + version)
    with patch.dict(os.environ, env, clear=True), patch.object(p, 'ROOT', root), patch.object(p, 'exists', return_value=False), patch.object(p, '_open', side_effect=upload):
        p.main()
        status['deploymentState'] = 'FAILED'
        status['errors'] = {'component': ['validation failed']}
        try: p.main()
        except SystemExit as error: assert 'validation failed' in str(error)
        else: raise AssertionError('Central validation failure was ignored')
`);
});
