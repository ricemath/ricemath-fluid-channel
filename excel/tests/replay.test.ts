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

function customArgs(name: string, flat: number[]): Arg[] {
  if (name.startsWith("culvert")) return [[flat.slice(0, 7)], ...flat.slice(7)];
  const section: Arg = [flat.slice(0, 5)];
  const rest = flat.slice(5);
  const at = 7 + (rest[6] ?? 0);
  const shaped: Record<string, Arg[]> = {
    direct_step_length: [section, ...rest.slice(0, 5), [rest.slice(5, 7)], rest[7] ?? 0],
    standard_step_profile: [
      section,
      [rest.slice(0, 5)],
      rest[5] ?? 0,
      [rest.slice(7, at)],
      [rest.slice(at)],
    ],
  };
  return name.includes("weir") ? flat : (shaped[name] ?? [section, ...rest]);
}

const snake = (member: string): string => member.replace(/[A-Z]/gu, (c) => `_${c.toLowerCase()}`);
const table = functions as unknown as Record<string, Custom>;

function checkBindings(members: string[], custom: Record<string, Custom>): void {
  const source = readFileSync("excel/src/functions.ts", "utf8");
  const ids = [...source.matchAll(/@customfunction ([A-Z_]+)/gu)].map((match) => match[1]);
  for (const member of members.filter((m) => m !== "call")) {
    const name = snake(member);
    assert.equal(typeof custom[name], "function", `no custom function for member ${member}`);
    assert.equal(
      ids.filter((id) => id === name.toUpperCase()).length,
      1,
      `expected one custom function declaration for member ${member}`,
    );
  }
}

await test("every R line of a bound function gives the same bits or the mapped error", async (): Promise<void> => {
  assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
  assert.ok(resultsPath, "RICEMATH_FLUID_CHANNEL_RESULTS must be set");
  const wrapper = await load(readFileSync(wasmPath));
  setEngine(wrapper);
  const lines = readResults(resultsPath);
  let replayed = 0;
  const seen = new Set<string>();
  for (const line of lines) {
    const name = wrapper.functionNames[line.id] ?? "";
    const fn = table[name];
    assert.ok(typeof fn === "function", `no custom function for member ${name}`);
    seen.add(name);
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
  for (const name of wrapper.functionNames) {
    assert.ok(seen.has(name), `no replayed R line for member ${name}`);
  }
  console.log(`replayed ${String(replayed)} R lines; all f64 members covered`);
  assert.equal(replayed, lines.length);
});

await test("every member of the f64 side has a custom function", async (): Promise<void> => {
  assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
  const wrapper = await load(readFileSync(wasmPath));
  checkBindings(Object.keys(wrapper.f64), table);
});

await test("a missing custom function fails and names the wrapper member", (): void => {
  const { gvf_slope: omitted, ...missing } = table;
  assert.equal(typeof omitted, "function");
  assert.throws((): void => {
    checkBindings(["gvfSlope"], missing);
  }, /no custom function for member gvfSlope/u);
});

await test("the fixture files are read with # lines skipped", (): void => {
  for (const file of FIXTURES) {
    const rows = readFixture(`tests/${file}`);
    assert.ok(rows.length > 0, file);
  }
});
