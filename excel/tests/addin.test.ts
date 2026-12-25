import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const path = (relative: string): string => fileURLToPath(new URL(relative, import.meta.url));
const tool = path("../tools/addin.mjs");
const scratch = mkdtempSync(join(tmpdir(), "addin-test-"));

function run(...args: string[]): { status: number | null; text: string } {
  const r = spawnSync("node", [tool, ...args], { encoding: "utf8" });
  return { status: r.status, text: r.stdout + r.stderr };
}

await test("functions-json --check passes on the head and the file holds 105 functions", (): void => {
  assert.equal(run("functions-json", "--check").status, 0);
  const json = JSON.parse(readFileSync(path("../generated/functions.json"), "utf8")) as {
    functions: unknown[];
  };
  assert.equal(json.functions.length, 105);
});

await test("one changed @param text fails --check and names the function", (): void => {
  const source = readFileSync(path("../src/functions.ts"), "utf8");
  const changed = source.replace(
    / \* @param discharge Discharge, at least 0/,
    " * @param discharge Flow, at least 0",
  );
  assert.notEqual(changed, source);
  const file = join(scratch, "functions.ts");
  writeFileSync(file, changed);
  const r = run("functions-json", "--check", "--src", file);
  assert.equal(r.status, 1);
  assert.match(r.text, /function CULVERT_FULL_FLOW_LOSS/);
});

await test("a @param without text fails and names the function", (): void => {
  const file = join(scratch, "bare.ts");
  writeFileSync(
    file,
    "/**\n * Adds.\n * @customfunction ADD_ONE\n * @param x\n * @returns Sum.\n */\nexport function add_one(x: number): number {\n  return x;\n}\n",
  );
  const r = run("functions-json", "--src", file, "--out", join(scratch, "bare.json"));
  assert.equal(r.status, 1);
  assert.match(r.text, /ADD_ONE/);
});

await test("check-manifest passes on the manifest", (): void => {
  assert.equal(run("check-manifest").status, 0);
});

await test("a wrong namespace or a missing resource fails check-manifest", (): void => {
  const xml = readFileSync(path("../manifest.xml"), "utf8");
  const wrongNamespace = join(scratch, "namespace.xml");
  writeFileSync(wrongNamespace, xml.replace('"FLUIDCHANNEL"', '"OTHER"'));
  const a = run("check-manifest", wrongNamespace);
  assert.equal(a.status, 1);
  assert.match(a.text, /namespace/);
  const missing = join(scratch, "resource.xml");
  writeFileSync(missing, xml.replace("excel/src/register.js", "excel/src/nowhere.js"));
  const b = run("check-manifest", missing);
  assert.equal(b.status, 1);
  assert.match(b.text, /nowhere\.js/);
});

await test("the map of register.ts holds every id of functions.json and no other", (): void => {
  const json = JSON.parse(readFileSync(path("../generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  const register = readFileSync(path("../src/register.ts"), "utf8");
  const map = /const FUNCTIONS[^{]*\{([\s\S]*?)\n\};/.exec(register)?.[1] ?? "";
  const ids = [...map.matchAll(/^\s+(\w+): f\.\w+,$/gm)].map((m) => m[1]);
  assert.deepEqual([...ids].sort(), json.functions.map((fn) => fn.id).sort());
});
