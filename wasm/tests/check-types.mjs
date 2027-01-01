import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import * as wrapper from '../js/fluid-channel.js';

const source = await readFile(new URL('../js/fluid-channel.js', import.meta.url), 'utf8');
const declarations = await readFile(new URL('../js/fluid-channel.d.ts', import.meta.url), 'utf8');
const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
const names = (text, pattern) => [...text.matchAll(pattern)].map(match => match[1]).sort();
assert(!/\bexport\s*(?:\{|default\b)/u.test(source), 'unsupported export form');
const values = names(source, /^export\s+(?:async\s+)?(?:const|class|function)\s+(\w+)/gmu);
assert.deepEqual(values, Object.keys(wrapper).sort(), 'JavaScript value exports');
assert.deepEqual(names(declarations, /^export\s+declare\s+(?:const|class|function)\s+(\w+)/gmu),
  values, 'declaration value exports');
const body = declarations.match(/export interface Functions\s*\{([^}]+)\}/u)?.[1];
assert(body, 'Functions declaration missing');
const m = await wrapper.load(await readFile(process.argv[2] ?? 'target/wasm/fluid-channel.wasm'));
const members = [...new Set(names(body, /^\s*(\w+)\(/gmu))];
assert.deepEqual(members, Object.keys(m.f64).sort(), 'Functions members');
assert.deepEqual(members, Object.keys(m.f32).sort(), 'f32 Functions members');
const extra = await wrapper.loadExpansion(await readFile(process.argv[2] ?? 'target/wasm/fluid-channel.wasm'));
const expansionBody = declarations.match(/export interface Expansion\s*\{([^}]+)\}/u)?.[1];
assert(expansionBody, 'Expansion declaration missing');
const expansionMembers = [...new Set(names(expansionBody, /^\s*(\w+)\(/gmu))];
assert.deepEqual(expansionMembers, Object.keys(extra.f64).sort(), 'Expansion members');
assert.deepEqual(expansionMembers, Object.keys(extra.f32).sort(), 'f32 Expansion members');

assert.equal(pkg.private, undefined, 'the npm package has no private key');
const cargo = await readFile(new URL('../../Cargo.toml', import.meta.url), 'utf8');
assert.equal(pkg.version, cargo.match(/^version = "([^"]+)"/mu)?.[1], 'package version equals Cargo.toml version');
assert.deepEqual([...pkg.files].sort(), ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md',
  'fluid-channel.d.ts', 'fluid-channel.js', 'fluid-channel.wasm'], 'package files list');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, `${key} must be empty`);
}
console.log(`types check: ${values.length} value exports; ${members.length} Functions members`);
