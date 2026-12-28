#!/usr/bin/env bash
# Gate of the Swift package: generator check, build with warnings as errors, XCTest, page example.
set -euo pipefail
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
here="${BASH_SOURCE[0]%/*}"; [ "$here" = "${BASH_SOURCE[0]}" ] && here=.
cd "$here/.."
fail() { echo "FAIL: Swift: $*" >&2; exit 1; }

python3 -I tools/gen_swift.py --check || fail "a generated file differs from the generator output"

cargo build --release --offline --locked -p ricemath-fluid-channel-capi
[ -f target/release/libricemath_fluid_channel_capi.so ] || fail "the C library was not built"

# The replay data is the committed tests/fixtures of the Java step; no command writes it.
[ -f tests/fixtures/values.tsv ] && [ -f tests/fixtures/values_f32.tsv ] || fail "replay data is missing"

mkdir -p target/swift
lib="$PWD/target/release"
flags=(--package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors
  -Xlinker -L"$lib" -Xlinker -rpath -Xlinker "$lib")

swift test "${flags[@]}" > target/swift/test-output.txt 2>&1 || {
  cat target/swift/test-output.txt
  fail "swift test failed"
}
cat target/swift/test-output.txt
executed=$(sed -nE 's/^[[:space:]]*Executed ([0-9]+) tests?,.*/\1/p' target/swift/test-output.txt | sort -n | tail -1)
[ "${executed:-0}" -gt 0 ] || fail "no XCTest test was executed"
if grep -qE "warning:|skipped" target/swift/test-output.txt; then fail "a warning or a skipped test"; fi
echo "Swift: $executed tests executed"

swift build "${flags[@]}" > target/swift/build-output.txt 2>&1 || {
  cat target/swift/build-output.txt
  fail "swift build failed"
}
bin=$(swift build "${flags[@]}" --show-bin-path)
"$bin/RiceMathFluidChannelExample" > target/swift/example-output.txt || fail "the example program failed"
python3 -I tools/check_swift_example.py target/swift/example-output.txt
