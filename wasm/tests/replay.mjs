import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {FluidChannelError, load} from '../js/fluid-channel.js';

const module = await WebAssembly.compile(await readFile(process.argv[3] ?? 'target/wasm/fluid-channel.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module imports');
const m = await load(module);
const view = new DataView(new ArrayBuffer(8));
const fromBits = text => {
  assert.match(text, /^[0-9a-f]{16}$/u);
  view.setBigUint64(0, BigInt(`0x${text}`), true);
  return view.getFloat64(0, true);
};
const bits = value => {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, '0');
};
const list = text => text === '-' ? [] : text.split(',').map(fromBits);
let count = 0;
let differences = 0;
let end;
const seen = new Set();
const fail = message => { if (differences++ < 20) console.error(message); };
const text = await readFile(process.argv[2] ?? 'target/wasm/fixture_results.tsv', 'utf8');
for (const line of text.trimEnd().split('\n')) {
  if (line.startsWith('END ')) {
    assert.equal(end, undefined, 'duplicate END');
    assert.match(line, /^END [0-9]+$/u);
    end = Number(line.slice(4));
    continue;
  }
  assert.equal(end, undefined, 'row after END');
  const fields = line.split('\t');
  assert.equal(fields.length, 8, 'R column count');
  const [tag, precision, idText, name, argsText, expected, statusText, field] = fields;
  assert.equal(tag, 'R');
  assert(['f32', 'f64'].includes(precision));
  assert.match(idText, /^(?:0|[1-9][0-9]*)$/u);
  const id = Number(idText);
  assert(id < m.functionNames.length, 'unknown function number');
  const args = list(argsText);
  list(expected); // Validate every expected bit pattern, including NaNs.
  let actual = '-';
  let status = 0;
  let input = '-';
  try {
    const result = m[precision].call(m.functionNames[id], args);
    actual = (Array.isArray(result) ? result : [result]).map(bits).join(',') || '-';
  } catch (error) {
    if (!(error instanceof FluidChannelError)) throw error;
    status = error.status;
    input = error.input || '-';
  }
  if (status !== Number(statusText) || actual !== expected || input !== field) {
    fail(`${precision} ${id} ${name}: expected ${statusText} ${expected} ${field}; got ${status} ${actual} ${input}`);
  }
  seen.add(`${precision}:${id}`);
  count++;
}
if (count !== end) fail(`END count ${end}; read ${count}`);
for (const precision of ['f64', 'f32']) {
  for (let id = 0; id < m.functionNames.length; id++) {
    if (!seen.has(`${precision}:${id}`)) fail(`missing function ${precision}:${id}`);
  }
  const f = m[precision];
  const section = {width: 3, bottom_width: 0, side_slope: 0, diameter: 0, kind: 0};
  const flat = [3, 0, 0, 0, 0];
  const reach = {discharge: 1, n: 0.013, slope: 0.001, k: 1, g: 9.81};
  for (const [member, named, args] of [
    [() => f.flowArea(section, 0.6), 'flow_area', [...flat, 0.6]],
    [() => f.rectangularWeirDischarge(2, 0.3, 0.62, 9.81), 'rectangular_weir_discharge', [2, 0.3, 0.62, 9.81]],
    [() => f.standardStepProfile(section, reach, 0.6, [10, 25], [0, 0]), 'standard_step_profile',
      [...flat, 1, 0.013, 0.001, 1, 9.81, 0.6, 2, 10, 25, 0, 0]],
  ]) {
    const encoded = value => (Array.isArray(value) ? value : [value]).map(bits);
    assert.deepEqual(encoded(member()), encoded(f.call(named, args)), `${precision} ${named} member`);
  }
}
if (differences) process.exitCode = 1;
else console.log(`wasm replay: ${count} fixture rows with equal bits`);
