Read repository rules and inspect the MATLAB generator and C exports.
Follow the owner clarification: standard_step_profile remains explicitly deferred because C does not export it.
Write the skipped-list regression first, then make only the necessary generator and generated-output changes.
Run focused checks and the project gate; record results and any host limitations.
Confirmed the C header has no profile export; wrote test_shapes.m first and observed its expected failure because --list-skipped is empty. Next record the deferred function in the generator and rerun.
The focused Octave regression now passes; --list-skipped names only standard_step_profile and --check passes. Regeneration produced no wrapper changes, as expected with no new C export. The full gate is running.
Gate progress: fixture/spec/doc checks, rustfmt, Clippy, lint self-tests, C checks, JavaScript checks and Python lint passed; Rust workspace tests are compiling. No fixture or manifest change is needed because this generator is not listed in the fixture MANIFEST.
Rust workspace and no_std test suites passed so far; the gate continues through documentation and binding checks. Changes remain the generator, the new Octave regression, and this required worker note.
The gate stopped at Go staticcheck because its default cache is read-only. Rerun with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/; no source or configuration change is needed. The optional thumb microcontroller target is absent.
- 2026-12-04T06:46:49Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-bee5ae6acc67418abaa5d58be0807174.md, matlab/tests/test_shapes.m, tools/matlab/gen_mex.py.
The cache override resolved staticcheck; Go lint reports zero issues. The repeated Rust, C, documentation and fixture checks passed, and the gate is running the remaining language bindings.
Go race tests and one-iteration benchmarks passed; cross-platform Go compilation is still running. No further edits are needed while the gate runs.
Complete: the gate exited 0 with final line GATE GREEN using writable cache overrides. MATLAB style/lint/metrics, gateway C checks, MEX build and all Octave tests passed; generator --check passed. Optional thumbv7em-none-eabihf and wasm32-unknown-unknown checks were skipped because their targets are absent. Final diff check passed; only the generator, test_shapes.m and this required note changed. No new profile wrapper was added, per the owner clarification.
