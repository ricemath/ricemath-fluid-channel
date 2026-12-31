Implement the assigned per-language lint entry point and move existing independent checks into it.
Keep library-dependent checks in their gate steps and preserve all lint options.
Add isolated Rust tests for selection, findings, and missing tools, including packaged-crate guards.
Run the focused tests and the complete lint entry point; the factory runs the full gate.
- 2026-12-31T14:51:40Z launcher: no commit for 63 s; 154 s elapsed. Files changed so far: docs/worker-notes/demand-18d5ce027e0446b78dfb8ca0cb2b47f9.md, tests/lint_script.rs.
Focused regression tests first failed because tools/lint.sh was absent; implemented the script and moved independent gate checks with their options.
Gate prerequisite regression tests: all 79 passed; gate-scope self-test passed. Fixed the false-linter diagnostic to use stderr because PHP syntax stdout is intentionally hidden.
Five isolated lint tests pass in 0.65 seconds. Clippy found one std/core import to correct; all-language lint found a read-only shared staticcheck cache, so subsequent checks use a writable cache.
Clippy and shell syntax checks pass. Packaged-crate regression run is in progress. Ada rule spelling is corrected; COBOL needs the same extended fixed-column width used by its existing build.
Packaged tests exposed that tools/oracle is shipped, although lint tooling is not: changed the present guard to tools/lint/. COBOL uses free format in its existing build; match that format instead of imposing fixed columns.
COBOL lint now passes with its existing free-format syntax. Split Ada input validation from profile classification to meet the enabled complexity rule without exceptions or changing validation order.
Packaged regression tests now pass. Added --list and failure-continuation edge cases; checking the updated seven-test suite and lint standard. Ada compilation and all-language lint are still running.
Seven lint regression tests and strict Clippy pass; lint-standard checker and mutation self-test pass. First all-language run finished; only Go cache permissions and the now-corrected Ada/COBOL checks failed.
The isolated Go check passes with a writable cache. Ada lint still reports a finding after the first complexity fix; rerunning with normalized progress output to expose the remaining diagnostic.
Ada AUnit suite passed all 30 tests; the seven lint tests passed under an empty HOME and /usr/bin:/bin. Final package and no_std-mode checks are running.
All seven tests pass from the unpacked crate with the lint tooling absent. Ada linter now has no visible source diagnostic but exits nonzero; capturing its output without progress counters to diagnose the tool invocation.
Packaged, no_std-mode, rustfmt, joined-parts checks and repository-basics self-test pass. Limit lint concurrency to two independent languages to meet the runtime budget without dropping checks.
The Ada wrapper truncates progress output before diagnostics reach the caller. Use gnatcheck quiet mode to retain diagnostics; regression tests still pass with the two-worker lint runner.
Ada lint exits nonzero without a stdout diagnostic even in quiet mode. Checking its report options to surface the violation before the final all-language run completes.
Use gnatcheck --brief -m0 -j2: unlike quiet mode, brief mode retains all findings and suppresses only progress. No new lint exception was added.
An older lint invocation was still reading the script when its runner was edited, so that old invocation cannot count as final evidence. Leave the script unchanged during the final verification run.
Final checks remain limited to this task: no full gate was run. The remaining independent language checks continue while Ada brief-mode diagnostics are collected.
Ada lint passes with brief-mode reporting. Final immutable all-language lint run started with writable Go caches and a two-worker limit.
A direct Ada diagnostic report revealed one more existing complexity finding in measured_forms.adb; address it before accepting the final lint result.
The final script is unchanged while verification runs. Both Ada changes only extract validation helpers; lint rules and numerical operations remain intact.
Extracted correlation validation in Ada measured forms to remove its pre-existing complexity finding; preserved the size check, comparison order and error messages. The parallel all-language runner measured 162.8 seconds in a previous invocation; final immutable verification remains in progress.
After both Ada refactors, all 30 AUnit tests pass again. The seven lint regression tests pass in 0.68 seconds; Clippy and lint-standard verification are finishing.
Final all-language lint has passed C, JavaScript, Go and Ada. No source findings remain so far; checking total runtime before accepting the runner.
Improved the two-worker runner to start the next language as soon as a worker finishes, avoiding idle time beside slow checks. Replaced the script atomically so the already-running verification retains its original file descriptor.
Seven regression tests and strict Clippy pass with the rolling two-worker queue. Made the isolated utility links portable across Unix systems that place utilities in /bin instead of /usr/bin.
All 17 languages passed the immutable paired-worker run, but it took 202.1 seconds. The rolling two-worker runner is now under timed verification to meet the three-minute requirement.
The final portable seven-test suite passes, strict Clippy passes, and no lint exception was introduced. The packaged test run and rolling-worker all-language timing are in progress.
All seven final Rust tests pass from the packaged crate. Joined parts, lint-standard checks, shell syntax, rustfmt and diff whitespace checks pass.
Final empty-HOME and /usr/bin:/bin run passes all seven tests. The rolling lint run is processing the remaining languages without reported findings.
All implementation work is written. Awaiting only the timed all-language lint result; the whole project gate remains assigned to the factory.
The rolling run has passed Ada, MATLAB and Excel as well as the earlier languages; remaining checks are XLL, Kotlin, PHP, Swift and Visual Basic.
Final all-language lint passed all 17 languages, exit 0, in 142.7 seconds with the rolling two-worker runner and writable Go cache.
Completed: seven isolated Rust tests, packaged-crate tests, empty-HOME tests, strict Clippy, 30 Ada tests, 79 gate-prerequisite tests, lint-standard/self-test, gate-scope, shell syntax, rustfmt and whitespace checks passed. The full gate was not run, as required by this session; criterion 4 awaits the factory gate.
