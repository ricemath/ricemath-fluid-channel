import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-channel.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_FLUID_CHANNEL_WASM;
assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
const w = await load(readFileSync(wasmPath));
setEngine(w);

const rect = [[3, 0, 0, 0, 0]];
const trap = [[2, 2, 1.5, 0, 1]];
const nskg = [0.013, 0.001, 1, 9.81] as const;
const same: typeof assert.deepEqual = assert.deepEqual;

type Args = (d: number, q: number) => number[];
type Fn = (...a: unknown[]) => number;
const snake = (m: string): string => m.replace(/[A-Z]/gu, (c) => `_${c.toLowerCase()}`);
const cases: [string, Args][] = [
  ["gvfSlope", (d, q): number[] => [d, q, ...nskg]],
  ["profileClass", (d, q): number[] => [d, q, ...nskg]],
  ["manningDischarge", (d): number[] => [d, 0.013, 0.001, 1]],
  ["chezyDischarge", (d): number[] => [d, 50, 0.001]],
  ["criticalSlope", (_d, q): number[] => [q, 0.013, 1, 9.81]],
  ["manningRoughness", (d, q): number[] => [d, q, 0.001, 1]],
  ["chezyCoefficient", (d, q): number[] => [d, q, 0.001]],
  ["meanBoundaryShearStress", (d): number[] => [d, 0.001, 1000, 9.81]],
  ["rectangularWeirDischarge", (d): number[] => [2, d, 0.62, 9.81]],
  ["vNotchWeirDischarge", (d): number[] => [1.2, d, 0.58, 9.81]],
  ["broadCrestedWeirDischarge", (d): number[] => [2, d, 0.85, 9.81]],
  ["rectangularWeirHead", (_d, q): number[] => [2, q, 0.62, 9.81]],
  ["trapezoidalWeirDischarge", (d): number[] => [2, 0.25, d, 0.62, 9.81]],
  ["trapezoidalWeirHead", (_d, q): number[] => [2, 0.25, q, 0.62, 9.81]],
  ["vNotchWeirHead", (_d, q): number[] => [1.2, q, 0.58, 9.81]],
];

await test("the functions of part 3 equal the wrapper members bit for bit", (): void => {
  for (const [s, d, q] of [
    [rect, 0.8, 2],
    [trap, 0.5, 1.2],
  ] as const) {
    const [[width = 0, bottom_width = 0, side_slope = 0, diameter = 0, kind = 0] = []] = s;
    const a = { width, bottom_width, side_slope, diameter, kind };
    const r = { discharge: q, n: 0.013, slope: 0.001, k: 1, g: 9.81 };
    for (const [member, args] of cases) {
      const name = snake(member);
      const weir = name.includes("weir");
      const custom = (f as unknown as Record<string, Fn>)[name];
      assert.ok(custom, name);
      const native = (w.f64 as unknown as Record<string, Fn>)[member];
      assert.ok(native, member);
      same(
        custom(...(weir ? [] : [s]), ...args(d, q)),
        native(...(weir ? [] : [a]), ...args(d, q)),
        name,
      );
    }
    same(
      f.direct_step_length(s, q, ...nskg, [[d], [d * 1.2]], 4),
      w.f64.directStepLength(a, r, [d, d * 1.2], 4),
    );
    same(f.standard_step_depth(s, q, ...nskg, d, 10), w.f64.standardStepDepth(a, r, d, 10));
    same(
      f.standard_step_profile(
        s,
        [[q, ...nskg]],
        d,
        [
          [10, 20],
          [30, 40],
        ],
        [
          [0, 0],
          [0, 0],
        ],
      ),
      w.f64.standardStepProfile(a, r, d, [10, 20, 30, 40], [0, 0, 0, 0]).map((v) => [v]),
    );
  }
});

await test("one error input per module gives its Excel error", (): void => {
  const bad = { code: "#NUM!" };
  for (const fn of [
    (): number => f.gvf_slope(rect, -1, 2, ...nskg),
    (): number => f.standard_step_depth(rect, 2, ...nskg, 0.8, Number.NaN),
    (): number => f.manning_discharge(rect, 0.8, -0.013, 0.001, 1),
    (): number => f.rectangular_weir_discharge(-2, 0.3, 0.62, 9.81),
  ])
    assert.throws(fn, bad);
});

await test("direct step rejects invalid counts and ranges before calling the wrapper", (): void => {
  for (const steps of [0, -1, 1.5, Number.NaN, Number.POSITIVE_INFINITY, 2 ** 32]) {
    assert.throws((): number => f.direct_step_length(rect, 2, ...nskg, [[0.8, 1]], steps), {
      code: "#NUM!",
    });
  }
  for (const depths of [[], [[0.8]], [[0.8, 1, 2]]]) {
    assert.throws((): number => f.direct_step_length(rect, 2, ...nskg, depths, 4), {
      code: "#VALUE!",
    });
  }
});

await test("profile reach has exactly one row in field order", (): void => {
  for (const reach of [
    [],
    [[2, ...nskg, 0]],
    [
      [2, 0.013],
      [0.001, 1, 9.81],
    ],
  ]) {
    assert.throws((): number[][] => f.standard_step_profile(rect, reach, 0.8, [[10]], [[0]]), {
      code: "#VALUE!",
    });
  }
});
