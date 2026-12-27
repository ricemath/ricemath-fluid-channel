// Refuses a $PWD-based path in a Cargo --config argument in workflow files.
import { readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

export function cargoConfigPwdPaths(source) {
  const bad = [];
  source.split('\n').forEach((text, index) => {
    const cargo = /\bcargo\b[^\n]*/.exec(text);
    if (!cargo) return;
    const command = cargo[0];
    const config = /--config(?:=|\s+)(?:"([^"]*)"|'([^']*)'|(\S+))/.exec(command);
    if (!config) return;
    const value = config[1] ?? config[2] ?? config[3] ?? '';
    if (/\.path\s*=/.test(value) && value.includes('$PWD')) {
      bad.push({ line: index + 1, text: text.trim() });
    }
  });
  return bad;
}

const entry = process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1];
if (entry) {
  const directory = process.argv[2] ?? '.github/workflows';
  const files = readdirSync(directory)
    .filter(name => name.endsWith('.yml') || name.endsWith('.yaml'))
    .sort();
  let count = 0;
  for (const name of files) {
    const path = `${directory}/${name}`;
    const bad = cargoConfigPwdPaths(readFileSync(path, 'utf8'));
    for (const { line, text } of bad) {
      console.error(`${path}:${line}: Cargo --config path must not use $PWD: ${text}`);
    }
    count += bad.length;
  }
  if (count) process.exit(1);
  console.log(`${directory}: no Cargo --config path uses $PWD`);
}
