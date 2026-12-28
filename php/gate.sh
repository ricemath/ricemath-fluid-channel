#!/usr/bin/env bash
# Gate of the PHP package: generated files, tests with the C library, and the examples of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

fail() { echo "PHP gate: $*" >&2; exit 1; }

php -r 'exit(version_compare(PHP_VERSION, "8.2.0", ">=") ? 0 : 1);' \
  || fail "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail 'extension_loaded("ffi") is false'

echo "PHP: the generated files agree with the C headers"
python3 -I tools/gen_php.py --check

echo "PHP: build the C library"
cargo build --release --offline --locked -p ricemath-fluid-channel-capi
lib="$PWD/target/release/libricemath_fluid_channel_capi.so"
[ -f "$lib" ] || fail "the C library was not built: $lib"
export RICEMATH_FLUID_CHANNEL_LIB="$lib"

echo "PHP: syntax of each file"
while IFS= read -r f; do php -l "$f" >/dev/null || fail "php -l failed: $f"; done \
  < <(find php -name '*.php' | sort)

echo "PHP: the replay data is tests/fixtures of the repository (the same files as the Java replay)"
for t in coverage replay errors loader page; do
  echo "PHP: test $t"
  php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$t.php" || fail "test $t failed"
done

echo "PHP: the examples of the page"
rm -rf target/php/page
mkdir -p target/php/page
# The i-th php block is example i; the text block after the i-th "Output:" line is its output.
awk -v d=target/php/page '
  /^```php$/ { k++; f = sprintf("%s/example%d.php", d, k); mode = 1; next }
  /^Output:$/ { want = 1; next }
  /^```text$/ && want { t++; f = sprintf("%s/expected%d.txt", d, t); mode = 1; want = 0; next }
  /^```$/ && mode { mode = 0; close(f); next }
  mode { print > f }
' php/README.md
count=$(find target/php/page -name 'example*.php' | wc -l)
[ "$count" -ge 1 ] || fail "the page has no PHP example"
# The examples load vendor/autoload.php; give them the autoloader of the tests.
mkdir -p target/php/page/vendor
printf '<?php\nrequire dirname(__DIR__, 4) . "/php/tests/autoload.php";\n' > target/php/page/vendor/autoload.php
for i in $(seq 1 "$count"); do
  [ -f "target/php/page/expected$i.txt" ] || fail "example $i of the page has no output"
  (cd target/php/page && php -d ffi.enable=1 -d error_reporting=-1 "example$i.php") \
    > "target/php/page/actual$i.txt" || fail "example $i of the page failed"
  diff -u "target/php/page/expected$i.txt" "target/php/page/actual$i.txt" \
    || fail "example $i of the page does not give the output of the page"
done

echo "PHP: ok"
