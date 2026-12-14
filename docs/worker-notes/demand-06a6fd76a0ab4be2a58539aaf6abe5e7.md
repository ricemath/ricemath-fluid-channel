Review the existing Ada fixture and float helper changes against the 400-line budget.
Keep the current plan and behavior; reduce duplicated code where practical.
Run focused Ada checks and the declared project gate before handoff.
Found repeated negative-test setup and replay failure bookkeeping; consolidate them to meet 400 lines without dropping coverage.
Consolidated malformed-reader cases and replay rejection checks; Ada rebuild passes. Reduce the remaining line excess next.
Shared fixture loading between row-count and replay checks, and merged numeric-field and float-helper tests. Gate needs writable cache paths.
All six consolidated AUnit cases pass. Line budget is now 433; finish interface and local-helper simplification.
Removed unused worst-error reporting and kept all acceptance/rejection comparisons. Final size check and AUnit run follow.
Ada changes total exactly 400 added lines against the dependency head (527 before); no dependency lines deleted. Six AUnit cases pass after consolidation; gnatcheck is unavailable.
Final focused run: six AUnit cases pass in 0.18 seconds. Full gate is running with writable Go and npm caches and a private runtime directory.
Budget verified at 400/400 Ada additions. Full gate passed Go and wasm checks after environment-only cache adjustments; remaining checks are still running.
Full gate passed Rust, C, Go, wasm, and Python tests; packaging and the remaining binding checks continue. The pre-existing provenance question still blocks libm ports.
- 2026-12-14T23:31:53Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: ada/src/ricemath_fluid_channel-floats.ads, ada/tests/crate_tests.adb, ada/tests/fixtures.adb, ada/tests/fixtures.ads, docs/worker-notes/demand-06a6fd76a0ab4be2a58539aaf6abe5e7.md.
Gate has passed Python packaging and Perl checks and reached MATLAB/Octave validation. No source changes since the passing AUnit run.
Gate passed Perl and MATLAB/Octave and is running the XLL checks. Ada budget and tests remain verified; no further source edits are needed for the size finding.
Stopped: size finding fixed at 400 Ada additions; six AUnit cases pass in 0.18 s; git diff --check passes. Full gate reaches Wine XLL harness then fails because /run/user/1000 is read-only. gnatcheck is missing. Existing NEEDS_OWNER.json still records the provenance approval needed for libm ports and Rust bit tests.
