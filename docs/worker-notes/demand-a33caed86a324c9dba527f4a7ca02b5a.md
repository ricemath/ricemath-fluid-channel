Resolve the merge conflicts against dev-001 while preserving the Python binding work and base additions.
Read repository rules and inspect each conflict before editing.
Regenerate generated bindings from the resolved definitions where required.
Run focused checks and the declared project gate; leave git metadata to the launcher.
Resolved duplicate C exports using the base array-size checks; kept Python calls and tests, and aligned C documentation parameter names. Regenerating outputs next.
C API focused tests passed (25 unit tests and 2 replay/thread tests); both generators pass their consistency checks and all conflict markers are gone. Started the full project gate.
The full gate passed C static analysis and Python/JavaScript/shell lint, and is compiling the workspace tests. The resolved C implementation and generators now match the base API; Python additions remain intact.
Workspace tests, no_std tests, and validation-report comparison passed. The gate is checking documentation and the C and language-binding checks next; no failures so far.
The gate passed all C checks (342 smoke checks), then staticcheck failed because its default cache is read-only. Rerunning the unchanged gate with XDG_CACHE_HOME in target/cache to use writable build storage.
The writable-cache rerun passed staticcheck and golangci-lint (0 issues). Go race tests and benchmarks are running; the remaining binding checks follow.
Go race tests and benchmarks passed. The full gate continues through cross builds and the remaining language bindings without a code failure.
Cross builds passed, WebAssembly replay matched all 5410 fixture rows, and all 98 Python tests passed in 0.76 seconds. Perl checks and MATLAB checks are the final gate steps.
- 2026-12-05T00:05:14Z launcher: no commit for 60 s; 425 s elapsed. Files changed so far: capi/include/ricemath_fluidchannel.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-a33caed86a324c9dba527f4a7ca02b5a.md, matlab/generated/+ricemath/+fluidchannel/chezy_coefficient.m, matlab/generated/+ricemath/+fluidchannel/manning_roughness.m, matlab/generated/+ricemath/+fluidchannel/profile_class.m, matlab/tests/test_shapes.m, perl/MANIFEST, perl/lib/Math/RiceMath/FluidChannel.pm, perl/lib/Math/RiceMath/FluidChannel/Error.pm.
