I will inspect the existing gate scope selector and its regression tests.
I will implement the packet's language, Rust-test, documentation and unknown-file rules.
I will keep merge-gate behavior unchanged and run only focused tests and checks.
The referenced upstream model will be used only if an approved offline copy exists.
Inspected the selector: tests-only and language gate/lint files currently fall back to the whole gate; documentation-only changes also fall back. Next I will add failing regressions for these cases.
Added regression cases before implementation; the baseline self-test is running. Implemented ownership for Rust tests, language gate/lint helpers, neutral text, and transitive NEEDS; added shell-validation caching to keep self-tests fast.
Baseline regressions failed for the intended rules. The implementation now passes ownership checks; I am checking actual retained step titles and keeping shared C build/check prerequisites unchanged.
Focused ownership self-test passed. Actual gate inspection found wasm/XLL changes retain a MATLAB step through a reused variable; next I will fix that false dependency and test exact retained language sets. mw-test misclassified the Rust test as pytest, so cargo runs the focused Rust harness directly.
Fixed setup parsing so a command with inline environment variables stays with its own language step. Expanded self-test to check every language plus Rust-only and documentation-only selections, repository checks, and absent/invalid review bases.
The stronger regressions caught a second false dependency: R and Perl each produce fixtures in target/perl. Restricting folder-based dependency inference to shared/core steps leaves binding dependencies to NEEDS. Next I will run lint and selector checks again.
All expanded selector checks and both focused Rust tests pass (1.80 seconds). Formatting is fixed; running the focused Clippy target, lint-standard checks, and final diff review. The full merge gate remains unmodified and is reserved for the factory.
Final lint checks found one Clippy assertion-style error in the new Rust test; changed it to assert_eq! without a lint exception. Lint-standard checks pass, including their mutation self-test. Re-running the focused tests and Clippy after that fix.
The final rerun rejected Clippy’s suggested cast under the repository’s trivial-casts deny rule. Replaced the empty comparison with a typed empty Vec and am rerunning the focused Rust checks; Python lint and formatting remain green.
Finished: both Rust regression tests pass in 2.19 seconds; focused Clippy, cargo fmt, selector self-test, Ruff check/format, lint-standard check/self-test and diff checks pass. The merge gate is unchanged and its full run is left to the factory as required.
