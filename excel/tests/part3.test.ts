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
const reach = (d: number) => ({ discharge: d, n: 0.013, slope: 0.001, k: 1, g: 9.81 });
const same = (got: number, want: number, label: string): void => {
  assert.ok(Object.is(got, want), `${label}: ${String(got)} is not ${String(want)}`);
};

await test("gvf, step and uniform functions equal the wrapper members bit for bit", (): void => {
  for (const [s, d, q] of [
    [rect, 0.8, 2],
    [trap, 0.5, 1.2],
  ] as const) {
    const a = sec(s);
    same(
      f.gvf_slope(s, d, q, 0.013, 0.001, 1, 9.81),
      w.f64.gvfSlope(a, d, q, 0.013, 0.001, 1, 9.81),
      "gvf_slope",
    );
    same(
      f.profile_class(s, d, q, 0.013, 0.001, 1, 9.81),
      w.f64.profileClass(a, d, q, 0.013, 0.001, 1, 9.81),
      "profile_class",
    );
    same(
      f.direct_step_length(s, q, 0.013, 0.001, 1, 9.81, [[d, d * 1.2]], 4),
      w.f64.directStepLength(a, reach(q), [d, d * 1.2], 4),
      "direct_step_length",
    );
    same(
      f.standard_step_depth(s, q, 0.013, 0.001, 1, 9.81, d, 10),
      w.f64.standardStepDepth(a, reach(q), d, 10),
      "standard_step_depth",
    );
    const r = [[q, 0.013, 0.001, 1, 9.81]];
    assert.deepEqual(
      f.standard_step_profile(s, r, d, [[0, 10, 20]], [[0, 0, 0]]),
      w.f64.standardStepProfile(a, reach(q), d, [0, 10, 20], [0, 0, 0]).map((v) => [v]),
    );
    same(
      f.manning_discharge(s, d, 0.013, 0.001, 1),
      w.f64.manningDischarge(a, d, 0.013, 0.001, 1),
      "manning_discharge",
    );
    same(
      f.chezy_discharge(s, d, 50, 0.001),
      w.f64.chezyDischarge(a, d, 50, 0.001),
      "chezy_discharge",
    );
    same(
      f.critical_slope(s, q, 0.013, 1, 9.81),
      w.f64.criticalSlope(a, q, 0.013, 1, 9.81),
      "critical_slope",
    );
    same(
      f.manning_roughness(s, d, q, 0.001, 1),
      w.f64.manningRoughness(a, d, q, 0.001, 1),
      "manning_roughness",
    );
    same(
      f.chezy_coefficient(s, d, q, 0.001),
      w.f64.chezyCoefficient(a, d, q, 0.001),
      "chezy_coefficient",
    );
    same(
      f.mean_boundary_shear_stress(s, d, 0.001, 1000, 9.81),
      w.f64.meanBoundaryShearStress(a, d, 0.001, 1000, 9.81),
      "mean_boundary_shear_stress",
    );
  }
});

await test("weir functions equal the wrapper members bit for bit", (): void => {
  for (const [x, h, q] of [
    [2, 0.3, 0.5],
    [1.5, 0.45, 0.2],
  ] as const) {
    same(
      f.rectangular_weir_discharge(x, h, 0.62, 9.81),
      w.f64.rectangularWeirDischarge(x, h, 0.62, 9.81),
      "rect",
    );
    same(
      f.v_notch_weir_discharge(1.2, h, 0.58, 9.81),
      w.f64.vNotchWeirDischarge(1.2, h, 0.58, 9.81),
      "v",
    );
    same(
      f.broad_crested_weir_discharge(x, h, 0.85, 9.81),
      w.f64.broadCrestedWeirDischarge(x, h, 0.85, 9.81),
      "broad",
    );
    same(
      f.rectangular_weir_head(x, q, 0.62, 9.81),
      w.f64.rectangularWeirHead(x, q, 0.62, 9.81),
      "rect head",
    );
    same(
      f.trapezoidal_weir_discharge(x, 0.25, h, 0.62, 9.81),
      w.f64.trapezoidalWeirDischarge(x, 0.25, h, 0.62, 9.81),
      "trap",
    );
    same(
      f.trapezoidal_weir_head(x, 0.25, q, 0.62, 9.81),
      w.f64.trapezoidalWeirHead(x, 0.25, q, 0.62, 9.81),
      "trap head",
    );
    same(
      f.v_notch_weir_head(1.2, q, 0.58, 9.81),
      w.f64.vNotchWeirHead(1.2, q, 0.58, 9.81),
      "v head",
    );
  }
});

await test("one error input per module gives its Excel error", (): void => {
  assert.throws(() => f.gvf_slope(rect, -1, 2, 0.013, 0.001, 1, 9.81), { code: "#NUM!" });
  assert.throws(() => f.standard_step_depth(rect, 2, 0.013, 0.001, 1, 9.81, 0.8, Number.NaN), {
    code: "#NUM!",
  });
  assert.throws(() => f.direct_step_length(rect, 2, 0.013, 0.001, 1, 9.81, [[0.8, 1]], 1.5), {
    code: "#NUM!",
  });
  assert.throws(() => f.manning_discharge(rect, 0.8, -0.013, 0.001, 1), { code: "#NUM!" });
  assert.throws(() => f.rectangular_weir_discharge(-2, 0.3, 0.62, 9.81), { code: "#NUM!" });
  assert.throws(() => f.manning_discharge([[3, 0, 0, 0, 9]], 0.8, 0.013, 0.001, 1), {
    code: "#NUM!",
  });
});
