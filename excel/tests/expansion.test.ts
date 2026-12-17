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
