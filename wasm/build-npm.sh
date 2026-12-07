#!/usr/bin/env bash
# Build the WebAssembly module and put it, with the licence files, into the npm package folder wasm/js/.
# Usage: wasm/build-npm.sh [extra cargo build arguments, for example --offline]
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml "$@"
target_dir=${CARGO_TARGET_DIR:-$root/target}
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_fluid_channel_wasm.wasm" wasm/js/fluid-channel.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "wasm/build-npm.sh: wrote wasm/js/fluid-channel.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE"
