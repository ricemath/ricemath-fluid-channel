// Refuses a `cp` or `>>` target with a wildcard (`*`) in a workflow file.
// A glob in a target that does not exist yet is passed to cp as literal text,
// so cp fails with "No such file or directory" (release-ci.yml, 2026-12-26).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

// Returns [{ line, text }] for each cp or >> line whose target has a '*'.
export function wildcardTargets(source) {
  const bad = [];
  source.split('\n').forEach((text, index) => {
    const line = index + 1;
    const cpMatch = /(?:^|[\s;&|(])cp\s/.exec(text);
    if (cpMatch) {
      const rest = text.slice(cpMatch.index + cpMatch[0].length);
      const args = rest.trim().split(/\s+/).filter(arg => !arg.startsWith('-'));
      const target = args.length ? args[args.length - 1] : '';
      if (target.includes('*')) bad.push({ line, text: text.trim() });
    }
    const redirect = />>\s*(\S+)/.exec(text);
    if (redirect && redirect[1].includes('*')) bad.push({ line, text: text.trim() });
  });
  return bad;
}

const entry = process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1];
if (entry) {
  const path = process.argv[2] ?? '.github/workflows/release-ci.yml';
  const bad = wildcardTargets(readFileSync(path, 'utf8'));
  for (const { line, text } of bad) {
    console.error(`${path}:${line}: cp or >> target has a wildcard: ${text}`);
  }
  if (bad.length) process.exit(1);
  console.log(`${path}: no cp or >> target has a wildcard`);
}
