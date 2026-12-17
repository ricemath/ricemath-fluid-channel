#!/usr/bin/env bash
# Install the tools and Rust targets that tools/gate.sh requires.
# Downloads stay in this script so the gate itself stays offline.
set -euo pipefail
cd "$(dirname "$0")/../.."

sudo apt-get update
sudo apt-get install -y --no-install-recommends python3-pip python3-venv binutils build-essential clang-tidy cppcheck libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl octave perltidy gcc-mingw-w64-x86-64 wine r-base-core r-cran-testthat gfortran fortran-fpm

rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu

sudo npm install --global typescript@5.9.3
# Excel's lint configuration resolves these tools from the same external prefix as the gate.
npm install --prefix "${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}" --no-save --no-package-lock --no-audit --no-fund eslint@9 prettier@3 typescript-eslint@8 typescript@5.9.3 @types/node@22

python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0
python3 -m pip install --user --break-system-packages miss_hit==0.9.44
python3 -m pip install --user --break-system-packages maturin==1.9.4 PyYAML==6.0.2

go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0

cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
