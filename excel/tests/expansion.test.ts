import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { loadExpansion } from "../../wasm/js/fluid-channel.js";
import { ExcelError } from "../src/engine.ts";
import * as functions from "../src/expansion.ts";

const wasmPath = process.env.RICEMATH_FLUID_CHANNEL_WASM;
type Custom = (...args: number[]) => number;
const table = functions as unknown as Record<string, Custom>;

// Columns of the Rust reference tables that are the inputs of each function.
const columns: Readonly<Record<string, readonly number[]>> = {
  parabola_area: [1, 2],
  parabola_wetted_perimeter: [1, 2],
  parabola_top_width: [1, 2],
  parabola_hydraulic_radius: [1, 2],
  compound_flow_area: [1, 2, 3, 4, 5, 6],
  compound_wetted_perimeter: [1, 2, 3, 4, 5, 6],
  compound_top_width: [1, 2, 3, 4, 5, 6],
  compound_hydraulic_radius: [1, 2, 3, 4, 5, 6],
  compound_conveyance_dcm: [1, 2, 3, 4, 5, 6, 7, 8, 9],
  compound_conveyance_scm: [1, 2, 3, 4, 5, 6, 7, 8, 9],
  shields_parameter: [1, 3, 4, 5, 6],
  critical_shear_stress: [2, 3, 4, 5, 6],
  bedload_mpm: [1, 2, 3, 4, 5, 6],
  bedload_eb: [1, 2, 3, 4, 5, 6, 7],
};

await test("every expansion function agrees with the reference tables of the Rust tests", async (): Promise<void> => {
  assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
  functions.setExpansion(await loadExpansion(readFileSync(wasmPath)));
  const seen = new Set<string>();
  for (const file of ["tests/data/shapes.tsv", "tests/data/sediment.tsv"]) {
    const lines = readFileSync(file, "utf8").trimEnd().split("\n");
    for (const line of lines.filter((l) => !l.startsWith("#")).slice(1)) {
      const fields = line.split("\t");
      const name = fields[0] ?? "";
      const inputs = columns[name];
      const fn = table[name];
      assert.ok(inputs !== undefined && fn !== undefined, `no custom function: ${name}`);
      const actual = fn(...inputs.map((i) => Number(fields[i])));
      const expected = Number(fields.at(-1));
      assert.ok(Math.abs(actual - expected) <= 1e-12 * Math.abs(expected), line);
      seen.add(name);
    }
  }
  assert.deepEqual([...seen].sort(), Object.keys(columns).sort());
});

await test("an invalid expansion input throws #NUM! naming the input", async (): Promise<void> => {
  assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
  functions.setExpansion(await loadExpansion(readFileSync(wasmPath)));
  assert.throws(
    () => functions.parabola_area(0, 4),
    (error: unknown): boolean =>
      error instanceof ExcelError && error.code === "#NUM!" && error.message.includes("c"),
  );
});

type Row = (number | string)[][];
type CustomU = (...args: number[]) => Row;
const tableU = functions as unknown as Record<string, CustomU>;

await test("every expansion _u form agrees with the plain function and the slope of the plain function", async (): Promise<void> => {
  assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
  functions.setExpansion(await loadExpansion(readFileSync(wasmPath)));
  const seen = new Set<string>();
  for (const file of ["tests/data/shapes.tsv", "tests/data/sediment.tsv"]) {
    const lines = readFileSync(file, "utf8").trimEnd().split("\n");
    for (const line of lines.filter((l) => !l.startsWith("#")).slice(1)) {
      const fields = line.split("\t");
      const name = fields[0] ?? "";
      const inputs = (columns[name] ?? []).map((i) => Number(fields[i]));
      const plain = table[name];
      const measured = tableU[`${name}_u`];
      assert.ok(plain !== undefined && measured !== undefined, `no _u function: ${name}`);
      const zeros = inputs.map(() => 0);
      const exact = measured(...inputs, ...zeros)[0] ?? [];
      assert.equal(exact[0], plain(...inputs), line);
      assert.equal(exact[1], 0, line);
      // One measured input: std_dev is |d value / d input| u, checked by a central difference.
      const u = 1e-3;
      for (let k = 0; k < inputs.length; k += 1) {
        const x = inputs[k] ?? 0;
        const h = Math.max(Math.abs(x), 1e-3) * 1e-6;
        const up = inputs.map((v, i) => (i === k ? v + h : v));
        const down = inputs.map((v, i) => (i === k ? v - h : v));
        let slope: number;
        try {
          slope = (plain(...up) - plain(...down)) / (2 * h);
        } catch {
          continue; // the difference leaves the domain of the function
        }
        const sdv = zeros.map((_, i) => (i === k ? u : 0));
        let result: (number | string)[];
        try {
          result = measured(...inputs, ...sdv)[0] ?? [];
        } catch (error) {
          // The library refuses a spread at a step of the function (no_value).
          assert.ok(error instanceof ExcelError && error.message.includes("no_value"), line);
          continue;
        }
        if (result[2] !== "") continue; // near a limit: the slope is one-sided, the note says so
        const got = result[1] as number;
        const want = Math.abs(slope) * u;
        assert.ok(
          Math.abs(got - want) <= 1e-4 * Math.max(want, 1e-12),
          `${line} input ${String(k)} got ${String(got)} want ${String(want)}`,
        );
      }
      seen.add(name);
    }
  }
  assert.deepEqual([...seen].sort(), Object.keys(columns).sort());
});

await test("an invalid input of an _u form throws #NUM! naming the input", async (): Promise<void> => {
  assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
  functions.setExpansion(await loadExpansion(readFileSync(wasmPath)));
  assert.throws(
    () => functions.parabola_area_u(0, 4, 0, 0),
    (error: unknown): boolean =>
      error instanceof ExcelError && error.code === "#NUM!" && error.message.includes("c"),
  );
});

await test("coverage: every function of the C headers has a custom function, and an _u form when C has one", async (): Promise<void> => {
  const names = new Set<string>();
  for (const file of ["ricemath_fluidchannel.h", "ricemath_fluidchannel_expansion.h"]) {
    const text = readFileSync(`capi/include/${file}`, "utf8");
    for (const m of text.matchAll(/^int32_t rm_fluidchannel_(\w+)\(/gm)) {
      const name = m[1] ?? "";
      // The number forms of this language come with their own task.
      if (!/_(f32|ratio|i64)$/.test(name)) names.add(name);
    }
  }
  const uncertainHeader = readFileSync("capi/include/ricemath_fluid_channel_uncertain.h", "utf8");
  const core = await import("../src/functions.ts");
  const unc = await import("../src/uncertain.ts");
  const all = { ...core, ...functions, ...unc } as unknown as Record<string, unknown>;
  // Functions of the C library that are not custom functions of a sheet, each with its reason.
  const exceptions: Readonly<Record<string, string>> = {
    error_kind: "maps an error code of the C library; a sheet shows its own error value",
  };
  const missing: string[] = [];
  for (const n of [...names].sort()) {
    if (exceptions[n] !== undefined) continue;
    if (typeof all[n] !== "function") missing.push(n);
    const hasU = uncertainHeader.includes(`int32_t rm_fluidchannel_${n}_u(`);
    if (hasU && typeof all[`${n}_u`] !== "function") missing.push(`${n}_u`);
  }
  assert.deepEqual(missing, [], `functions that are not in excel/: ${missing.join(", ")}`);
});
