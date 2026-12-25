import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-channel.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as unc from "../src/uncertain.ts";

const wasmPath = process.env.RICEMATH_FLUID_CHANNEL_WASM;
assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
setEngine(await load(readFileSync(wasmPath)));

const bits = (x: number): bigint => {
  const v = new DataView(new ArrayBuffer(8));
  v.setFloat64(0, x);
  return v.getBigUint64(0);
};
const close = (a: number, b: number): boolean =>
  Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(b), 1e-6);

type Fn = (...a: never[]) => number;
type FnU = (...a: never[]) => (number | string)[][];
const SECTIONS: Record<string, (a: number, b: number) => number[]> = {
  rect: (a) => [a, 0, 0, 0, 0],
  trap: (a, b) => [0, a, b, 0, 1],
  tri: (a) => [0, 0, a, 0, 2],
  circ: (a) => [0, 0, 0, a, 3],
};
const ZERO = [[0, 0, 0, 0, 0]];

await test("_U value and std_dev agree with tests/data/uncertain_reference.tsv", (): void => {
  const text = readFileSync(
    new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
    "utf8",
  );
  let rows = 0;
  for (const line of text.split("\n")) {
    if (line === "" || line.startsWith("#")) continue;
    const c = line.split("\t");
    const n = (i: number): number => Number(c[i]);
    const make = SECTIONS[c[1] ?? ""];
    if (make === undefined) continue; // rows of other functions: no add-in function with this section
    const name = c[0] ?? "";
    const f = (plain as unknown as Record<string, Fn>)[name];
    const fu = (unc as unknown as Record<string, FnU>)[`${name}_u`];
    if (
      f === undefined ||
      fu === undefined ||
      name === "jump_head_loss" ||
      name === "sequent_depth"
    )
      continue;
    const section = [make(n(2), n(3))];
    const exactRow = fu(section as never, n(4) as never, ZERO as never, 0 as never)[0] ?? [];
    assert.equal(bits(exactRow[0] as number), bits(f(section as never, n(4) as never)), line);
    assert.equal(exactRow[1], 0, line);
    assert.equal(exactRow[2], "", line);
    // One measured input (the depth): std_dev is |d value / d depth| u.
    const row = fu(section as never, n(4) as never, ZERO as never, 0.001 as never)[0] ?? [];
    assert.equal(bits(row[0] as number), bits(exactRow[0] as number), line);
    if (row[2] === "") assert.ok(close(row[1] as number, Math.abs(n(7)) * 0.001), line);
    rows += 1;
  }
  assert.ok(rows >= 40, `rows checked: ${String(rows)}`);
});

await test("_U with an empty std_dev cell counts it as 0", (): void => {
  const r = unc.flow_area_u([[3, 0, 0, 0, 0]], 0.5, [["", "", "", "", ""]] as never, "" as never);
  assert.deepEqual(r, [[1.5, 0, ""]]);
});

await test("_U with a bad std_dev names std_dev; near_limit is a note", (): void => {
  assert.throws(() => unc.flow_area_u([[3, 0, 0, 0, 0]], 0.5, ZERO, -1), /std_dev/);
  const r = unc.flow_area_u([[3, 0, 0, 0, 0]], 0.5, ZERO, 0.4)[0] ?? [];
  assert.match(String(r[2]), /^near_limit: depth$/);
  assert.equal(typeof r[0], "number");
});

await test("plain functions are unchanged next to the _U ones", (): void => {
  assert.equal(plain.flow_area([[3, 0, 0, 0, 0]], 0.5), 1.5);
  assert.equal(Object.keys(unc).filter((k) => k.endsWith("_u")).length, 37);
});
