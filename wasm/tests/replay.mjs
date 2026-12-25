import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {FluidChannelError, load, loadExpansion} from '../js/fluid-channel.js';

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
// Expansion functions against the mpmath tables that the Rust tests use.
const extra = await loadExpansion(module);
const camel = name => name.replace(/_([a-z])/gu, (_, letter) => letter.toUpperCase());
let checked = 0;
for (const [file, columns] of [
  ['tests/data/shapes.tsv', name => name.startsWith('parabola') ? [1, 2]
    : name.includes('conveyance') ? [1, 2, 3, 4, 5, 6, 7, 8, 9] : [1, 2, 3, 4, 5, 6]],
  ['tests/data/sediment.tsv', name => name === 'shields_parameter' ? [1, 3, 4, 5, 6]
    : name === 'critical_shear_stress' ? [2, 3, 4, 5, 6]
      : name === 'bedload_mpm' ? [1, 2, 3, 4, 5, 6] : [1, 2, 3, 4, 5, 6, 7]],
]) {
  const rows = (await readFile(file, 'utf8')).trimEnd().split('\n')
    .filter(line => !line.startsWith('#')).slice(1);
  for (const line of rows) {
    const fields = line.split('\t');
    const name = fields[0];
    const call = /** @type {Record<string, (...args: number[]) => number>} */ (extra.f64)[camel(name)];
    const actual = call(...columns(name).map(i => Number(fields[i])));
    const expected = Number(fields.at(-1));
    assert(Math.abs(actual - expected) <= 1e-12 * Math.abs(expected), `${line}: ${actual}`);
    checked++;
  }
}
assert(checked > 40, `only ${checked} expansion rows`);
assert.throws(() => extra.f64.parabolaArea(0, 1), FluidChannelError);
// Forms with an uncertainty: the value equals the plain value; an exact input adds no deviation.
{
  const sample = {shearStress: 5, criticalShields: 0.047, sedimentDensity: 2650, waterDensity: 1000,
    grainDiameter: 0.002, g: 9.81, viscosity: 1e-6, nMain: 0.03, nPlain: 0.06, k: 1,
    bottomWidth: 4, sideSlope: 0, bankHeight: 1, leftWidth: 10, rightWidth: 6, depth: 2.1, c: 1.5};
  const names = {parabolaArea: 'c depth', parabolaWettedPerimeter: 'c depth', parabolaTopWidth: 'c depth',
    parabolaHydraulicRadius: 'c depth',
    compoundFlowArea: 'bottomWidth sideSlope bankHeight leftWidth rightWidth depth',
    compoundWettedPerimeter: 'bottomWidth sideSlope bankHeight leftWidth rightWidth depth',
    compoundTopWidth: 'bottomWidth sideSlope bankHeight leftWidth rightWidth depth',
    compoundHydraulicRadius: 'bottomWidth sideSlope bankHeight leftWidth rightWidth depth',
    compoundConveyanceDcm: 'bottomWidth sideSlope bankHeight leftWidth rightWidth depth nMain nPlain k',
    compoundConveyanceScm: 'bottomWidth sideSlope bankHeight leftWidth rightWidth depth nMain nPlain k',
    shieldsParameter: 'shearStress sedimentDensity waterDensity grainDiameter g',
    criticalShearStress: 'criticalShields sedimentDensity waterDensity grainDiameter g',
    bedloadMpm: 'shearStress criticalShields sedimentDensity waterDensity grainDiameter g',
    bedloadEb: 'shearStress criticalShields sedimentDensity waterDensity grainDiameter g viscosity'};
  for (const precision of ['f64', 'f32']) {
    for (const [member, list] of Object.entries(names)) {
      const values = list.split(' ').map(key => sample[key]);
      const call = extra[precision][member];
      const plain = call(...values);
      const exact = call(...values.map(value => ({value, stdDev: 0})));
      assert.equal(exact.value, plain, `${precision} ${member} value`);
      assert.equal(exact.stdDev, 0, `${precision} ${member} exact`);
      assert.equal(exact.gradient.length, values.length, `${precision} ${member} gradient`);
      const measured = call({value: values[0], stdDev: 0.001}, ...values.slice(1));
      assert.equal(measured.value, plain, `${precision} ${member} mixed`);
      assert(measured.stdDev >= 0, `${precision} ${member} deviation`);
      // One invalid input: a negative deviation.
      assert.throws(() => call({value: values[0], stdDev: -1}, ...values.slice(1)), FluidChannelError);
    }
  }
  assert.throws(() => extra.f64.parabolaArea({value: 1, stdDev: 0.1}), /wrong argument count/u);
  assert.throws(() => extra.f64.parabolaArea({value: 0, stdDev: 0.1}, 1), FluidChannelError);
  console.log('wasm expansion replay: forms with an uncertainty agree with the plain forms');
}
assert.equal(extra.f32.parabolaArea(1.5, 4), 16);
console.log(`wasm expansion replay: ${checked} reference rows agree`);
if (differences) process.exitCode = 1;
else console.log(`wasm replay: ${count} fixture rows with equal bits`);
