#!/usr/bin/env bash
# Gate of the Visual Basic package: build, tests and the examples of the page.
set -euo pipefail

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."


fail() { echo "Visual Basic gate: $*" >&2; exit 1; }

echo "Visual Basic: build the C library"
cargo build --release --offline --locked -p ricemath-fluid-channel-capi
lib="$PWD/target/release/libricemath_fluid_channel_capi.so"
[ -f "$lib" ] || fail "the C library was not built: $lib"

# The replay data (tests/fixtures and tests/data) is in the repository; no earlier step writes it.
rm -rf target/vb
mkdir -p target/vb/nosrc
nosrc="$PWD/target/vb/nosrc"

echo "Visual Basic: restore with an empty package source and build"
for proj in vb/tests/RiceMath.FluidChannel.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$proj" --nologo -v q -p:RestoreSources="$nosrc" --packages "$PWD/target/vb/packages" \
    || fail "restore needs a package source: $proj"
  dotnet build "$proj" -c Release --no-restore -warnaserror --nologo -v q || fail "build failed: $proj"
done

echo "Visual Basic: tests"
RICEMATH_FLUID_CHANNEL_LIB="$lib" \
  dotnet target/vb/bin/RiceMath.FluidChannel.Vb.Tests/Release/net10.0/RiceMath.FluidChannel.Vb.Tests.dll

echo "Visual Basic: the examples of the page"
# The i-th vb block is example i; the text block after the i-th "Output:" line is its output.
mkdir -p target/vb/page
awk -v d=target/vb/page '
  /^```vb$/ { k++; f = sprintf("%s/example%d.vb", d, k); mode = 1; next }
  /^Output:$/ { want = 1; next }
  /^```text$/ && want { t++; f = sprintf("%s/expected%d.txt", d, t); mode = 1; want = 0; next }
  /^```$/ && mode { mode = 0; close(f); next }
  mode { print > f }
' vb/README.md
count=$(find target/vb/page -name 'example*.vb' | wc -l)
[ "$count" -ge 1 ] || fail "the page has no Visual Basic example"
for i in $(seq 1 "$count"); do
  [ -f "target/vb/page/expected$i.txt" ] || fail "example $i of the page has no output"
  dir="target/vb/page/project$i"
  mkdir -p "$dir"
  cp "target/vb/page/example$i.vb" "$dir/Program.vb"
  sed -e 's#../../csharp/src#'"$PWD"'/csharp/src#' -e "s#<AssemblyName>Example</AssemblyName>#<AssemblyName>PageExample$i</AssemblyName>#" \
    vb/example/Example.vbproj > "$dir/PageExample$i.vbproj"
  cp vb/Directory.Build.props "$dir/Directory.Build.props"
  sed -i 's#\$(MSBuildThisFileDirectory)\.\./target/vb/#'"$PWD"'/target/vb/page-build/#' "$dir/Directory.Build.props"
  dotnet restore "$dir/PageExample$i.vbproj" --nologo -v q -p:RestoreSources="$nosrc" --packages "$PWD/target/vb/packages" \
    || fail "restore needs a package source: example $i"
  dotnet build "$dir/PageExample$i.vbproj" -c Release --no-restore -warnaserror --nologo -v q || fail "build failed: example $i"
  RICEMATH_FLUID_CHANNEL_LIB="$lib" \
    dotnet "target/vb/page-build/bin/PageExample$i/Release/net10.0/PageExample$i.dll" > "target/vb/page/actual$i.txt"
  diff -u "target/vb/page/expected$i.txt" "target/vb/page/actual$i.txt" \
    || fail "example $i of the page does not give the output of the page"
done

echo "Visual Basic: ok"
