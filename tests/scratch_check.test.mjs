// Tests the scratch_check function of tools/gate.sh: it must fail when a tracked file matches
// a scratch or build pattern, and pass without one. Runs offline; temp folders live in os.tmpdir().
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { tmpdir } from "node:os";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const gate = readFileSync(join(here, "..", "tools", "gate.sh"), "utf8");
const start = gate.indexOf("scratch_check() {");
const end = gate.indexOf("\n}\n", start);
assert.ok(start >= 0 && end > start, "scratch_check function not found in tools/gate.sh");
const fnSource = gate.slice(start, end + 3);

function runCheck(dir) {
  const script = `${fnSource}\nscratch_check || exit 1\necho PASS`;
  return spawnSync("bash", ["-c", script], { cwd: dir, encoding: "utf8" });
}

function git(dir, args) {
  execFileSync("git", args, { cwd: dir, stdio: "ignore" });
}

function gitRepo(files) {
  const dir = mkdtempSync(join(tmpdir(), "scratch-check-"));
  git(dir, ["init", "-q"]);
  for (const [name, body] of Object.entries(files)) {
    mkdirSync(dirname(join(dir, name)), { recursive: true });
    writeFileSync(join(dir, name), body);
  }
  git(dir, ["add", "-A"]);
  return dir;
}

test("a tracked .o file makes the check fail and names the file", () => {
  const dir = gitRepo({ "src/main.rs": "fn main() {}\n", "build/lib.o": "x" });
  try {
    const r = runCheck(dir);
    assert.notEqual(r.status, 0);
    assert.match(r.stderr, /build\/lib\.o/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("the same repository without the tracked build file passes", () => {
  const dir = gitRepo({ "src/main.rs": "fn main() {}\n" });
  try {
    const r = runCheck(dir);
    assert.equal(r.status, 0, r.stderr);
    assert.match(r.stdout, /PASS/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("each scratch and build pattern is refused when tracked", () => {
  const names = [
    "notes.orig",
    "data.tmp",
    ".grok-write-1",
    ".scratch/gen.py",
    ".scratch_old/gen.py",
    "perl/blib/lib/X.pm",
    "perl/pm_to_blib",
    "perl/MYMETA.json",
    "python/build/lib.txt",
    "obj/a.txt",
    "sub/obj/a.txt",
    "x/y.class",
    "x/y.pyc",
    "x/y.dll",
    "x/y.exe",
    "x/y.so",
    "x/y.a",
  ];
  for (const name of names) {
    const dir = gitRepo({ [name]: "x" });
    try {
      const r = runCheck(dir);
      assert.notEqual(r.status, 0, `${name} should be refused`);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  }
});

test("a copy without git checks its own files and leaves out target/", () => {
  const dir = mkdtempSync(join(tmpdir(), "scratch-check-nogit-"));
  try {
    mkdirSync(join(dir, "target"), { recursive: true });
    writeFileSync(join(dir, "target", "lib.o"), "x");
    writeFileSync(join(dir, "main.rs"), "fn main() {}\n");
    assert.equal(runCheck(dir).status, 0, "target/ must be left out");
    writeFileSync(join(dir, "stray.o"), "x");
    const r = runCheck(dir);
    assert.notEqual(r.status, 0);
    assert.match(r.stderr, /stray\.o/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
