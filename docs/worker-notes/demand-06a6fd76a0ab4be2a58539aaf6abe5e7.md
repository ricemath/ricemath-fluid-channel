Read PLAN.md and the repository rules before changing the Ada port.
Inspect the Ada scaffold, Rust float contract, Go reader and replay tests.
Write failing Ada tests first, then implement within the assigned scope.
Run focused tests and the declared gate; record blockers without inventing sources.
The scaffold exists; libm 0.2.16 is locked but absent from PROVENANCE.md. Porting needs a provenance scope decision. Proceed with reader and replay tests first.
The new AUnit tests failed as expected without Fixtures. Added the TSV reader and generic O/X/P replay helper; next compile and test malformed rows and IEEE special values.
- 2026-12-14T23:03:56Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: ada/tests/crate_tests.adb, ada/tests/fixtures.adb, ada/tests/fixtures.ads, docs/worker-notes/demand-06a6fd76a0ab4be2a58539aaf6abe5e7.md.
Reader tests pass. Added numeric-field, exact float-helper and replay guard tests; no libm source was read because the provenance record is missing.
Strict compilation passes. Numeric and exact helper tests pass, including NaN and signed zero. Replay guard selected no rows because the fixture uses a different function key; correcting selection next.
The replay selection exposed retained Ada string bounds, not a fixture-key mismatch. Normalized parsed fields to index 1 and split replay routines to stay below 80 lines; the full gate is running separately.
All eight AUnit tests passed. Extended replay coverage to both Float and Long_Float and added CRLF, empty-field and missing-header cases. The full gate has passed lint and reached Rust tests.
Nine AUnit tests pass in 0.14 seconds for both float types. Wrote NEEDS_OWNER.json with two ways to approve libm provenance; exact transcendental ports and Rust-bit tests remain blocked by that scope decision.
Go fixture and replay guard tests passed (0.050 seconds). Added a reversed-row guard to prove route P rejects wrong order independently of correct numeric values; waiting for the full gate to finish.
Nine AUnit tests pass in 0.19 seconds, including the independent route P guard. Gate stopped at staticcheck because its default cache is read-only; rerun with XDG_CACHE_HOME in target/ to resolve this environment issue without changing gate code.
Final code checks are clean. The rerun uses a writable cache and has passed fixture integrity and Rust lint checks; no fixtures, generators, Rust sources, Go sources or gate files changed.
- 2026-12-14T23:10:03Z launcher: no commit for 60 s; 580 s elapsed. Files changed so far: ada/src/ricemath_fluid_channel-floats.ads, ada/tests/crate_tests.adb, ada/tests/fixtures.adb, ada/tests/fixtures.ads, docs/worker-notes/demand-06a6fd76a0ab4be2a58539aaf6abe5e7.md.
The cache-adjusted gate passed Rust tests in both modes, doctests, documentation, microcontroller builds and C smoke checks. It is proceeding to the language-port gates.
Writable-cache staticcheck and golangci-lint passed with zero issues. Awaiting the remaining port checks; the Ada implementation and focused tests are complete for the unblocked reader/replay/exact-helper scope.
Gate remains active on port checks with the writable cache. No code changes are needed while it runs.
Gate passed Go race tests, cross builds and standalone checks, plus 5410 equal-bit wasm rows. npm pack then hit its read-only default cache. Rerun the declared gate with writable XDG, npm and pip cache paths under target/.
The final gate rerun remains active with writable cache paths. Focused Ada tests remain green; libm source approval remains the only implementation blocker.
The final gate rerun remains active with writable cache paths. Focused Ada tests remain green; libm source approval remains the only implementation blocker.
The final gate rerun remains active with writable cache paths. Focused Ada tests remain green; libm source approval remains the only implementation blocker.
The final gate rerun remains active with writable cache paths. Focused Ada tests remain green; libm source approval remains the only implementation blocker.
The final gate rerun remains active with writable cache paths. Focused Ada tests remain green; libm source approval remains the only implementation blocker.
The final gate rerun remains active with writable cache paths. Focused Ada tests remain green; libm source approval remains the only implementation blocker.
Gate passed wheel checks, 5924 Perl checks and MATLAB replay with zero differences (4964 bound rows). Windows XLL build passed; XLL lint and Excel checks are running.
XLL build and lint passed, but Wine could not create its runtime socket directory under read-only /run/user/1000. Final rerun also sets XDG_RUNTIME_DIR to target/ada-runtime (mode 700); no gate or product code changed.
The gate rerun is active with writable cache and runtime directories. Awaiting its final result; the Ada code and nine passing AUnit tests are unchanged.
The gate rerun is active with writable cache and runtime directories. Awaiting its final result; the Ada code and nine passing AUnit tests are unchanged.
The gate rerun is active with writable cache and runtime directories. Awaiting its final result; the Ada code and nine passing AUnit tests are unchanged.
The gate rerun is active with writable cache and runtime directories. Awaiting its final result; the Ada code and nine passing AUnit tests are unchanged.
The Wine harness still chose /run/user/1000 despite XDG_RUNTIME_DIR. Checking the declared gate's Wine invocation before reporting the environment limitation; all preceding checks passed again.
Final: reader, generic replay and exact float helpers are saved; nine AUnit tests pass in 0.19 seconds and focused Go tests pass. Full gate is NOT GREEN: Wine insists on read-only /run/user/1000 even with long and short XDG_RUNTIME_DIR overrides. Libm ports and Rust-bit tests remain unwritten pending the provenance/scope decision in NEEDS_OWNER.json. No source or fixture changes outside ada/; audit notes and the required owner question are also saved.
