// Scenarios of tests/features/fluidchannel_js.feature. Usage: node --test wasm/tests/uncertain.mjs
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import test from 'node:test';
import {FluidChannelError, STATUS, load} from '../js/fluid-channel.js';

const wasmFile = process.env.FLUIDCHANNEL_WASM ?? 'target/wasm/fluid-channel.wasm';
const m = await load(await readFile(wasmFile));
const bits = x => { const v = new DataView(new ArrayBuffer(8)); v.setFloat64(0, x); return v.getBigUint64(0); };
const rect = width => ({width, bottom_width: 0, side_slope: 0, diameter: 0, kind: 0});
const close = (a, b) => Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(b), 1e-6);
const declarations = await readFile(new URL('../js/fluid-channel.d.ts', import.meta.url), 'utf8');

test('Plain JavaScript calls remain unchanged', () => {
  const plain = m.f64.flowArea(rect(3), 0.5);
  assert.equal(typeof plain, 'number');
  assert.equal(bits(plain), bits(m.f64.call('flow_area', [3, 0, 0, 0, 0, 0.5])));
  assert.throws(() => m.f64.flowArea(rect(0), 0.5), FluidChannelError);
  assert.throws(() => m.f64.flowArea(rect(3)), /wrong argument count/u);
  assert.throws(() => m.f64.flowArea(rect(3), 'x'), /expected numbers/u);
  // Declarations: the plain signature comes first, the measured overload second.
  const body = declarations.match(/export interface Functions\s*\{([^}]+)\}/u)[1].split('\n');
  const first = new Map();
  for (const line of body) {
    const name = line.match(/^\s*(\w+)\(/u)?.[1];
    if (name && !first.has(name)) first.set(name, line);
  }
  for (const [name, line] of first) {
    assert(!/Measured/u.test(line), `${name}: first declaration is plain`);
  }
  // Suffix declarations have separate coverage in number-forms.mjs.
  assert.equal([...first.keys()].filter(name => !/(F32|Ratio|I64)$/u.test(name)).length, 41);
});

test('JavaScript matches uncertainty references', async () => {
  const text = await readFile('tests/data/uncertain_reference.tsv', 'utf8');
  const sections = {rect: (a) => ({...rect(0), width: a}), trap: (a, b) => ({...rect(0), kind: 1, bottom_width: a, side_slope: b}),
    tri: (a) => ({...rect(0), kind: 2, side_slope: a}), circ: (a) => ({...rect(0), kind: 3, diameter: a})};
  const camel = name => name.replace(/_(\w)/gu, (_, c) => c.toUpperCase());
  let rows = 0;
  for (const line of text.split('\n')) {
    if (!line || line.startsWith('#') || line.startsWith('jump_head_loss') || line.startsWith('sequent_depth')) continue;
    const c = line.split('\t');
    const n = i => Number(c[i]);
    const make = (a, b) => sections[c[1]](a, b);
    const f = m.f64[camel(c[0])];
    const plain = f(make(n(2), n(3)), n(4));
    const exact = f(make({value: n(2), stdDev: 0}, {value: n(3), stdDev: 0}), {value: n(4), stdDev: 0});
    assert.equal(bits(exact.value), bits(plain), line);
    assert.equal(exact.stdDev, 0);
    const mixed = f(make(n(2), n(3)), {value: n(4), stdDev: 0.001});
    assert.equal(bits(mixed.value), bits(plain), line);
    const want = [n(5), n(6), n(7)];
    const scale = Math.max(...want.map(Math.abs));
    want.forEach((w, k) => assert(Math.abs(exact.gradient[k] - w) <= 1e-9 * Math.max(Math.abs(w), 1e-6 * scale), `${line} slot ${k}`));
    // One measured input among numbers: stdDev is |g_depth| u.
    assert(close(mixed.stdDev, Math.abs(want[2]) * 0.001), line);
    rows += 1;
  }
  assert.equal(rows, 50);
  // Several functions with mixed inputs: the value is the plain result bit for bit.
  const args = [rect(3), 0.5, 0.013, 0.001, 1];
  const measured = args.map((a, i) => i === 1 ? {value: a, stdDev: 0.01} : a);
  assert.equal(bits(m.f64.manningDischarge(...measured).value), bits(m.f64.manningDischarge(...args)));
  const q = m.f64.rectangularWeirDischarge({value: 3, stdDev: 0.03}, 0.3, {value: 0.6, stdDev: 0.01}, 9.81);
  assert.equal(bits(q.value), bits(m.f64.rectangularWeirDischarge(3, 0.3, 0.6, 9.81)));
  assert.deepEqual(q.inputs, ['width', 'head', 'cd', 'g']);
  assert.equal(q.gradient.length, 4);
  const sd = Math.hypot(q.gradient[0] * 0.03, q.gradient[2] * 0.01);
  assert(close(q.stdDev, sd));
});

test('JavaScript rejects invalid inputs', () => {
  assert.throws(() => m.f64.flowArea(rect(3), {nominal: 0.5, std: 0.1}),
    e => e instanceof FluidChannelError && e.status === STATUS.INVALID_INPUT && /correlations/u.test(e.reason));
  class Uncertain { constructor() { this.value = 0.5; this.stdDev = 0.1; } }
  assert.throws(() => m.f64.flowArea(rect(3), new Uncertain()), /correlations/u);
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => m.f64.flowArea(rect(3), {value: 0.5, stdDev: bad}),
      e => e instanceof FluidChannelError && e.input === 'std_dev' && e.status === STATUS.INVALID_INPUT);
  }
  assert.throws(() => m.f64.flowArea({...rect(0), width: {value: 0, stdDev: 0.1}}, 0.5),
    e => e instanceof FluidChannelError && (e.status & 255) === STATUS.INVALID_INPUT && e.input === 'width');
  assert.throws(() => m.f64.directStepLength(rect(3), {discharge: {value: 1, stdDev: 0}, n: 1, slope: 1, k: 1, g: 1}, [1, 2], 3),
    /expected numbers/u);
});

test('JavaScript reports input limits', () => {
  const seen = [];
  const original = console.warn;
  console.warn = (...a) => seen.push(a.join(' '));
  try {
    const r = m.f64.flowArea(rect(3), {value: 0.5, stdDev: 0.3});
    assert.deepEqual(r.warnings, [{kind: 'near_limit', input: 'depth'}]);
    assert(seen.some(t => t.includes('near_limit') && t.includes('depth')), seen.join('|'));
    assert.equal(bits(r.value), bits(m.f64.flowArea(rect(3), 0.5)));
    seen.length = 0;
    assert.deepEqual(m.f64.flowArea(rect(3), {value: 0.5, stdDev: 0.01}).warnings, []);
    assert.equal(seen.length, 0);
  } finally { console.warn = original; }
});

test('JavaScript preserves corner gradients', () => {
  const yc = m.f64.criticalDepth(rect(2), 2, 9.81);
  const original = console.warn;
  console.warn = () => {};
  try {
    for (const u of [1e-6, 1e-3, 0.05]) {
      const r = m.f64.sequentDepth(rect(2), {value: yc, stdDev: u}, 2, 9.81);
      assert(r.warnings.some(w => w.kind === 'near_limit'));
      assert(Number.isFinite(r.stdDev) && r.gradient.every(Number.isFinite));
      // The deviation is the quadrature sum of the gradient terms of the one winning slope set.
      assert(close(r.stdDev, Math.abs(r.gradient[2]) * u), `u=${u}`);
      const j = m.f64.jumpHeadLoss(rect(2), {value: yc, stdDev: u}, 2, 9.81);
      assert(j.gradient.every(Number.isFinite) && Number.isFinite(j.stdDev));
    }
  } finally { console.warn = original; }
});

test('JavaScript reports unavailable outputs', () => {
  const yc = m.f64.criticalDepth(rect(2), 2, 9.81);
  assert.throws(() => m.f64.alternateDepth(rect(2), {value: yc, stdDev: 0.001}, 2, 9.81),
    e => e instanceof FluidChannelError && (e.status & 255) === STATUS.NO_VALUE && e.reason.length > 0);
  const normal = m.f64.alternateDepth(rect(2), {value: 0.2, stdDev: 0.0001}, 2, 9.81);
  assert(Number.isFinite(normal.value));
});

test('JavaScript documents both call forms', async () => {
  const readme = await readFile('wasm/js/README.md', 'utf8');
  const page = await readFile('docs/wasm.md', 'utf8');
  const start = readme.indexOf('## Measured inputs and uncertainty');
  assert(start > readme.indexOf('## Functions') && start > readme.indexOf('## Quick start'), 'plain usage first');
  const section = readme.slice(start, readme.indexOf('\n## Accuracy'));
  assert(/do not change/u.test(section) && /independent/u.test(section));
  assert(section.includes('g[i] g[j] u[i] u[j] r[i][j]'));
  assert(page.includes('g[i] g[j] u[i] u[j] r[i][j]') && /independent/u.test(page));
  // The two examples print their `// output:` lines.
  const blocks = [...section.matchAll(/^```js\n([\s\S]*?)^```$/gmu)].map(b => b[1]);
  assert.equal(blocks.length, 2);
  const f64 = m.f64;
  const channel = {width: 3, bottom_width: 0, side_slope: 0, diameter: 0, kind: 0};
  const r = f64.flowArea({...channel, width: {value: 3, stdDev: 0.03}}, {value: 0.5, stdDev: 0.01});
  assert(blocks[0].includes(`// output: ${r.value} ${r.stdDev} [ 0.5, 0, 3 ] [ 'width', '', 'depth' ]`));
  const g = [r.gradient[0], r.gradient[2]];
  const u = [0.03, 0.01];
  let variance = 0;
  for (let i = 0; i < 2; i++) for (let j = 0; j < 2; j++) variance += g[i] * g[j] * u[i] * u[j] * [[1, 0.8], [0.8, 1]][i][j];
  assert(blocks[1].includes(`// output: ${Math.sqrt(variance)}`));
});
