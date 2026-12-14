import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-channel.js";
import type { Section } from "../../wasm/js/fluid-channel.d.ts";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_FLUID_CHANNEL_WASM;
assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
const w = await load(readFileSync(wasmPath));
setEngine(w);

const rect = [[3, 0, 0, 0, 0]];
const trap = [[2, 2, 1.5, 0, 1]];
const sec = (s: number[][]): Section => {
  const [width = 0, bottom_width = 0, side_slope = 0, diameter = 0, kind = 0] = s[0] ?? [];
  return { width, bottom_width, side_slope, diameter, kind };
};
const nskg = [0.013, 0.001, 1, 9.81] as const;
const reach = (d: number) => ({ discharge: d, n: 0.013, slope: 0.001, k: 1, g: 9.81 });
const same = (got: number, want: number, label: string): void => {
  assert.ok(Object.is(got, want), `${label}: ${String(got)} is not ${String(want)}`);
};

type Args = (s: number[][], d: number, q: number) => number[];
const snake = (m: string): string => m.replace(/[A-Z]/gu, (c) => `_${c.toLowerCase()}`);
const call = (fn: unknown, args: unknown[]): number => (fn as (...a: unknown[]) => number)(...args);
const sectionCases: [string, Args][] = [
  ["gvfSlope", (s, d, q) => [s, d, q, ...nskg]],
  ["profileClass", (s, d, q) => [s, d, q, ...nskg]],
  ["manningDischarge", (s, d) => [s, d, 0.013, 0.001, 1]],
  ["chezyDischarge", (s, d) => [s, d, 50, 0.001]],
  ["criticalSlope", (s, _d, q) => [s, q, 0.013, 1, 9.81]],
  ["manningRoughness", (s, d, q) => [s, d, q, 0.001, 1]],
  ["chezyCoefficient", (s, d, q) => [s, d, q, 0.001]],
  ["meanBoundaryShearStress", (s, d) => [s, d, 0.001, 1000, 9.81]],
  ["rectangularWeirDischarge", (_s, d) => [2, d, 0.62, 9.81]],
  ["vNotchWeirDischarge", (_s, d) => [1.2, d, 0.58, 9.81]],
  ["broadCrestedWeirDischarge", (_s, d) => [2, d, 0.85, 9.81]],
  ["rectangularWeirHead", (_s, _d, q) => [2, q, 0.62, 9.81]],
  ["trapezoidalWeirDischarge", (_s, d) => [2, 0.25, d, 0.62, 9.81]],
  ["trapezoidalWeirHead", (_s, _d, q) => [2, 0.25, q, 0.62, 9.81]],
  ["vNotchWeirHead", (_s, _d, q) => [1.2, q, 0.58, 9.81]],
];

await test("the functions of part 3 equal the wrapper members bit for bit", (): void => {
  for (const [s, d, q] of [
    [rect, 0.8, 2],
    [trap, 0.5, 1.2],
  ] as const) {
    const a = sec(s);
    const r = reach(q);
    for (const [member, args] of sectionCases) {
      const name = snake(member);
      const fn = (f as Record<string, unknown>)[name];
      const mine = args(s, d, q);
      const theirs = name.includes("weir") ? mine : [a, ...mine.slice(1)];
      same(
        call(fn, mine),
        call((w.f64 as unknown as Record<string, unknown>)[member], theirs),
        name,
      );
    }
    const dl = f.direct_step_length(s, q, ...nskg, [[d, d * 1.2]], 4);
    same(dl, w.f64.directStepLength(a, r, [d, d * 1.2], 4), "direct_step_length");
    const sd = f.standard_step_depth(s, q, ...nskg, d, 10);
    same(sd, w.f64.standardStepDepth(a, r, d, 10), "standard_step_depth");
    assert.deepEqual(
      f.standard_step_profile(s, [[q, ...nskg]], d, [[0, 10, 20]], [[0, 0, 0]]),
      w.f64.standardStepProfile(a, r, d, [0, 10, 20], [0, 0, 0]).map((v) => [v]),
    );
  }
});

await test("one error input per module gives its Excel error", (): void => {
  const bad = { code: "#NUM!" };
  assert.throws(() => f.gvf_slope(rect, -1, 2, ...nskg), bad);
  assert.throws(() => f.standard_step_depth(rect, 2, ...nskg, 0.8, Number.NaN), bad);
  assert.throws(() => f.direct_step_length(rect, 2, ...nskg, [[0.8, 1]], 1.5), bad);
  assert.throws(() => f.manning_discharge(rect, 0.8, -0.013, 0.001, 1), bad);
  assert.throws(() => f.rectangular_weir_discharge(-2, 0.3, 0.62, 9.81), bad);
  assert.throws(() => f.manning_discharge([[3, 0, 0, 0, 9]], 0.8, 0.013, 0.001, 1), bad);
});
