import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const path = (relative: string): string => fileURLToPath(new URL(relative, import.meta.url));
const wasmPath = process.env.RICEMATH_FLUID_CHANNEL_WASM;
const doc = readFileSync(path("../../docs/excel.md"), "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->";

/** Returns the body of the first code block of a language at or after an index. */
function block(language: string, from: number): string {
  const open = `\`\`\`${language}\n`;
  const start = doc.indexOf(open, from);
  assert.ok(start >= 0, `no ${language} block after index ${String(from)}`);
  const end = doc.indexOf("\n```", start + open.length);
  assert.ok(end >= 0, `the ${language} block is not closed`);
  return doc.slice(start + open.length, end);
}

await test("the example output equals the block after the marker", (): void => {
  assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
  const at = doc.indexOf(marker);
  assert.ok(at >= 0, "the marker line is missing in docs/excel.md");
  const r = spawnSync(
    process.execPath,
    ["--experimental-strip-types", path("../examples/example.ts"), wasmPath],
    { encoding: "utf8" },
  );
  assert.equal(r.status, 0, r.stderr);
  const actual = r.stdout.trimEnd().split("\n");
  const expected = block("text", at).split("\n");
  for (let i = 0; i < Math.max(actual.length, expected.length); i += 1) {
    assert.equal(
      actual[i],
      expected[i],
      `output line ${String(i + 1)} differs: ${String(expected[i])}`,
    );
  }
});

await test("the ts block equals the source of the example", (): void => {
  const at = doc.indexOf(marker);
  assert.ok(at >= 0, "the marker line is missing in docs/excel.md");
  const source = readFileSync(path("../examples/example.ts"), "utf8").trimEnd();
  assert.equal(block("ts", at), source);
});

await test("the document names every id of functions.json and has no TODO", (): void => {
  const json = JSON.parse(readFileSync(path("../generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  assert.equal(json.functions.length, 40);
  for (const f of json.functions) {
    assert.ok(doc.includes(`FLUIDCHANNEL.${f.id}\``), `docs/excel.md does not name ${f.id}`);
  }
  assert.ok(!doc.includes("TODO"));
  for (const heading of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(doc.includes(`\n## ${heading}\n`), `section missing: ${heading}`);
  }
});
