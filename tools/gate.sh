#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prove \
  python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
require_target thumbv7em-none-eabihf
require_target wasm32-unknown-unknown
require_target x86_64-pc-windows-gnu
perl -MFFI::Platypus -e1 2>/dev/null || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 2>/dev/null || fail "required Perl module Test2::V0 is missing"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
python3 -c 'import pytest' 2>/dev/null || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"
require_tool gfortran
require_tool fpm

# Scratch and build files must not be tracked. Uses git ls-files; in a copy without git it
# lists the files of the copy and leaves out target/. tests/test_scratch_check.sh runs this function.
scratch_check() {
  local list f bad=0
  if git rev-parse --git-dir >/dev/null 2>&1; then
    list=$(git ls-files)
  else
    list=$(find . -path ./.git -prune -o -path ./target -prune -o -type f -print | sed 's|^\./||')
  fi
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    case "$f" in
      *.orig|*.tmp|.grok-write-*|.scratch*/*|*/.scratch*/*|perl/blib/*|perl/pm_to_blib*|perl/MYMETA.*|python/build/*|obj/*|*/obj/*|*.o|*.so|*.a|*.dll|*.exe|*.class|*.pyc)
        printf 'gate: scratch or build file must not be tracked: %s\n' "$f" >&2
        bad=1 ;;
    esac
  done <<< "$list"
  return $bad
}
step "scratch and build files are not tracked"
scratch_check || fail "tracked scratch or build files found (see above); git rm them"
node --test tests/scratch_check.test.mjs

step "vendored shared number crate matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "release-ci.yml: no cp or >> target has a wildcard (check and its test)"
node --test tools/check_release_cp_targets.test.mjs
node tools/check_release_cp_targets.mjs .github/workflows/release-ci.yml

step 'Cargo workflow config paths do not use $PWD'
node --test tools/check_cargo_workflow_paths.test.mjs
node tools/check_cargo_workflow_paths.mjs .github/workflows

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JSPINS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';

const directory = '.github/workflows';
const pattern = /^\s*(?:-\s*)?uses:\s+[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[0-9a-fA-F]{40} # \S.*$/;
if (existsSync(directory)) {
  for (const name of readdirSync(directory).filter(name => name.endsWith('.yml')).sort()) {
    const path = `${directory}/${name}`;
    for (const [index, line] of readFileSync(path, 'utf8').split('\n').entries()) {
      if (/^\s*(?:-\s*)?uses:/.test(line) && !pattern.test(line)) {
        console.error(`${path}:${index + 1}: workflow action must use a full commit hash and # TAG`);
        process.exit(1);
      }
    }
  }
}
JSPINS

step "PyPI publish job: wheels.yml trigger, trusted publisher job, pins (plain text parse)"
node --test tools/check_wheels_publish.test.mjs
node tools/check_wheels_publish.mjs .github/workflows/wheels.yml

step "npm publish job: tag only, environment npm, manual run is a dry run (npm.yml)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "NOTICE carries the licence texts of the compiled crates (tools/third_party_notices.py)"
python3 -I tools/third_party_notices.py --check

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PYRELEASE'
import json
import re
import sys
from pathlib import Path


def fail(message):
    print(f"gate: ERROR: {message}", file=sys.stderr)
    raise SystemExit(1)


def unquote(value):
    if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
        return value[1:-1]
    return value


def top_level(text, key):
    prefix = f"{key}:"
    for raw in text.splitlines():
        line = raw.rstrip("\r")
        if line.startswith(prefix):
            return line[len(prefix):].strip()
    return None


citation_path = Path("CITATION.cff")
zenodo_path = Path(".zenodo.json")
if not citation_path.is_file():
    fail("CITATION.cff is missing")
if not zenodo_path.is_file():
    fail(".zenodo.json is missing")

citation = citation_path.read_text(encoding="utf-8")
version = top_level(citation, "cff-version")
if version is None or unquote(version) != "1.2.0":
    fail(f"CITATION.cff cff-version must be 1.2.0, found {version!r}")
raw_title = top_level(citation, "title")
if raw_title is None or unquote(raw_title) == "":
    fail("CITATION.cff title is missing")
title = unquote(raw_title)
raw_license = top_level(citation, "license")
if raw_license is None or unquote(raw_license) != "MIT OR Apache-2.0":
    found = None if raw_license is None else unquote(raw_license)
    fail(f"CITATION.cff license must be MIT OR Apache-2.0, found {found!r}")

owner_keys = {"orcid", "doi", "date-released"}
for raw in citation.splitlines():
    line = raw.rstrip("\r")
    match = re.match(r"^\s*(?:-\s*)?([A-Za-z0-9_-]+)\s*:\s*(.*?)\s*$", line)
    if match is None:
        continue
    key, value = match.group(1), match.group(2)
    if key in owner_keys and value not in {'""', "''"}:
        fail(f"CITATION.cff {key} must be absent or empty, found {value!r}")

try:
    zenodo = json.loads(zenodo_path.read_text(encoding="utf-8"))
except json.JSONDecodeError as error:
    fail(f".zenodo.json is not JSON: {error}")
if not isinstance(zenodo, dict):
    fail(".zenodo.json must be a JSON object")
if zenodo.get("title") != title:
    fail(
        ".zenodo.json title must equal the CITATION.cff title "
        f"{title!r}, found {zenodo.get('title')!r}"
    )
if zenodo.get("license") != "MIT OR Apache-2.0":
    fail(
        ".zenodo.json license must be MIT OR Apache-2.0, "
        f"found {zenodo.get('license')!r}"
    )


def require_empty(value, label):
    if value != "":
        fail(f"{label} must be empty, found {value!r}")


require_empty(zenodo.get("doi"), ".zenodo.json doi")
require_empty(zenodo.get("publication_date"), ".zenodo.json publication_date")
creators = zenodo.get("creators")
if not isinstance(creators, list):
    fail(".zenodo.json creators must be a list")
for index, creator in enumerate(creators):
    if not isinstance(creator, dict):
        fail(f".zenodo.json creators[{index}] must be an object")
    require_empty(creator.get("orcid"), f".zenodo.json creators[{index}] orcid")
PYRELEASE

step "crates.io package: file list and size"
python3 -I - <<'PYPACKAGE'
import os
import subprocess
import sys
import tarfile
import tempfile

LIMIT = 5000000
ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
# The benchmark is included by Cargo.toml. A path that ends in "/" is a folder.
EXTRA = ("benches/batch.rs", "benches/plain_calls.rs", "tools/oracle/gen_plain_api.rs")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")


def fail(message):
    print(f"gate: ERROR: crates.io package: {message}", file=sys.stderr)
    raise SystemExit(1)


def allowed(path):
    if path in ALLOWED or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


try:
    done = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    fail(f"cargo package --list did not start: {error}")
if done.returncode != 0:
    fail(f"cargo package --list failed (exit {done.returncode}): {done.stderr.strip()}")
paths = [line.strip() for line in done.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required file not in the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PYPACKAGE

step "crates.io package: unpack it and run its tests as a user gets it (no python3, node or git)"
python3 -I - <<'PYUNPACK'
import glob
import os
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile

CRATE = "ricemath-fluid-channel"
LINKED = ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar")
BLOCKED = ("python3", "node", "git")


def fail(message):
    print(f"gate: ERROR: package test: {message}", file=sys.stderr)
    raise SystemExit(1)


repo = os.getcwd()
env = dict(os.environ)
env["CARGO_NET_OFFLINE"] = "true"
for old in glob.glob(os.path.join("target", "package", CRATE + "-*.crate")):
    os.remove(old)
done = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline", "--config",
                       f"patch.crates-io.ricemath-core.path='{repo}/vendor/generated/num-core'"],
                      capture_output=True, text=True, check=False, env=env)
if done.returncode != 0:
    fail("cargo package failed: " + done.stderr.strip())
crates = glob.glob(os.path.join("target", "package", CRATE + "-*.crate"))
if len(crates) != 1:
    fail(f"expected one .crate file, found {len(crates)}")
work = tempfile.mkdtemp(prefix="package-test-")
try:
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(work)
    unpacked = glob.glob(os.path.join(work, CRATE + "-*"))
    if len(unpacked) != 1:
        fail("the .crate file has no single top folder")
    # Until ricemath-core 0.1.3 is published: the unpacked package takes the checked copy.
    shutil.copytree(os.path.join(repo, "vendor", "generated", "num-core"),
                    os.path.join(unpacked[0], "num-core"))
    with open(os.path.join(unpacked[0], "Cargo.toml"), "a") as handle:
        handle.write('\n[patch.crates-io]\nricemath-core = { path = "num-core" }\n')
    bindir = os.path.join(work, "bin")
    os.mkdir(bindir)
    for name in LINKED:
        found = shutil.which(name)
        if found:
            os.symlink(found, os.path.join(bindir, name))
    for name in BLOCKED:
        script = os.path.join(bindir, name)
        with open(script, "w") as handle:
            handle.write(f"#!/bin/sh\necho '{name} is not available in the package test' >&2\nexit 127\n")
        os.chmod(script, os.stat(script).st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    test_env = dict(env)
    test_env["PATH"] = bindir
    test_env["CARGO_TARGET_DIR"] = os.path.join(repo, "target", "package-test")
    # cargo and rustc need HOME (rustup proxies) and the toolchain: keep the other variables.
    # The test binaries bake in CARGO_MANIFEST_DIR of the unpack folder, which is new on each run:
    # drop the old build of this package from the shared target folder so that no stale path stays.
    subprocess.run(["cargo", "clean", "--offline", "-p", CRATE], cwd=unpacked[0], env=test_env,
                   capture_output=True, text=True, check=False)
    done = subprocess.run(["cargo", "test", "--offline"], cwd=unpacked[0], env=test_env,
                          capture_output=True, text=True, check=False)
    if done.returncode != 0:
        print(done.stdout)
        print(done.stderr, file=sys.stderr)
        fail(f"cargo test in the unpacked package failed (exit {done.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", done.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        fail("no test ran in the unpacked package")
finally:
    shutil.rmtree(work, ignore_errors=True)
PYUNPACK

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "sources and methods of the public functions (standard-library check with self-test)"
python3 -I tools/bibliography.py --self-test
python3 -I tools/bibliography.py --check

step "user-visible text names no work words (plan rows, task names; standard-library check with self-test)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "each public function has its rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "Ada uncertainty coverage check: self-test (removed form fails, reasons are real)"
python3 -I tools/check_ada_uncertainty.py --self-test

step "Fortran uncertainty coverage check (each C uncertainty form has a measured generic; removed form fails)"
python3 -I tools/check_fortran_uncertainty.py
python3 -I tools/check_fortran_uncertainty.py --self-test
python3 -I tools/check_xll_uncertainty.py
python3 -I tools/check_xll_uncertainty.py --self-test
python3 -I tools/gen_xll_uncertain.py --check

step "user pages: plain words, footer, banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "page links: no template mark, every link to this repository is a file of the work tree (check and its test)"
node --test tests/check_links.test.mjs
node tools/check_links.mjs

step "cargo fmt --check"
cargo fmt --all --check

step "ARM64 SIMD prerequisites"
for tool in qemu-aarch64 aarch64-linux-gnu-gcc; do
  require_tool "$tool"
done
require_target aarch64-unknown-linux-gnu

step "ARM64 prerequisite regression tests"
node --test tests/gate_neon.mjs

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

export RICEMATH_REPO_TESTS=1
step "cargo test"
cargo test --offline --locked $J --workspace

step "SIMD clippy and batch bit equality, automatic and forced scalar dispatch"
cargo clippy --offline --locked $J --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --features simd --test batch
cargo test --offline --locked $J --features simd --lib simd::
cargo test --offline --locked $J --no-default-features --features simd --test batch
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --all-targets -- -D warnings
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu"
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --lib simd::
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch

step "validation report matches committed output"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: the header is generated and valid C99"
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_keep.py --check
python3 -I tools/gen_keep.py --self-test
printf '#include "ricemath_fluidchannel.h"\n' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-fluid-channel-capi
mkdir -p target/capi

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_fluid_channel_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: C99 uncertainty propagation test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/uncertain.c target/release/libricemath_fluid_channel_capi.a -ldl -lpthread -lm -o target/capi/uncertain
target/capi/uncertain tests/data/uncertain_reference.tsv

step "C library: C99 measured call test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/measured.c target/release/libricemath_fluid_channel_capi.a -ldl -lpthread -lm -o target/capi/measured
target/capi/measured tests/data/uncertain_reference.tsv

step "C library: the header names equal the exported symbols"
sed -nE 's/^(int32_t |const char \*)(rm_fluidchannel_[a-z0-9_]+)\(.*/\2/p' capi/include/ricemath_fluidchannel.h capi/include/ricemath_fluidchannel_expansion.h capi/include/ricemath_fluid_channel_uncertain.h | LC_ALL=C sort > target/capi/names.header
nm -D --defined-only target/release/libricemath_fluid_channel_capi.so | awk '$3 ~ /^rm_fluidchannel_/ { print $3 }' | LC_ALL=C sort > target/capi/names.library
test -s target/capi/names.header
diff -u target/capi/names.header target/capi/names.library

step "C library: no_std code on the host"
cargo rustc --offline --locked $J -p ricemath-fluid-channel-capi --lib --crate-type rlib --no-default-features -- -D warnings

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-fluid-channel-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_fluid_channel_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_fluid_channel_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_fluid_channel_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
cmp -s go/testdata/uncertain_reference.tsv tests/data/uncertain_reference.tsv || fail "go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv"
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/$(basename "$f")" || fail "$f differs from tests/fixtures/$(basename "$f")"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
if [ -z "${GOLANGCI_LINT_CACHE:-}" ] && ! mkdir -p "${XDG_CACHE_HOME:-$HOME/.cache}/golangci-lint" 2>/dev/null; then
  export GOLANGCI_LINT_CACHE="${TMPDIR:-/tmp}/golangci-lint-cache"
fi
(cd go && golangci-lint run --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
# Keep binary archive data out of command stdout transports.
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 && test "$(go list -m)" = ricemath.com/fluid-channel && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-fluid-channel-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_fluid_channel_wasm.wasm target/wasm/fluid-channel.wasm
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-fluid-channel-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/fixture_results.tsv
node --test wasm/tests/readme.mjs
node --test wasm/tests/uncertain.mjs
node wasm/tests/coverage.mjs target/wasm/fluid-channel.wasm

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/fluid-channel.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python && ruff format --config tools/lint/ruff.toml --check python

step "Python pyo3: build, root lint tables, clippy, no unsafe, no numpy, tests (python/pyo3)"
PYO3=(--offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3)
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
python3 -I - <<'PYO3LINTS'
from pathlib import Path


def lints(path):
    text = Path(path).read_text(encoding="utf-8")
    return text[text.index("[workspace.lints.rust]"):].strip()


if lints("Cargo.toml") != lints("python/pyo3/Cargo.toml"):
    raise SystemExit("gate: ERROR: python/pyo3/Cargo.toml lint tables differ from the root tables")
PYO3LINTS
cargo build "${PYO3[@]}" --release
cargo clippy "${PYO3[@]}" --all-targets -- -D warnings
! grep -rn 'unsafe' python/pyo3/src || fail "python/pyo3/src uses unsafe"
! grep -n 'numpy' python/pyo3/Cargo.toml || fail "python/pyo3 depends on numpy"
cp target/pyo3/release/lib_native_pyo3.so target/pyo3/_native_pyo3.abi3.so
export RICEMATH_FLUID_CHANNEL_PYO3="$PWD/target/pyo3/_native_pyo3.abi3.so"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_CHANNEL_LIB="$PWD/target/release/libricemath_fluid_channel_capi.so" python3 -m pytest -q -p no:cacheprovider python/tests/test_bdd_pyo3_errors.py python/tests/test_bdd_pyo3_api_parity.py

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-fluid-channel-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_CHANNEL_LIB="$PWD/target/release/libricemath_fluid_channel_capi.so" RICEMATH_FLUID_CHANNEL_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: maturin wheel (pyo3 module and ctypes layer), install, import _native_pyo3 and replay"
# Only repository-file guards may skip a check (.github/workflows/gate-prerequisites.mjs), so a
# missing maturin or PyYAML stops the gate.
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing"
python3 -c 'import yaml' 2>/dev/null || fail "required Python module yaml (PyYAML) is missing"
{
  rm -rf target/wheels target/wheel-venv target/wheel-run python/pyrmathfluidchannel/_lib
  # The ctypes fallback: the C library goes into the wheel through [tool.maturin] include.
  mkdir -p python/pyrmathfluidchannel/_lib
  cp target/release/libricemath_fluid_channel_capi.so python/pyrmathfluidchannel/_lib/
  cp LICENSE-MIT LICENSE-APACHE NOTICE python/
  (cd python && maturin build --release --offline --locked --target-dir ../target/pyo3 -o ../target/wheels -i python3 --auditwheel skip --quiet)
  rm -rf python/pyrmathfluidchannel/_lib python/LICENSE-MIT python/LICENSE-APACHE python/NOTICE
  mapfile -t WHEELS < <(find target/wheels -maxdepth 1 -name 'pyrmathfluidchannel-0.1.2-cp311-abi3-*.whl' | sort)
  [ "${#WHEELS[@]}" -eq 1 ] || fail "expected exactly one abi3 pyrmathfluidchannel wheel, found ${#WHEELS[@]}"
  [ "$(find target/wheels -maxdepth 1 -name '*.whl' | wc -l)" -eq 1 ] || fail "more than one wheel in target/wheels"
  # Consume the full listing so zipfile cannot fail with a broken pipe after a match.
  python3 -m zipfile -l "${WHEELS[0]}" | grep 'pyrmathfluidchannel/_native_pyo3\.abi3\.so' > /dev/null \
    || fail "wheel ${WHEELS[0]} has no pyo3 module pyrmathfluidchannel/_native_pyo3.abi3.so"
  python3 -I - "${WHEELS[0]}" <<'PYWHEEL'
import sys
import zipfile
from pathlib import Path

with zipfile.ZipFile(sys.argv[1]) as wheel:
    members = wheel.namelist()
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        if not Path(name).is_file():
            continue
        found = [m for m in members if m.rsplit("/", 1)[-1] == name]
        if not found:
            raise SystemExit(f"gate: ERROR: wheel has no {name}")
        for member in found:
            if wheel.read(member) != Path(name).read_bytes():
                raise SystemExit(f"gate: ERROR: wheel file {member} differs from the root {name}")
PYWHEEL
  python3 -m zipfile -l "${WHEELS[0]}" | grep 'pyrmathfluidchannel/_lib/.*ricemath_fluid_channel_capi' > /dev/null \
    || fail "wheel ${WHEELS[0]} has no C library in pyrmathfluidchannel/_lib/"
  python3 -m venv --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install --no-deps --no-index --quiet "${WHEELS[0]}"
  mkdir -p target/wheel-run
  (
    cd target/wheel-run
    export RICEMATH_FLUID_CHANNEL_WHEEL="$OLDPWD/${WHEELS[0]}"
    env -u RICEMATH_FLUID_CHANNEL_LIB -u RICEMATH_FLUID_CHANNEL_PYO3 -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
      RICEMATH_FLUID_CHANNEL_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
      "$OLDPWD/target/wheel-venv/bin/python" -c \
      'import pathlib, sys, pyrmathfluidchannel as p; f = pathlib.Path(p._native_pyo3.__file__).resolve(); sys.exit(0 if p.BACKEND == "pyo3" and "wheel-venv" in f.parts else f"backend {p.BACKEND}, imported from {f}")'
    env -u RICEMATH_FLUID_CHANNEL_LIB -u RICEMATH_FLUID_CHANNEL_PYO3 -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
      RICEMATH_FLUID_CHANNEL_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
      "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider -rs \
      "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_bdd_pyo3_wheel.py" | tee "$OLDPWD/target/wheel-run/pytest.txt"
    ! grep -q '^SKIPPED' "$OLDPWD/target/wheel-run/pytest.txt" || fail "a wheel test was skipped"
  )
}


step "Python source package: contents, install without a C library, replay, free-threaded check"
{
  rm -rf target/sdist-out
  (cd python && maturin sdist --out ../target/sdist-out)
  python3 -I - target/sdist-out <<'PYSDIST'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    raise SystemExit(f"gate: ERROR: expected one source package, found {len(archives)}")
with tarfile.open(archives[0]) as archive:
    names = [member.name.split("/", 1)[1] for member in archive.getmembers() if "/" in member.name]
banned = (".so", ".dylib", ".dll", ".a", ".lib", ".pyd")
bad = [name for name in names if name.endswith(banned)]
if bad:
    raise SystemExit(f"gate: ERROR: built files in the source package: {bad}")
for folder in ("src/", "capi/src/", "python/pyo3/src/"):
    if not any(name.startswith(folder) and name.endswith(".rs") for name in names):
        raise SystemExit(f"gate: ERROR: no Rust source under {folder} in the source package")
for name in ("Cargo.toml", "Cargo.lock", "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE"):
    if name not in names:
        raise SystemExit(f"gate: ERROR: {name} is not in the source package")
PYSDIST
  bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
  cargo check "${PYO3[@]}" --no-default-features --features free-threaded
}

step "Perl: perl -c and podchecker (perl/)"
while IFS= read -r f; do
  perl -Iperl/lib -c "$f"
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
while IFS= read -r f; do
  if ! out=$(podchecker -warnings -warnings "$f" 2>&1); then
    printf '%s\n' "$out"
    exit 1
  fi
  if printf '%s\n' "$out" | grep -Eq '\*\*\* (ERROR|WARNING)'; then
    printf '%s\n' "$out"
    exit 1
  fi
done < <(find perl -type f -name '*.pm' | sort)

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Enforce named, explained exceptions.
perl -MFile::Find -e '
  my $bad = 0;
  find({ no_chdir => 1, wanted => sub {
    return unless -f $_;
    open my $fh, "<", $_ or die "$_: $!";
    while (my $line = <$fh>) {
      next unless $line =~ /##\s*no\s+critic\b/;
      next if $line =~ /## no critic \([A-Za-z]\w*(?:::\w+)+(?:,\s*[A-Za-z]\w*(?:::\w+)+)*\) -- \S/;
      print STDERR "$File::Find::name:$.: unnamed or unexplained no critic\n";
      $bad = 1;
    }
    close $fh or die "$_: $!";
  }}, "perl");
  exit $bad;
'
perlcritic --profile perl/.perlcriticrc perl

step "Perl: perltidy -st shows no change"
while IFS= read -r f; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)

step "Perl: tests and standalone CPAN tarball outside the repository"
cargo build --offline --locked $J --release -p ricemath-fluid-channel-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-fluid-channel-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_FLUID_CHANNEL_LIB="$PWD/target/release/libricemath_fluid_channel_capi.so" RICEMATH_FLUID_CHANNEL_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "R: install the package from r/ and run testthat against the fixture results"
cargo build --offline --locked $J --release -p ricemath-fluid-channel-capi
mkdir -p target/perl target/r/library
cargo run --offline --locked $J --quiet -p ricemath-fluid-channel-wasm --example fixture_results > target/perl/fixture_results.tsv
python3 -I r/tools/gen_wrappers.py
git diff --quiet -- r/src/table.h r/R/functions.R r/NAMESPACE r/man || fail "r/ generated files differ from the C header"
RICEMATH_FLUID_CHANNEL_CAPI="$PWD/target/release" RICEMATH_FLUID_CHANNEL_INCLUDE="$PWD/capi/include" \
  R CMD INSTALL --no-docs --library=target/r/library r
R_LIBS="$PWD/target/r/library" RICEMATH_FLUID_CHANNEL_RESULTS="$PWD/target/perl/fixture_results.tsv" \
  Rscript -e 'library(testthat); library(ricemathfluidchannel); test_dir("r/tests/testthat", stop_on_failure = TRUE)'

step "Java: javac -Xlint:all -Werror, tests with the C library, javadoc -Xdoclint:all"
for tool in java javac javadoc jar; do
  require_tool "$tool"
done
java_major=$(javac -version 2>&1 | sed -nE 's/^javac ([0-9]+).*/\1/p')
[ "${java_major:-0}" -ge 22 ] || fail "javac 22 or later is required for the Foreign Function and Memory API"
cargo build --offline --locked $J --release -p ricemath-fluid-channel-capi
rm -rf target/java
mkdir -p target/java/classes
bash java/build-jar.sh
ruff check --config tools/lint/ruff-baseline.toml java/publish.py
node --test java/package.test.mjs
for t in Coverage Expansion Replay Error Thread Measured Propagate PropagateMore PropagateLast Scope DocsExample; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-channel.lib="$PWD/target/release/libricemath_fluid_channel_capi.so" \
    -cp target/java/classes:target/java/test-classes "com.ricemath.fluidchannel.${t}Test"
done
for t in Replay Loader; do
  env -u RICEMATH_FLUID_CHANNEL_LIB -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
    -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
    java --enable-native-access=ALL-UNNAMED \
    -cp target/java/ricemath-fluid-channel.jar:target/java/test-classes "com.ricemath.fluidchannel.${t}Test"
done
javadoc -Xdoclint:all --release 22 -quiet -d target/java/doc -sourcepath java/src/main/java \
  -subpackages com.ricemath.fluidchannel > target/java/javadoc.txt 2>&1 || { cat target/java/javadoc.txt; fail "javadoc failed"; }
if grep -qiE 'warning|error' target/java/javadoc.txt; then cat target/java/javadoc.txt; fail "javadoc printed a warning"; fi

step "C#: dotnet build (no package source), dotnet format, console tests with the C library"
require_tool dotnet
cargo build --offline --locked $J --release -p ricemath-fluid-channel-capi
python3 -I tools/gen_csharp_uncertain.py --check
rm -rf target/csharp
dotnet build csharp/tests/Tests.csproj -c Release --nologo -v q
dotnet format csharp/tests/Tests.csproj --verify-no-changes --no-restore
RICEMATH_FLUID_CHANNEL_LIB="$PWD/target/release/libricemath_fluid_channel_capi.so" \
  dotnet target/csharp/bin/Tests/Release/net10.0/RiceMath.FluidChannel.Tests.dll

step "C#: dotnet pack for this platform, then replay from the local package only"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) nuget_rid=linux-x64 ;;
  Linux-aarch64 | Linux-arm64) nuget_rid=linux-arm64 ;;
  Darwin-x86_64) nuget_rid=osx-x64 ;;
  Darwin-arm64) nuget_rid=osx-arm64 ;;
  *) fail "no NuGet runtime id for this platform" ;;
esac
case "$nuget_rid" in
  osx-*) nuget_lib=libricemath_fluid_channel_capi.dylib ;;
  *) nuget_lib=libricemath_fluid_channel_capi.so ;;
esac
nuget_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
test -n "$nuget_version" || fail "no version in Cargo.toml"
rm -rf target/nuget-stage target/nupkg target/nuget-packages target/nuget-replay
mkdir -p "target/nuget-stage/runtimes/$nuget_rid/native" target/nupkg
cp "target/release/$nuget_lib" "target/nuget-stage/runtimes/$nuget_rid/native/"
dotnet pack csharp/src/RiceMath.FluidChannel.csproj -c Release --nologo -v q -o target/nupkg
test -s "target/nupkg/RiceMath.FluidChannel.$nuget_version.nupkg" || fail "package version is not the version of Cargo.toml"
python3 -I - "target/nupkg/RiceMath.FluidChannel.$nuget_version.nupkg" "$nuget_rid" "$nuget_lib" "$nuget_version" <<'PYNUGET'
import re
import sys
import zipfile

package, rid, lib, version = sys.argv[1:5]
with zipfile.ZipFile(package) as z:
    names = z.namelist()
    spec = z.read("RiceMath.FluidChannel.nuspec").decode()
for need in ("runtimes/%s/native/%s" % (rid, lib), "README.md", "lib/net10.0/RiceMath.FluidChannel.dll"):
    assert need in names, "package lacks " + need
assert "<id>RiceMath.FluidChannel</id>" in spec
assert "<version>%s</version>" % version in spec
assert re.search(r'<license type="expression">MIT OR Apache-2.0</license>', spec), "licence"
assert "<readme>README.md</readme>" in spec, "readme"
assert "<repository " in spec and "ricemath-fluid-channel" in spec, "repository"
assert "<dependency " not in spec, "package dependency"
PYNUGET
env -u RICEMATH_FLUID_CHANNEL_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  dotnet restore csharp/package-replay/PackageReplay.csproj --source target/nupkg --packages target/nuget-packages -p:PackageVersion="$nuget_version" --nologo -v q
env -u RICEMATH_FLUID_CHANNEL_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  dotnet build csharp/package-replay/PackageReplay.csproj -c Release --no-restore -p:PackageVersion="$nuget_version" -p:BaseOutputPath="$PWD/target/nuget-replay/bin/" --nologo -v q
env -u RICEMATH_FLUID_CHANNEL_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  dotnet target/nuget-replay/bin/Release/net10.0/RiceMath.FluidChannel.Tests.dll

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'PYMATLAB'
import pathlib
import re
for path in pathlib.Path("matlab").rglob("*.m"):
    for line in path.read_text().splitlines():
        if "mh:ignore_style" in line and not re.search(r"mh:ignore_style\s+--\s+\S", line):
            raise SystemExit(f"{path}: style exception needs a reason")
        if "pragma Justify" in line and not re.search(r'Justify\([^,]+,\s*"[^"]+",\s*"[^"\s][^"]*"\)', line):
            raise SystemExit(f"{path}: metric exception needs a reason")
PYMATLAB
mh_style matlab/
mh_lint matlab/
mh_metric --ci matlab/

step "MATLAB: MEX gateway C lint"
MATLAB_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer "${MATLAB_INC[@]}" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MATLAB_INC[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-fluid-channel-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_channel_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidchannel_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-fluid-channel-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_FLUID_CHANNEL_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-channel-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_LINK_OUTPUT=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-channel-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1) || {
  printf '%s\n' "$XLL_LINK_OUTPUT" >&2
  fail "cannot build the XLL static library"
}
NATIVE=$(printf '%s\n' "$XLL_LINK_OUTPUT" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
test -n "$NATIVE" || fail "Rust did not report native static libraries for the XLL"
XLL_LIB="target/$XLL_TARGET/release/libricemath_fluid_channel_capi.a"
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_fluidchannel.xll
$XLL_CC $XLL_FLAGS excel-xll/tests/harness.c excel-xll/tests/replay.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE=$($XLL_CC -print-sysroot)/include
if [ ! -f "$XLL_INCLUDE/windows.h" ]; then XLL_INCLUDE="/usr/$($XLL_CC -dumpmachine)/include"; fi
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-fluid-channel-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fluidchannel.xll target/xll/fixture_results.tsv tests/fixtures

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then node excel/tools/addin.mjs functions-json --check; else echo "SKIPPED: excel/tools/addin.mjs does not exist yet"; fi

step "Excel: tsc --strict --noEmit"
command -v tsc >/dev/null 2>&1 || fail "tsc is missing (RICEMATH_JS_TOOLS=$JS_TOOLS)"
tsc -p excel/tsconfig.json --noEmit
if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
  tsc --noEmit --strict --target ES2022 --module NodeNext --moduleResolution NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --skipLibCheck --allowJs --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
else
  fail "@types/node is missing under $JS_TOOLS/node_modules"
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
command -v eslint >/dev/null 2>&1 || fail "eslint is missing (RICEMATH_JS_TOOLS=$JS_TOOLS)"
command -v prettier >/dev/null 2>&1 || fail "prettier is missing (RICEMATH_JS_TOOLS=$JS_TOOLS)"
test -d "$JS_TOOLS/node_modules/typescript-eslint" || fail "typescript-eslint is missing under $JS_TOOLS/node_modules"
RICEMATH_JS_TOOLS="$JS_TOOLS" eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
if grep -rnE 'eslint-disable' --include='*.ts' --include='*.mjs' excel | grep -vE 'eslint-disable(-next-line|-line)? +[@a-z][-@/a-z0-9]* +-- +[^ ]'; then
  fail "eslint-disable needs a rule and ' -- <reason>'"
fi

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then node excel/tools/addin.mjs check-manifest; else echo "SKIPPED: excel/manifest.xml does not exist yet"; fi

step "Excel: custom functions under Node over the wasm module"
command -v node >/dev/null 2>&1 || fail "node is missing"
test -f target/wasm/fluid-channel.wasm || fail "target/wasm/fluid-channel.wasm is missing"
test -f target/wasm/fixture_results.tsv || fail "target/wasm/fixture_results.tsv is missing"
RICEMATH_FLUID_CHANNEL_WASM="$PWD/target/wasm/fluid-channel.wasm" RICEMATH_FLUID_CHANNEL_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  command -v tsc >/dev/null 2>&1 || fail "tsc is missing"
  node excel/tools/addin.mjs build target/excel/dist
else echo "SKIPPED: excel/tools/addin.mjs does not exist yet"; fi

step "Fortran: fpm build and test (fortran/)"
cargo build --offline --locked $J --release -p ricemath-fluid-channel-capi
mkdir -p target/fortran
export LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export LIBRARY_PATH="$PWD/target/release${LIBRARY_PATH:+:$LIBRARY_PATH}"
(
  cd fortran
  FPM_FC=gfortran fpm test -j 2 --build-dir "$OLDPWD/target/fortran" \
    --link-flag "-L$OLDPWD/target/release -Wl,-rpath,$OLDPWD/target/release"
  FPM_FC=gfortran fpm run -j 2 --example example --build-dir "$OLDPWD/target/fortran" \
    --link-flag "-L$OLDPWD/target/release -Wl,-rpath,$OLDPWD/target/release"
)

step "Ada: AUnit tests (ada/tests.gpr) built in a clean folder and run from the repository root"
require_tool gprbuild
GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
export GPR_PROJECT_PATH
aunit_found=no
for ada_dir in ${GPR_PROJECT_PATH//:/ }; do
  if [ -f "$ada_dir/aunit.gpr" ]; then aunit_found=yes; fi
done
[ "$aunit_found" = yes ] || fail "required Ada library AUnit (aunit.gpr) is not found in GPR_PROJECT_PATH"
rm -rf -- target/ada-gate
gprbuild -q -P ada/tests.gpr -XRICEMATH_ADA_OBJ="$PWD/target/ada-gate" -j2 \
  || fail "Ada tests did not build (gprbuild)"
if ! ./target/ada-gate/bin/test_runner > target/ada-gate/run.txt 2>&1; then
  cat target/ada-gate/run.txt
  fail "an Ada test failed or the Ada test program crashed"
fi
cat target/ada-gate/run.txt
ada_count=$(grep -ao 'Total Tests Run: *[0-9][0-9]*' target/ada-gate/run.txt | tail -n 1 | grep -o '[0-9][0-9]*$' || true)
[ -n "$ada_count" ] || fail "the Ada test program printed no test count"
printf 'Ada tests run: %s, all passed\n' "$ada_count"

step "COBOL: build and run the tests and examples (cobol/build.sh)"
require_tool cobc
cargo build --offline --locked $J --release -p ricemath-fluid-channel-capi
bash cobol/build.sh > target/cobol-gate.txt 2>&1 || { cat target/cobol-gate.txt; fail "a COBOL test failed or did not build"; }
cat target/cobol-gate.txt
[ "$(grep -c '^PASS$' target/cobol-gate.txt)" -ge 2 ] || fail "a COBOL test printed no PASS"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'
