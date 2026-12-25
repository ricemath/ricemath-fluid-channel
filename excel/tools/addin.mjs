// Add-in tool: functions.json from the JSDoc, manifest check, and the add-in build.
// Usage: node addin.mjs functions-json [--check] [--src <ts>] [--out <json>]
//        node addin.mjs check-manifest [manifest.xml]
//        node addin.mjs build <out-dir>
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { expansionSource } from "./gen_expansion.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const excel = join(root, "excel");
const BASE_URL = "https://localhost:3000/";
const WASM_NAME = "ricemath_fluid_channel_wasm.wasm";
// The files the build writes under <out>; manifest URLs must name one of these.
const BUILD_FILES = [
  "excel/src/register.js",
  "excel/src/functions.html",
  "excel/generated/functions.json",
  "excel/manifest.xml",
  "wasm/js/fluid-channel.js",
];

function fail(message) {
  console.error(`addin: ${message}`);
  process.exit(1);
}

/** Cleans a JSDoc block into lines without the leading star. */
function docLines(block) {
  return block.split("\n").map((line) => line.replace(/^\s*\*? ?/, "").trimEnd());
}

/** Reads the `@customfunction` blocks of one source text. */
export function parseSource(text) {
  const found = [];
  const re = /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([\s\S]*?)\)\s*:\s*([\w[\]]+)\s*\{/g;
  for (const m of text.matchAll(re)) {
    const lines = docLines(m[1]);
    const id = lines.map((l) => /^@customfunction\s+(\w+)/.exec(l)?.[1]).find(Boolean);
    if (id === undefined || lines.some((l) => l.includes("Reserved ABI member"))) continue;
    const tags = [];
    const description = [];
    for (const line of lines) {
      if (line.startsWith("@")) tags.push(line);
      else if (tags.length > 0) tags[tags.length - 1] += ` ${line}`;
      else description.push(line);
    }
    const docs = new Map();
    for (const tag of tags) {
      const p = /^@param\s+(\w+)\s*(.*)$/.exec(tag);
      if (p) docs.set(p[1], p[2].trim());
    }
    const desc = description.join(" ").trim();
    if (desc === "") fail(`${id}: the block has no description`);
    const types = {
      Grid: "matrix",
      "number[][]": "matrix",
      "Cell[][]": "matrix",
      N: "scalar",
      number: "scalar",
    };
    const dim = (t) => types[t.trim()] ?? fail(`${id}: unknown type ${t}`);
    const parameters = m[3]
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean)
      .map((s) => {
        const [name, type] = s.split(":");
        const text = docs.get(name.trim());
        if (!text) fail(`${id}: @param ${name.trim()} has no text`);
        return { name: name.trim(), description: text, type: "number", dimensionality: dim(type) };
      });
    const result = { type: "number", dimensionality: dim(m[4]) };
    found.push({ id, name: id, description: desc, parameters, result });
  }
  return found;
}

function functionsJson(args) {
  const opt = (flag, fallback) => (args.includes(flag) ? args[args.indexOf(flag) + 1] : fallback);
  const gen = join(excel, "generated/expansion.ts");
  if (!args.includes("--src") && args.includes("--check")) {
    if (!existsSync(gen) || readFileSync(gen, "utf8") !== expansionSource()) {
      fail("excel/generated/expansion.ts is stale; run functions-json");
    }
  } else if (!args.includes("--src")) {
    writeFileSync(gen, expansionSource());
  }
  const srcs = args.includes("--src")
    ? [opt("--src")]
    : readdirSync(join(excel, "src"))
        .filter((f) => f.endsWith(".ts"))
        .map((f) => join(excel, "src", f))
        .concat(gen);
  const functions = srcs.flatMap((f) => parseSource(readFileSync(f, "utf8")));
  const text = `${JSON.stringify({ functions }, null, 2)}\n`;
  const out = opt("--out", join(excel, "generated/functions.json"));
  if (!args.includes("--check")) {
    mkdirSync(dirname(out), { recursive: true });
    writeFileSync(out, text);
    return;
  }
  const old = existsSync(out) ? readFileSync(out, "utf8").split("\n") : [];
  const now = text.split("\n");
  const at = now.findIndex((line, i) => line !== old[i]);
  if (at < 0 && old.length === now.length) return;
  const line = Math.max(at, 0);
  const owner = now
    .slice(0, line + 1)
    .reverse()
    .map((l) => /"id": "(\w+)"/.exec(l)?.[1])
    .find(Boolean);
  fail(
    `${out} differs at line ${String(line + 1)} (function ${owner ?? "?"}): expected ${JSON.stringify(now[line])}, found ${JSON.stringify(old[line])}; run functions-json`,
  );
}
/** Returns the relative build paths named by the manifest URLs. */
function checkManifest(path) {
  const xml = readFileSync(path, "utf8");
  const stack = [];
  for (const m of xml.replace(/<!--[\s\S]*?-->/g, "").matchAll(/<(\/?)([\w:.]+)[^>]*?(\/?)>/g)) {
    if (m[3] || m[2].startsWith("?")) continue;
    if (!m[1]) stack.push(m[2]);
    else if (stack.pop() !== m[2]) fail(`manifest is not well formed near </${m[2]}>`);
  }
  if (stack.length > 0) fail(`manifest is not well formed: <${stack.pop()}> is not closed`);
  const id = /<Id>([^<]*)<\/Id>/.exec(xml)?.[1] ?? "";
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id))
    fail("manifest Id is not a GUID");
  if (!/<bt:String id="Functions\.Namespace" DefaultValue="FLUIDCHANNEL"\s*\/>/.test(xml))
    fail("manifest namespace is not FLUIDCHANNEL");
  const pkg = JSON.parse(readFileSync(join(excel, "package.json"), "utf8"));
  const version = /<Version>([^<]*)<\/Version>/.exec(xml)?.[1];
  if (version !== `${pkg.version}.0`) fail(`manifest Version ${version} is not ${pkg.version}.0`);
  const files = [];
  for (const m of xml.matchAll(/DefaultValue="(https?:[^"]*)"/g)) {
    const file = m[1].startsWith(BASE_URL) ? m[1].slice(BASE_URL.length) : "";
    if (!BUILD_FILES.includes(file)) fail(`manifest URL ${m[1]} is not a file the build writes`);
    files.push(file);
  }
  return files;
}
function build(out) {
  if (!out) fail("build needs an output directory");
  const dist = resolve(out);
  const tsc = spawnSync(
    "tsc",
    ["-p", join(excel, "tsconfig.json"), "--noEmit", "false", "--outDir", dist, "--rootDir", root],
    { stdio: "inherit" },
  );
  if (tsc.status !== 0) fail("tsc failed");
  const put = (from, to) => {
    mkdirSync(dirname(join(dist, to)), { recursive: true });
    copyFileSync(from, join(dist, to));
  };
  put(join(root, "wasm/js/fluid-channel.js"), "wasm/js/fluid-channel.js");
  put(join(excel, "src/functions.html"), "excel/src/functions.html");
  put(join(excel, "generated/functions.json"), "excel/generated/functions.json");
  put(join(excel, "manifest.xml"), "excel/manifest.xml");
  const wasm = [
    join(root, "target/wasm/fluid-channel.wasm"),
    join(root, "target/wasm32-unknown-unknown/release", WASM_NAME),
  ].find(existsSync);
  if (wasm) put(wasm, `excel/src/${WASM_NAME}`);
  else console.log(`SKIPPED: ${WASM_NAME} is not built, so it is not copied`);
  for (const file of checkManifest(join(excel, "manifest.xml"))) {
    if (!existsSync(join(dist, file))) fail(`the build did not write ${file}`);
  }
}
const [command, ...rest] = process.argv.slice(2);
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  if (command === "functions-json") functionsJson(rest);
  else if (command === "check-manifest") checkManifest(rest[0] ?? join(excel, "manifest.xml"));
  else if (command === "build") build(rest[0]);
  else fail("commands: functions-json [--check], check-manifest, build <out>");
}
