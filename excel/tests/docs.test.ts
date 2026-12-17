import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/fluid-channel.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = (relative: string): string => fileURLToPath(new URL(relative, import.meta.url));
const wasmPath = process.env.RICEMATH_FLUID_CHANNEL_WASM;
const doc = readFileSync(path("../../docs/excel.md"), "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->";
const fields = ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"];
const banned = [
  "factory-progress",
  "dev-0",
  "PLAN.md",
  "mutants",
  "lint standard",
  "fixture",
  "route O",
  "route X",
  "not yet published",
  "names no overlap",
];

type Cell = number | number[][];
type Call = (...args: Cell[]) => number | number[][];

/** Returns the body of the first code block of a language at or after an index. */
function block(language: string, from: number): string {
  const open = `\`\`\`${language}\n`;
  const start = doc.indexOf(open, from);
  assert.ok(start >= 0, `no ${language} block after index ${String(from)}`);
  const end = doc.indexOf("\n```", start + open.length);
  assert.ok(end >= 0, `the ${language} block is not closed`);
  return doc.slice(start + open.length, end);
}

/** Returns the value, or throws when it is missing. */
function need<T>(value: T | undefined): T {
  if (value === undefined) {
    throw new Error("missing value");
  }
  return value;
}

/** Splits the sections of the function part of the page, keyed by function id. */
function functionSections(): Map<string, string> {
  const map = new Map<string, string>();
  const parts = doc.split(/^### `FLUIDCHANNEL\.(\w+)`$/m);
  for (let i = 1; i < parts.length; i += 2) {
    const id = need(parts[i]);
    const body = need(need(parts[i + 1]).split(/^## /m)[0]);
    map.set(id, body);
  }
  return map;
}

/** Reads an argument: a number, or an Excel array constant such as {1,2;3,4}. */
function argument(text: string): Cell {
  if (!text.startsWith("{")) {
    return Number(text);
  }
  return JSON.parse(`[[${text.slice(1, -1).replaceAll(";", "],[")}]]`) as number[][];
}

/** Splits the argument list of a formula at the commas outside braces. */
function splitArguments(text: string): string[] {
  const out: string[] = [];
  let depth = 0;
  let current = "";
  for (const ch of text) {
    if (ch === "{") depth += 1;
    if (ch === "}") depth -= 1;
    if (ch === "," && depth === 0) {
      out.push(current.trim());
      current = "";
    } else {
      current += ch;
    }
  }
  out.push(current.trim());
  return out;
}

/** Shows a number as Excel shows it with 12 significant digits. */
function show(value: number): string {
  return String(Number(value.toPrecision(12)));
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

await test("the page has the user-page structure and no banned words", (): void => {
  assert.ok(doc.startsWith("# "), "the page starts with a title");
  assert.ok(doc.split("\n")[2]?.startsWith("**Languages:** "), "the Languages bar is missing");
  let last = -1;
  for (const heading of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    const at = doc.indexOf(`\n## ${heading}\n`);
    assert.ok(at > last, `section missing or out of order: ${heading}`);
    last = at;
  }
  for (const heading of ["Status", "Why this route", "Lint and tests"]) {
    assert.ok(!doc.includes(`\n## ${heading}\n`), `internal section: ${heading}`);
  }
  assert.ok(!doc.includes("TODO"));
  const before = doc.slice(0, doc.indexOf("\n## Technical notes\n")).toLowerCase();
  for (const word of banned) {
    assert.ok(!before.includes(word.toLowerCase()), `banned text: ${word}`);
  }
  assert.ok(doc.includes("**[justanyone.com](https://justanyone.com)** is the home page"));
  assert.ok(doc.trimEnd().endsWith("\n<!-- user-page -->"));
});

await test("every function has a section with the 7 fields and a checked example", async (): Promise<void> => {
  assert.ok(wasmPath, "RICEMATH_FLUID_CHANNEL_WASM must be set");
  const json = JSON.parse(readFileSync(path("../generated/functions.json"), "utf8")) as {
    functions: { id: string; parameters: { name: string }[] }[];
  };
  // The expansion functions (expansion.ts) are outside this page; expansion.test.ts checks them.
  const main = json.functions.filter((f) => f.id.toLowerCase() in functions);
  assert.equal(main.length, 40);
  setEngine(await load(readFileSync(wasmPath)));
  const sections = functionSections();
  assert.equal(sections.size, 40);
  const exports = functions as unknown as Record<string, Call>;
  for (const f of main) {
    const body = sections.get(f.id);
    assert.ok(body !== undefined, `docs/excel.md has no section for ${f.id}`);
    assert.ok(doc.includes(`FLUIDCHANNEL.${f.id}\``), `the index does not name ${f.id}`);
    assert.ok(body.includes("**In plain words:**"), `${f.id}: In plain words`);
    for (const field of fields.slice(1)) {
      assert.ok(body.includes(`**${field}:**`), `${f.id}: field ${field} is missing`);
    }
    assert.ok(body.includes("| Name | Type | Unit | Meaning | Limits |"), `${f.id}: Inputs table`);
    for (const p of f.parameters) {
      assert.ok(body.includes(`| \`${p.name}\` |`), `${f.id}: input ${p.name} is not in the table`);
    }
    const example = new RegExp(`^=FLUIDCHANNEL\\.${f.id}\\((.*)\\) -> (.*)$`, "m").exec(body);
    assert.ok(example, `${f.id}: no example line`);
    const args = splitArguments(need(example[1])).map(argument);
    assert.equal(args.length, f.parameters.length, `${f.id}: wrong number of arguments`);
    const call = need(exports[f.id.toLowerCase()]);
    const value = call(...args);
    const text = Array.isArray(value)
      ? `{${value.map((row) => row.map(show).join(",")).join(";")}}`
      : show(value);
    assert.equal(text, example[2], `${f.id}: the printed result differs`);
  }
});
