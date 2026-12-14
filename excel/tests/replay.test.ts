import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-channel.js";
import { ExcelError, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { readFixture, readResults } from "./lib/fixtures.ts";

const wasmPath = process.env.RICEMATH_FLUID_CHANNEL_WASM;
const resultsPath = process.env.RICEMATH_FLUID_CHANNEL_RESULTS;
const FIXTURES = [
  "fixtures/values.tsv",
  "fixtures/values_f32.tsv",
  "data/culvert_inverse.tsv",
  "data/culvert_inverse_f32.tsv",
];

type Custom = (...args: (number | number[][])[]) => number;
const table = functions as unknown as Record<string, Custom>;

await test("every R line of a bound function gives the same bits or the mapped error", async (): Promise<void> => {
  assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
  assert.ok(resultsPath, "RICEMATH_FLUID_CHANNEL_RESULTS must be set");
  const wrapper = await load(readFileSync(wasmPath));
  setEngine(wrapper);
  const lines = readResults(resultsPath);
  let replayed = 0;
  let unbound = 0;
  for (const line of lines) {
    const name = wrapper.functionNames[line.id] ?? "";
    const fn = table[name];
    if (typeof fn !== "function" || name.startsWith("culvert") || line.args.length === 0) {
      unbound++;
      continue;
    }
    const [w, b, s, d, k, ...rest] = line.args;
    const args: (number | number[][])[] = [[[w ?? 0, b ?? 0, s ?? 0, d ?? 0, k ?? 0]], ...rest];
    const label = `${line.where} ${name}`;
    let got: number | ExcelError;
    try {
      got = fn(...args);
    } catch (error) {
      assert.ok(error instanceof ExcelError, `${label}: ${String(error)}`);
      got = error;
    }
    if (line.status === 0) {
      assert.equal(typeof got, "number", `${label}: expected a value`);
      assert.ok(
        Object.is(got, line.out[0]),
        `${label}: ${String(got)} is not ${String(line.out[0])}`,
      );
    } else {
      assert.ok(got instanceof ExcelError, `${label}: expected an error`);
      const kind = line.status % 256;
      assert.equal(got.code, kind === 1 || kind === 3 ? "#NUM!" : "#VALUE!", label);
    }
    replayed++;
  }
  console.log(
    `replayed ${String(replayed)} R lines; ${String(unbound)} lines of unbound functions`,
  );
  assert.ok(replayed > 0);
});

await test("the fixture files are read with # lines skipped", (): void => {
  for (const file of FIXTURES) {
    const rows = readFixture(`tests/${file}`);
    assert.ok(rows.length > 0, file);
  }
});
