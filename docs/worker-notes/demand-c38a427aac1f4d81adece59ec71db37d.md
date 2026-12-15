I will fix the reported 649-line Ada change to fit the 400-line budget.
I will preserve the fixture reader, float helpers, replay checks, and tests.
I will use repository definitions and keep changes within Ada and this required note.
I will run focused Ada tests and tools/gate.sh before handing in the result.
- 2026-12-15T03:23:27Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: ada/src/ricemath_fluid_channel-floats.adb, ada/src/ricemath_fluid_channel-floats.ads, ada/tests/crate_tests.adb, ada/tests/crate_tests.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-c38a427aac1f4d81adece59ec71db37d.md.
Consolidated replay tests across both precisions and simplified replay state; focused build is running. Next I will check the remaining line budget.
The consolidated AUnit suite passes all 8 tests. I am reducing the remaining helper scaffolding to meet the total addition budget.
The gate reached Go lint, then failed on a read-only staticcheck cache. I will rerun with writable caches; consolidated Ada tests retain both precisions and line diagnostics.
Replay now returns its checked row count and raises a line-specific error at failure; removed unused report metrics. The final focused build is running.
The gate now passes Go and reaches wasm checks; npm also needs a writable cache. I am finishing the budget reduction and rerunning the final suite.
All six AUnit tests pass. Ada additions are below 400 lines; the full gate has passed Go, wasm, and Python tests and continues.
Final AUnit run passes all six tests. The gate has passed Perl and is checking MATLAB; code remains within the line budget.
The full gate has passed MATLAB fixture replay and reached the XLL checks. Final Ada verification: six tests pass, 388 added Ada lines, and no whitespace errors.
The gate reached Wine, then failed because /run/user is read-only. Rerunning with a writable XDG_RUNTIME_DIR; gnatcheck is not installed.
Removed duplicate monotonicity keys by comparing stored row fields directly. This leaves more budget margin; focused build and six AUnit checks pass.
The final gate rerun has passed the Python wheel checks and all 6023 Perl checks. MATLAB and XLL checks remain.
The gate rerun passed MATLAB with zero replay differences and is back at XLL checks. No further code changes are needed.
Finished: 376 added Ada lines and six passing AUnit tests. Full gate is blocked at Wine by read-only /run/user/1000 even with XDG_RUNTIME_DIR set; gnatcheck is unavailable. No gate or unrelated source was changed.
