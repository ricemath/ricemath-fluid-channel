// Each published number form must exist, and rounded ratios must reject lost integers.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {test} from 'node:test';
import {load, loadExpansion, FluidChannelError} from '../js/fluid-channel.js';

const bytes = await readFile('target/wasm/fluid-channel.wasm');
const plain = await load(bytes);
const extra = await loadExpansion(bytes);
test('Given 2^53 + 1, when a rounded ratio is called, then it errors', () => {
  assert.equal(typeof extra.f64.parabolaAreaRatio, 'function');
  assert.throws(() => extra.f64.parabolaAreaRatio(2n ** 53n + 1n, 4n), FluidChannelError);
});
test('Given the table, when forms are loaded, then suffix forms exist', () => {
  assert.equal(typeof plain.f64.flowAreaF32, 'function');
  assert.equal(typeof plain.f64.flowAreaRatio, 'function');
  assert.equal(typeof plain.f64.flowAreaI64, 'function');
});
