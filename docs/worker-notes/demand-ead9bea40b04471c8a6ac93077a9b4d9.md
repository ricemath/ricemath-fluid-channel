Implement the ARM64 NEON batch kernels using the existing scalar operation order.
Read the repository rules and existing SIMD dispatch before changing code.
Add focused bit equality tests and required ARM64 gate prerequisites.
Run focused tests and the project gate, and record any unavailable checks.
The inherited NEON implementation is present. Added failing ARM64 prerequisite tests; the existing gate mocks do not include ARM64 tools. Keep that protected test unchanged and isolate the new required checks after general checks.
All 135 gate prerequisite tests now pass without changing the protected workflow test. Baseline ARM64 batch replay passed under QEMU. Added ARM64 forced-scalar and no_std gate runs, NEON boundary lengths, and f32 extreme inputs.
Cross-target clippy found the shared unit-test fixture import relies on an x86-only crate alias. Kept the protected root unchanged and added a local ARM64 forced-scalar test. The full gate is running.
The gate passed prerequisite regressions, formatting, host clippy, lint policy, and C/JavaScript/Python/shell lint. Workspace tests are compiling; focused ARM64 unit tests are waiting for the shared cargo build lock.
Workspace tests passed. Host SIMD automatic/forced dispatch passed. The new ARM64 forced-scalar test passed under QEMU in 0.09 seconds; the gate now checks ARM64 clippy and batch replay.
ARM64 clippy and both std/no_std QEMU batch tests passed, preserving scalar bits and errors. Forced scalar also passed. Validation report, host no_std tests, and Rust documentation passed; remaining language binding checks continue.
The full gate stopped at Go staticcheck because its default cache is read-only in this sandbox. All SIMD checks passed. Rerun the same gate with XDG_CACHE_HOME directed to target/gate-cache; no repository configuration change is needed.
The gate rerun uses a writable XDG cache. Prerequisite checks, all host tests, and SIMD checks pass again. No fixture, dependency, protected workflow test, or lint policy was changed.
The writable cache resolved Go lint. Go staticcheck, golangci-lint, tests, and race checks passed. The gate is now running Go cross builds and the remaining bindings.
Go cross builds and WebAssembly equal-bit fixture replay passed. The gate next stopped because npm pack tried its read-only default cache. Rerun with writable npm and pip cache environment variables as well as XDG_CACHE_HOME.
The full gate rerun uses writable XDG, npm, and pip caches. No source changes were needed for these sandbox restrictions; monitoring the remaining binding checks.
The npm cache override worked: WebAssembly package examples and 5,410 equal-bit replay rows pass. Python formatting passed; its native extension is compiling for the remaining gate tests.
Python native clippy and 109 native tests passed. The ctypes package passed 239 tests with its two existing skips. The gate now builds and checks the Python wheel before the remaining bindings.
The installed Python wheel passed all 16 checks. Perl lint, formatting, and 6,023 tests passed. MATLAB generated-file and style/lint checks also passed; its runtime checks and Excel checks remain.
MATLAB/Octave runtime checks passed; its fixture replay reported zero differences. The gate reached the Windows XLL and Excel checks. Source and tests remain unchanged since the validated SIMD implementation.
XLL cross compilation and C lint passed. Wine could not create its server directory under the read-only default XDG runtime path. Rerun the full gate with XDG_RUNTIME_DIR pointing to a private writable target/gate-runtime directory.
The final full gate rerun uses writable cache and runtime directories. Monitoring the cached checks and Wine runtime test; no code changes were required for the environment restrictions.
The rerun passed SIMD and host no_std checks again. Continuing through cached bindings with the writable Wine runtime directory; no implementation or test changes remain.
The gate continues through Python and Perl on the final environment-adjusted run. ARM64 std/no_std tests, forced scalar dispatch, and prerequisite failures are all validated.
Python wheel and Perl checks passed again. MATLAB/Octave replay is running before the XLL runtime retry. No further source edits are necessary.
The final rerun reached XLL lint after MATLAB/Octave passed with zero replay differences. Waiting for Wine runtime and Excel add-in checks.
Wine ignores the writable XDG runtime override and still requires read-only /run/user/1000/wine. The full gate is environment-blocked at the XLL runtime harness. SIMD and all preceding checks pass; run the remaining Excel checks separately and report this limit explicitly.
Implementation is complete: NEON lane buffers match ARM64 widths, ARM64 forced-scalar coverage and boundary/extreme tests are added, and required ARM64 gate tools fail by name without changing the protected workflow tests. Full gate verification is blocked only by Wine's read-only /run/user/1000/wine runtime path; all preceding checks pass.
Final verification: Excel suffix lint/types checks and all eight Node tests passed; git diff --check passed. All requested code and tests are written. ARM64 clippy and QEMU std/no_std bit equality plus forced scalar tests pass. Full tools/gate.sh cannot reach GATE GREEN because Wine requires the read-only /run/user/1000/wine directory.
