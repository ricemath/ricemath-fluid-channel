import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-channel.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { readResults } from "./lib/fixtures.ts";

const wasmPath = process.env.RICEMATH_FLUID_CHANNEL_WASM;
assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
const w = await load(readFileSync(wasmPath));
setEngine(w);

const rect = [[3, 0, 0, 0, 0]];
const nskg = [0.013, 0.001, 1, 9.81] as const;
const members = `gvfSlope directStepLength profileClass standardStepDepth standardStepProfile
manningDischarge chezyDischarge criticalSlope manningRoughness chezyCoefficient meanBoundaryShearStress
rectangularWeirDischarge vNotchWeirDischarge broadCrestedWeirDischarge rectangularWeirHead
trapezoidalWeirDischarge trapezoidalWeirHead vNotchWeirHead`.split(/\s+/u);
type Arg = number | number[][];
const custom = f as unknown as Record<string, (...args: Arg[]) => number | number[][]>;

await test("each part 3 member equals its wrapper for two distinct valid inputs", (): void => {
  const results = process.env.RICEMATH_FLUID_CHANNEL_RESULTS;
  assert.ok(results, "RICEMATH_FLUID_CHANNEL_RESULTS must be set");
  const rows = readResults(results).filter((r) => r.status === 0);
  for (const member of members) {
    const name = member.replace(/[A-Z]/gu, (c) => `_${c.toLowerCase()}`);
    const samples = rows.filter((r) => w.functionNames[r.id] === name).slice(0, 2);
    assert.equal(samples.length, 2, member);
    assert.notDeepEqual(samples[0]?.args, samples[1]?.args, member);
    for (const { args } of samples) {
      const section = [args.slice(0, 5)];
      const r = args.slice(5);
      let input: Arg[] = name.includes("weir") ? args : [section, ...r];
      if (name === "direct_step_length")
        input = [section, ...r.slice(0, 5), [r.slice(5, 7)], r[7] ?? 0];
      if (name === "standard_step_profile") {
        const at = 7 + (r[6] ?? 0);
        input = [section, [r.slice(0, 5)], r[5] ?? 0, [r.slice(7, at)], [r.slice(at)]];
      }
      const fn = custom[name];
      assert.ok(fn, member);
      const expected = w.f64.call(name, args);
      assert.deepEqual(fn(...input), Array.isArray(expected) ? expected.map((v) => [v]) : expected);
    }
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
  const direct = (depths: number[][], steps = 4): number =>
    f.direct_step_length(rect, 2, ...nskg, depths, steps);
  for (const steps of [0, -1, 1.5, Number.NaN, Number.POSITIVE_INFINITY, 2 ** 32])
    assert.throws(() => direct([[0.8, 1]], steps), { code: "#NUM!" });
  for (const depths of [[], [[0.8]], [[0.8, 1, 2]]])
    assert.throws(() => direct(depths), { code: "#VALUE!" });
});

await test("profile reach has exactly one row in field order", (): void => {
  for (const reach of [
    [],
    [[2, ...nskg, 0]],
    [
      [2, 0.013],
      [0.001, 1, 9.81],
    ],
  ])
    assert.throws(() => f.standard_step_profile(rect, reach, 0.8, [[10]], [[0]]), {
      code: "#VALUE!",
    });
});
