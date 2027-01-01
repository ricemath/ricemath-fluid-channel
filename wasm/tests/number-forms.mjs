// Each published number form must exist, and rounded ratios must reject lost integers.
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {test} from 'node:test';
import {load, loadExpansion, FluidChannelError} from '../js/fluid-channel.js';
import {examples} from './number-form-examples.mjs';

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

const table = (await readFile('docs/number-forms.tsv', 'utf8')).trimEnd().split('\n');
const columns = table.shift().split('\t');
const rows = table.map(line => Object.fromEntries(line.split('\t').map((value, i) => [columns[i], value])));
const page = await readFile('wasm/js/README.md', 'utf8');
const camel = name => name.replace(/_([a-z])/gu, (_, letter) => letter.toUpperCase());
const rowFor = name => rows.find(row => row.function === name);
const functions = {Functions: plain, Expansion: extra};
const map = (value, scalar) => {
  if (Array.isArray(value)) return value.map(item => map(item, scalar));
  if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value)
    .map(([key, item]) => [key, ['kind', 'barrel'].includes(key) ? item : map(item, scalar)]));
  return scalar(value);
};
const fraction = value => {
  const [mantissa, exponent = '0'] = String(value).split('e');
  const decimals = mantissa.split('.')[1]?.length ?? 0;
  const scale = decimals - Number(exponent);
  return scale >= 0 ? {num: BigInt(mantissa.replace('.', '')), den: 10n ** BigInt(scale)}
    : {num: BigInt(mantissa.replace('.', '')) * 10n ** BigInt(-scale), den: 1n};
};
const numeric = value => typeof value === 'bigint' ? Number(value) : Number(value.num) / Number(value.den);
function agrees(actual, expected, label) {
  let value;
  try { value = expected(); } catch (error) {
    assert.throws(actual, other => other instanceof FluidChannelError && other.code === error.code, label);
    return;
  }
  assert.deepEqual(actual(), value, label);
}
function coverage(groups) {
  for (const row of rows) {
    const member = camel(row.function);
    const group = Object.values(groups).find(g => typeof g.f64[member] === 'function');
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
      if (row[column] === '-') {
        if (group) assert.equal(group.f64[member + suffix], undefined, `${member}${suffix} must not exist`);
      } else if (group) {
        assert.equal(typeof group.f64[member + suffix], 'function', `${member}${suffix} missing`);
        assert.equal(typeof group.f32[member + suffix], 'function', `f32.${member}${suffix} missing`);
      } else {
        const reason = row.function.endsWith('_batch')
          ? 'the present binding has no batch input or per-lane result ABI'
          : row.function === 'batch_kernel' ? 'selects a Rust implementation' : '';
        assert(reason && page.includes(reason) && page.includes(row.function),
          `page needs a technical reason for ${row.function}`);
      }
    }
  }
}
test('Given the shared table, when coverage runs, then every form exists or has a reason', () => {
  coverage(functions);
  const {flowAreaF32: omitted, ...missing} = plain.f64;
  assert.equal(typeof omitted, 'function');
  assert.throws(() => coverage({...functions, Functions: {...plain, f64: missing}}), /flowAreaF32 missing/u);
  const allPlain = Object.values(functions).flatMap(group => Object.keys(group.f64))
    .filter(name => name !== 'call' && !/(F32|Ratio|I64)$/u.test(name)).sort();
  assert.deepEqual(examples.map(row => row[1]).sort(), allPlain, 'an example for every plain function');
});
for (const [groupName, member, core, whole, args] of examples) {
  const group = functions[groupName];
  const row = rowFor(core);
  const transform = scalar => args.map((arg, i) => member === 'directStepLength' && i === 3 && whole.length
    ? arg : map(arg, scalar));
  test(`Given the indexed example, when ${member}F32 runs, then it agrees with single precision`, () => {
    agrees(() => group.f64[member + 'F32'](...args),
      () => map(group.f32[member](...transform(Math.fround)), Math.fround), member);
  });
  if (row.ratio !== '-') {
    test(`Given the indexed example, when ${member}Ratio runs, then it agrees with the plain or exact result`, () => {
      const ratios = transform(value => Number.isInteger(value) ? BigInt(value) : fraction(value));
      const converted = transform(value => numeric(Number.isInteger(value) ? BigInt(value) : fraction(value)));
      if (row.ratio === 'exact') {
        const result = group.f64[member + 'Ratio'](...ratios);
        const expected = group.f64[member](...converted);
        assert(Math.abs(numeric(result) - expected) <= 4 * Number.EPSILON * Math.abs(expected));
        assert(result.den > 0n);
      } else {
        agrees(() => group.f64[member + 'Ratio'](...ratios), () => group.f64[member](...converted), member);
      }
    });
  }
  if (row.integer !== '-') {
    test(`Given integer inputs, when ${member}I64 runs, then it agrees with the plain or exact result`, () => {
      const args64 = transform(value => BigInt(Math.ceil(value)));
      if (row.ratio === 'exact') {
        const a = group.f64[member + 'I64'](...args64);
        assert.deepEqual(a, group.f64[member + 'Ratio'](...args64));
      } else {
        agrees(() => group.f64[member + 'I64'](...args64),
          () => group.f64[member](...transform(Math.ceil)), member);
      }
    });
  }
}
test('Given ratio boundary inputs, when called, then zero denominators and oversized parts error', () => {
  for (const value of [{num: 1n, den: 0n}, 2n ** 63n, -(2n ** 63n) - 1n,
    {num: 1n, den: 2n ** 63n}, {num: 2n ** 63n, den: 2n ** 63n}, 1, {num: 1, den: 2n}]) {
    assert.throws(() => extra.f64.parabolaAreaRatio(value, 4n), FluidChannelError);
  }
  assert.throws(() => extra.f64.parabolaAreaI64({num: 1n, den: 1n}, 4n), FluidChannelError);
  assert.throws(() => extra.f64.parabolaAreaI64(2n ** 53n + 1n, 4n), FluidChannelError);
  assert.equal(typeof extra.f64.parabolaAreaRatio(2n ** 53n, 4n), 'number');
  assert.equal(typeof extra.f64.parabolaAreaRatio(1n << 62n, 0n), 'number');
  assert.equal(extra.f64.parabolaAreaRatio({num: -3n, den: -2n}, 4n), extra.f64.parabolaArea(1.5, 4));
});
test('Given 2^53 + 1, when an exact form runs, then the exact result is retained', () => {
  const big = 2n ** 53n + 1n;
  assert.deepEqual(extra.f64.criticalShearStressRatio(big, 2n, 1n, 1n, 1n), {num: big, den: 1n});
  assert.deepEqual(extra.f64.shieldsParameterRatio(big, 2n, 1n, 1n, 1n), {num: big, den: 1n});
  assert.deepEqual(extra.f64.shieldsParameterRatio({num: 33n, den: 2n}, 2650n, 1000n,
    {num: 1n, den: 100n}, 10n), {num: 1n, den: 10n});
});
test('Given a value above f32 range, when F32 runs, then the native range error is retained', () => {
  assert.throws(() => extra.f64.parabolaAreaF32(1e40, 4), FluidChannelError);
});

test('Given oversized or inexact integers in records and lists, when Ratio runs, then it errors', () => {
  const section = {width: 3n, bottom_width: 0n, side_slope: 0n, diameter: 0n, kind: 0};
  const reach = {discharge: 4n, n: {num: 3n, den: 100n}, slope: {num: 1n, den: 1000n},
    k: 1n, g: {num: 981n, den: 100n}};
  assert.throws(() => plain.f64.flowAreaRatio({...section, width: 2n ** 53n + 1n}, 2n), FluidChannelError);
  assert.throws(() => plain.f64.flowAreaRatio({...section, width: 2n ** 63n}, 2n), FluidChannelError);
  assert.throws(() => plain.f64.directStepLengthRatio(section, reach, [2n, 2n ** 53n + 1n], 4), FluidChannelError);
  assert.throws(() => plain.f64.flowAreaF32({...section, width: 3}, 2), FluidChannelError);
  const fields = {...section, width: 3.1, bottom_width: 0, side_slope: 0, diameter: 0};
  assert.equal(plain.f64.flowAreaF32(fields, 2.3), plain.f32.flowArea(fields, 2.3));
  assert.equal(fields.width, 3.1, 'rounding never changes the caller record');
});

test('Given large ratio parts, when rounded, then the quotient is rounded only once', () => {
  const numerator = 2n ** 53n + 1n;
  const width = {num: numerator, den: 7n};
  const section = {width, bottom_width: 0n, side_slope: 0n, diameter: 0n, kind: 0};
  // At this magnitude the spacing is one quarter; divide in integers before converting.
  const expected = Number((numerator * 4n + 3n) / 7n) / 4;
  assert.notEqual(Number(numerator) / 7, expected, 'separate conversions lose a bit');
  assert.equal(plain.f64.flowAreaRatio(section, 1n), expected);
});
