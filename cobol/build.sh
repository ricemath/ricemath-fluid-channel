#!/usr/bin/env bash
# Build and run the COBOL tests and the example. Run from the repository root.
# Needs cobc (GnuCOBOL 3 or later) and the C library built with
# cargo build --release -p ricemath-fluid-channel-capi
set -euo pipefail
cobc --version | head -n 1
mkdir -p target/cobol
LIB="target/release/libricemath_fluid_channel_capi.a"
for prog in tests/replay tests/expansion examples/example examples/measured; do
  name=$(basename "$prog")
  cobc -x -free -fstatic-call -I cobol/copy "cobol/$prog.cob" "$LIB" -ldl -lpthread -lm \
    -o "target/cobol/$name" 2>/dev/null
done
(cd cobol && ../target/cobol/replay)
(cd cobol && ../target/cobol/expansion)
(cd cobol && ../target/cobol/example)
(cd cobol && ../target/cobol/measured)
