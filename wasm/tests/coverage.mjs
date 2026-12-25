// Coverage: every uncertainty function of the C header is in the JavaScript module.
// Usage: node wasm/tests/coverage.mjs [wasm file]. Fails and names each function that is missing.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {load, loadExpansion} from '../js/fluid-channel.js';

const wasmFile = process.argv[2] ?? process.env.FLUIDCHANNEL_WASM ?? 'target/wasm/fluid-channel.wasm';
const header = process.env.FLUIDCHANNEL_UNCERTAIN_HEADER ?? 'capi/include/ricemath_fluid_channel_uncertain.h';
// Functions that the module cannot offer, each with its reason. "Not written yet" is not a reason.
const exceptions = new Map([
  ['direct_step_length', 'its input is a list of depths, which the C header has no uncertainty form for'],
]);
const camel = name => name.replace(/_([a-z])/gu, (_, letter) => letter.toUpperCase());
const bytes = await readFile(wasmFile);
const plain = await load(bytes);
const extra = await loadExpansion(bytes);
const text = await readFile(header, 'utf8');
const names = [...new Set([...text.matchAll(/rm_fluidchannel_(\w+?)_propagate\(/gu)].map(match => match[1]))];
assert(names.length >= 40, `only ${names.length} functions in ${header}`);
const missing = names.filter(name => !exceptions.has(name)
  && typeof plain.f64[camel(name)] !== 'function' && typeof extra.f64[camel(name)] !== 'function');
assert.deepEqual(missing, [], `functions of the C header that the module lacks: ${missing.join(', ')}`);
console.log(`wasm coverage: ${names.length} uncertainty functions of the C header are in the module`);
