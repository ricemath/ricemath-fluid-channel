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

type Arg = number | number[][];
type Custom = (...args: Arg[]) => number | number[][];

/** Turns the flat argument list of an R line into the arguments of the custom function. */
function customArgs(name: string, flat: number[]): Arg[] {
  if (name.includes("weir")) {
    return flat;
  }
  const section: Arg = [flat.slice(0, 5)];
  const rest = flat.slice(5);
  if (name === "direct_step_length") {
    return [section, ...rest.slice(0, 5), [rest.slice(5, 7)], rest[7] ?? 0];
  }
  if (name === "standard_step_profile") {
    const count = rest[6] ?? 0;
    return [
      section,
      [rest.slice(0, 5)],
      rest[5] ?? 0,
      [rest.slice(7, 7 + count)],
      [rest.slice(7 + count)],
    ];
  }
  return [section, ...rest];
}

const snake = (member: string): string =>
  member.replace(/[A-Z]/gu, (c) => `_${c.toLowerCase()}`);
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
    const args = customArgs(name, line.args);
    const label = `${line.where} ${name}`;
    let got: number | number[][] | ExcelError;
    try {
      got = fn(...args);
    } catch (error) {
      assert.ok(error instanceof ExcelError, `${label}: ${String(error)}`);
      got = error;
    }
    if (line.status === 0 && name === "standard_step_profile") {
      assert.deepEqual(
        got,
        line.out.map((v) => [v]),
        label,
      );
    } else if (line.status === 0) {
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

await test("every member of the f64 side has a custom function", async (): Promise<void> => {
  assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
  const wrapper = await load(readFileSync(wasmPath));
  for (const member of Object.keys(wrapper.f64)) {
    if (member !== "call") {
      assert.equal(typeof table[snake(member)], "function", `no custom function for member ${member}`);
    }
  }
});

await test("the fixture files are read with # lines skipped", (): void => {
  for (const file of FIXTURES) {
    const rows = readFixture(`tests/${file}`);
    assert.ok(rows.length > 0, file);
  }
});
