// Gate check for .github/workflows/wheels.yml: the PyPI publish job (plain text parse, no YAML library).
// Usage: node tools/check_wheels_publish.mjs [path]   (default .github/workflows/wheels.yml)
// Also fails when any workflow file names the retired runners macos-13 or macos-14.
// Exit 0 when every rule holds; otherwise prints each failed rule and exits 1.
import { readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

// GitHub retired these runners: a job on macos-13 never gets a runner and a job on macos-14
// stops with "configuration not supported". Use macos-15-intel (x86_64) and macos-15 (arm64).
const RETIRED_RUNNER = /\bmacos-1[34]\b/;

// One error for each line of a workflow file that names a retired macOS runner.
export function checkRetiredRunners(name, text) {
  return text.split('\n').flatMap((line, index) => RETIRED_RUNNER.test(line)
    ? [`${name}: line ${index + 1}: retired macOS runner (use macos-15-intel or macos-15)`] : []);
}

// The pypa/gh-action-pypi-publish commit that was pinned before; it does not exist upstream
// (the first release failed with "manifest unknown"). v1.14.3 is 7245906fb61fa33a13554f9d5fb856fe61758086.
const RETIRED_PUBLISH_PIN = 'pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b';

// One error for each line of a workflow file that pins a missing publish action commit, or whose
// uses: owner/repo@<ref> line has a ref that is not 40 lowercase hex characters.
export function checkActionPins(name, text) {
  return text.split('\n').flatMap((line, index) => {
    const where = `${name}: line ${index + 1}`;
    if (line.includes(RETIRED_PUBLISH_PIN)) {
      return [`${where}: pypa/gh-action-pypi-publish pin aef6c9b6 does not exist (use 7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3)`];
    }
    const uses = line.match(/^\s*(?:-\s*)?uses:\s*([^\s#]+)/);
    if (uses && uses[1].includes('@')) {
      const sha = uses[1].slice(uses[1].lastIndexOf('@') + 1);
      if (!/^[0-9a-f]{40}$/.test(sha)) return [`${where}: uses ${uses[1]} is not pinned to a 40-character lowercase hex commit`];
    }
    return [];
  });
}

// One error for each job of the build part (the text before publish) other than wheels whose
// artifact names do not all start with extra-.
export function checkExtraJobs(build) {
  const jobs = build.slice(build.search(/^jobs:\s*$/m)).split(/^  (?=[a-z][\w-]*:\s*$)/m).slice(1);
  return jobs.flatMap(job => {
    const id = job.slice(0, job.indexOf(':'));
    if (id === 'wheels') return [];
    const names = [...job.matchAll(/^\s+name:\s*(\S+)\s*$/gm)].map(m => m[1])
      .filter(name => /^(?:wheels|extra)-/.test(name));
    return names.every(name => name.startsWith('extra-'))
      && /actions\/upload-artifact@/.test(job) ? [] : [`job ${id} must upload only artifacts named extra-*`];
  });
}

export function checkWheelsPublish(text) {
  const errors = [];
  const publishAt = text.search(/^  publish:\s*$/m);
  const build = publishAt < 0 ? text : text.slice(0, publishAt);
  const publish = publishAt < 0 ? '' : text.slice(publishAt);

  if (publishAt < 0) errors.push('no job publish');
  // Trigger: py-v* tag and workflow_dispatch only.
  const onBlock = text.slice(0, text.search(/^jobs:\s*$/m));
  if (!/tags:\s*\[\s*"py-v\*"\s*\]/.test(onBlock)) errors.push('trigger must be push tags ["py-v*"]');
  if (/"v\*"|'v\*'|- v\*/.test(onBlock)) errors.push('a v* tag trigger is still present');
  if (!/^\s*workflow_dispatch:/m.test(onBlock)) errors.push('workflow_dispatch trigger is missing');

  if (publishAt >= 0) {
    const needs = publish.match(/^    needs:\s*\[([^\]]*)\]/m);
    const needed = needs ? needs[1].split(',').map(s => s.trim()) : [];
    if (!needed.includes('wheels')) errors.push('publish must need the build job wheels');
    if (!/^    if:\s*startsWith\(github\.ref, 'refs\/tags\/py-v'\)/m.test(publish)) {
      errors.push("publish must run only when github.ref starts with refs/tags/py-v");
    }
    if (!/^    runs-on:\s*ubuntu-24\.04\s*$/m.test(publish)) errors.push('publish must run on ubuntu-24.04');
    if (!/^    environment:\s*\n\s*name:\s*pypi\s*\n\s*url:\s*https:\/\/pypi\.org\/p\/pyrmathfluidchannel\s*$/m.test(publish)) {
      errors.push('publish environment must be pypi with url https://pypi.org/p/pyrmathfluidchannel');
    }
    if (!/pattern:\s*wheels-\*/.test(publish) || !/merge-multiple:\s*true/.test(publish) || !/path:\s*dist/.test(publish)) {
      errors.push('publish must download wheels-* artifacts with merge-multiple into dist');
    }
    if (!/python\/pyproject\.toml/.test(publish)) errors.push('publish must check the version in python/pyproject.toml');
    if (!/pyrmathfluidchannel-\*|pyrmathfluidchannel-/.test(publish)) errors.push('publish must check the wheel file names');
    if (!/uses:\s*pypa\/gh-action-pypi-publish@/.test(publish)) errors.push('publish must use pypa/gh-action-pypi-publish');
    if (!/packages-dir:\s*dist/.test(publish)) errors.push('publish must set packages-dir: dist');
  }

  // Every job besides wheels and publish uploads only artifacts named extra-*: publish takes
  // wheels-* only, so it need not wait for such a job.
  errors.push(...checkExtraJobs(build));

  // Only publish has id-token: write, and it is there.
  const idTokenLines = text.split('\n').filter(line => /id-token:/.test(line));
  if (idTokenLines.length !== 1 || !/id-token:\s*write/.test(idTokenLines[0])) {
    errors.push('id-token: write must appear exactly once');
  } else if (publishAt < 0 || !/id-token:\s*write/.test(publish) || /id-token:/.test(build)) {
    errors.push('id-token: write must be only in the publish job');
  }

  // Every uses: line is pinned to a full 40-hex commit with a version comment.
  for (const [index, line] of text.split('\n').entries()) {
    if (/^\s*(?:-\s*)?uses:/.test(line) && !/@[0-9a-f]{40} # \S/.test(line)) {
      errors.push(`line ${index + 1}: uses must be pinned to a 40-hex commit with a # version comment`);
    }
  }
  return errors;
}

const isMain = process.argv[1] === fileURLToPath(import.meta.url);
if (isMain) {
  const path = process.argv[2] ?? '.github/workflows/wheels.yml';
  const errors = checkWheelsPublish(readFileSync(path, 'utf8'));
  const dir = '.github/workflows';
  for (const file of readdirSync(dir).filter(f => /\.ya?ml$/.test(f)).sort()) {
    const text = readFileSync(`${dir}/${file}`, 'utf8');
    errors.push(...checkRetiredRunners(`${dir}/${file}`, text), ...checkActionPins(`${dir}/${file}`, text));
  }
  if (errors.length > 0) {
    for (const error of errors) console.error(`${path}: ${error}`);
    process.exit(1);
  }
  console.log(`${path}: publish job checks pass`);
}
