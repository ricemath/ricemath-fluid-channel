#!/usr/bin/env bash
# Install the source package in a new virtual environment and replay the fixtures on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
# The environment is outside the repository. No C library is built or set: the ctypes layer must
# load the file of the pyo3 module. Cargo runs offline unless CARGO_NET_OFFLINE says otherwise.
set -euo pipefail

usage="usage: sdist_install_check.sh <folder with the .tar.gz> <results file>"
folder=${1:?$usage}
results=${2:?$usage}
root=$(cd "$(dirname "$0")/../.." && pwd)
folder=$(cd "$folder" && pwd)
results=$(cd "$(dirname "$results")" && pwd)/$(basename "$results")
test -s "$results" || { echo "sdist check: no results file $results" >&2; exit 1; }

shopt -s nullglob
archives=("$folder"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "sdist check: expected one .tar.gz in $folder" >&2; exit 1; }
archive=${archives[0]}

work=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
trap 'rm -rf "$work"' EXIT
unset RICEMATH_FLUID_CHANNEL_LIB PYTHONPATH RICEMATH_FLUID_CHANNEL_PYO3
export CARGO_NET_OFFLINE=${CARGO_NET_OFFLINE:-true}
export PYTHONDONTWRITEBYTECODE=1

python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"

if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install --no-deps --no-build-isolation --quiet "$archive"
else
  # maturin is only a program: unpack, build the wheel and install it.
  mkdir -p "$work/unpacked" "$work/wheels"
  tar -xzf "$archive" -C "$work/unpacked"
  (cd "$work"/unpacked/*/ && maturin build --release --offline -i "$py" --out "$work/wheels" --quiet)
  "$py" -m pip install --no-deps --no-index --quiet "$work"/wheels/*.whl
fi

# Run outside the repository, so that no repository copy shadows the install.
mkdir -p "$work/run"
cd "$work/run"
"$py" - <<'PY'
import pathlib
import sys

import pyrmathfluidchannel as package
from pyrmathfluidchannel import _native

install = pathlib.Path(package.__file__).resolve().parent
if (install / "_lib").exists():
    sys.exit(f"sdist check: {install / '_lib'} exists in the install")
module = _native.module_file()
if module is None:
    sys.exit("sdist check: the pyo3 module file was not found")
library = _native.load()
if pathlib.Path(library._name).resolve() != pathlib.Path(module).resolve():
    sys.exit(f"sdist check: ctypes loaded {library._name}, not the module file {module}")
PY
RICEMATH_FLUID_CHANNEL_RESULTS="$results" "$py" -m pytest -q -p no:cacheprovider \
  "$root/python/tests/test_replay.py"
