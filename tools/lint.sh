#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin" "$HOME/.local/go/bin" "$HOME/go/bin"; do
    PATH="$PATH:$place"
done
JS_TOOLS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}
PATH="$JS_TOOLS/node_modules/.bin:$PATH"
export PATH LC_ALL=C.UTF-8
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"

changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: tracked and new files below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u
}

fail() { printf 'lint: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }

lint_capi() {
bash -euo pipefail <<'LINTCHECK'
fail() { printf '%s\n' "$*" >&2; exit 1; }
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -n "$C_FILES" ]; then
  W="-Wall -Wextra -Wpedantic -Werror"
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
LINTCHECK
}

lint_wasm() {
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -n "$JS_FILES" ]; then
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
}

lint_go() {
(cd go && go vet -tags ricemath_capi ./...)
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
(cd go && staticcheck -tags ricemath_capi ./...)
if [ -z "${GOLANGCI_LINT_CACHE:-}" ] && ! mkdir -p "${XDG_CACHE_HOME:-$HOME/.cache}/golangci-lint" 2>/dev/null; then
  export GOLANGCI_LINT_CACHE="${TMPDIR:-/tmp}/golangci-lint-cache"
fi
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
}

lint_ada() {
GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
export GPR_PROJECT_PATH
for p in $(files ada '*.gpr'); do
    gnatcheck --brief -m0 -j2 -P "$p" -XRICEMATH_ADA_OBJ="$OUT/ada" -rules -from="$PWD/ada/gnatcheck.rules"
done
}

lint_r() {
Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null
Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
    x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
    x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
javac --release 22 -Xlint:all -Werror -d "$OUT/java" $(files java 'src/main/*.java')
javac --release 22 -Xlint:all -Werror -cp "$OUT/java" -d "$OUT/java-test" $(files java 'src/test/*.java')
}

lint_csharp() {
DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_fortran() {
todo=$(files fortran 'src/*.f90')
while [ -n "$todo" ]; do
    wait=
    for f in $todo; do
        gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/diagnostic" || wait="$wait $f"
    done
    [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/diagnostic" >&2; return 1; }
    todo=$wait
done
}

lint_cobol() {
books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
for f in $(files cobol '*.cbl' '*.cob'); do
    cobc -fsyntax-only -Wall $COBOL_FORM $books "$f"
done
}

lint_perl() {
bash -euo pipefail <<'LINTCHECK'
fail() { printf '%s\n' "$*" >&2; exit 1; }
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
while IFS= read -r f; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
LINTCHECK
}

lint_matlab() {
bash -euo pipefail <<'LINTCHECK'
fail() { printf '%s\n' "$*" >&2; exit 1; }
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
MATLAB_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer "${MATLAB_INC[@]}" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MATLAB_INC[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c
LINTCHECK
}

lint_excel() {
command -v tsc >/dev/null 2>&1 || fail "tsc is missing (RICEMATH_JS_TOOLS=$JS_TOOLS)"
tsc -p excel/tsconfig.json --noEmit
if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
  tsc --noEmit --strict --target ES2022 --module NodeNext --moduleResolution NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --skipLibCheck --allowJs --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
else
  fail "@types/node is missing under $JS_TOOLS/node_modules"
fi
command -v eslint >/dev/null 2>&1 || fail "eslint is missing (RICEMATH_JS_TOOLS=$JS_TOOLS)"
command -v prettier >/dev/null 2>&1 || fail "prettier is missing (RICEMATH_JS_TOOLS=$JS_TOOLS)"
test -d "$JS_TOOLS/node_modules/typescript-eslint" || fail "typescript-eslint is missing under $JS_TOOLS/node_modules"
RICEMATH_JS_TOOLS="$JS_TOOLS" eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
if grep -rnE 'eslint-disable' --include='*.ts' --include='*.mjs' excel | grep -vE 'eslint-disable(-next-line|-line)? +[@a-z][-@/a-z0-9]* +-- +[^ ]'; then
  fail "eslint-disable needs a rule and ' -- <reason>'"
fi
}

lint_excel_xll() {
XLL_CC=${XLL_CC:-x86_64-w64-mingw32-gcc}
XLL_INCLUDE=$($XLL_CC -print-sysroot)/include
if [ ! -f "$XLL_INCLUDE/windows.h" ]; then XLL_INCLUDE="/usr/$($XLL_CC -dumpmachine)/include"; fi
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c
}

lint_kotlin() {
javac --release 22 -Xlint:all -Werror -d "$OUT/java" $(files java 'src/main/*.java')
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/kotlin" kotlin/src/main/kotlin kotlin/src/test/kotlin
}

lint_php() {
for f in $(files php "*.php"); do php -l "$f" >/dev/null; done
}

lint_swift() {
swiftc -frontend -parse -warnings-as-errors $(files swift "Sources/*.swift" "Tests/*.swift")
}

lint_vb() {
DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
}

# A separate shell enforces fail-fast behavior inside each function even when the caller
# collects failures from several languages. Shell errexit is disabled in conditional functions.
if [ "${1-}" = --run ]; then
    set -e
    lint_"$2"
    exit
fi
case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
# At most two independent language checks run at once to bound elapsed time and CPU use.
run_check() {
    language=$1
    name=$(printf '%s' "$language" | tr - _)
    sh tools/lint.sh --run "$name" >"$OUT/$language.txt" 2>&1 || { cat "$OUT/$language.txt"; echo "lint: $language has findings"; touch "$OUT/red"; }
    echo "lint: $language is done"
}
# A token lets the next language start as soon as either worker finishes.
mkfifo "$OUT/slots" || exit 1
exec 3<>"$OUT/slots"
printf '%s\n' slot slot >&3
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    read -r slot <&3 || exit 1
    (run_check "$language"; printf '%s\n' slot >&3) &
done
wait
exec 3>&-
test ! -e "$OUT/red"
