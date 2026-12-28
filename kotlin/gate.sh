#!/usr/bin/env bash
# Gate of the Kotlin package: generated files, compile, tests and the examples of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }

fail() { echo "Kotlin gate: $*" >&2; exit 1; }

command -v java >/dev/null 2>&1 || fail "java is not installed"
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
kotlinc_real=$(readlink -f "$(command -v kotlinc)")
stdlib="$(dirname "$kotlinc_real")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in the lib folder beside kotlinc: $stdlib"

echo "Kotlin: the generated files agree with the Java sources"
python3 -I tools/gen_kotlin.py --check

echo "Kotlin: build the C library"
cargo build --release --offline --locked -p ricemath-fluid-channel-capi
lib="$PWD/target/release/libricemath_fluid_channel_capi.so"
[ -f "$lib" ] || fail "the C library was not built: $lib"

echo "Kotlin: compile the Java sources"
mkdir -p target/kotlin/java target/kotlin/classes target/kotlin/page
mapfile -t java_files < <(find java/src/main/java -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -d target/kotlin/java "${java_files[@]}"

echo "Kotlin: compile the package and the tests"
kotlinc -Werror -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes \
  kotlin/src/main/kotlin kotlin/src/test/kotlin

run_java() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-channel.lib="$lib" \
    -cp "target/kotlin/classes:target/kotlin/java:$stdlib:$1" "${@:2}"
}

for t in coverage replay errors page; do
  echo "Kotlin: test $t"
  run_java "" TestMainKt "$t"
done

echo "Kotlin: the examples of the page"
# The i-th kotlin block is example i; the text block after the i-th "Output:" line is its output.
awk -v d=target/kotlin/page '
  /^```kotlin$/ { k++; f = sprintf("%s/example%d.kt", d, k); mode = 1; next }
  /^Output:$/ { want = 1; next }
  /^```text$/ && want { t++; f = sprintf("%s/expected%d.txt", d, t); mode = 1; want = 0; next }
  /^```$/ && mode { mode = 0; close(f); next }
  mode { print > f }
' kotlin/README.md
count=$(find target/kotlin/page -name 'example*.kt' | wc -l)
[ "$count" -ge 1 ] || fail "the page has no Kotlin example"
for i in $(seq 1 "$count"); do
  [ -f "target/kotlin/page/expected$i.txt" ] || fail "example $i of the page has no output"
  kotlinc -Werror -jvm-target 22 -cp target/kotlin/java:target/kotlin/classes \
    -d "target/kotlin/page/classes$i" "target/kotlin/page/example$i.kt"
  run_java "target/kotlin/page/classes$i" "Example${i}Kt" > "target/kotlin/page/actual$i.txt"
  diff -u "target/kotlin/page/expected$i.txt" "target/kotlin/page/actual$i.txt" \
    || fail "example $i of the page does not give the output of the page"
done

echo "Kotlin: ok"
