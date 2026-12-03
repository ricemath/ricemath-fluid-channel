Implement the JavaScript wrapper and hand-written declarations for the existing WebAssembly ABI.
Read PLAN.md, provenance, repository rules, and the ABI before changing the four task files.
Verify wrapper behavior and declaration parity with Node, then run the declared project gate.
Keep progress and validation outcomes here; the launcher handles commits.
- 2026-12-03T10:41:51Z launcher: no commit for 61 s; 93 s elapsed. Files changed so far: docs/worker-notes/demand-0bd4bae978e04aedbd90f891a5c21627.md.
Read the ABI and C detail layout; initial Node import failed as expected. Implemented the wrapper table, record packing, name lookup, fresh memory views, and stateless errors; declarations and focused checks follow.
Built the wasm release target successfully. First focused Node check prints `0.1.0 3 5` for version, flow area, and wetted perimeter; declarations now list all 40 named members plus call. Next verify errors, all ABI samples, source forms, and memory growth.
Focused error check exposed a test expectation error: invalid section tags report field `kind`, not `section`; the wrapper correctly preserves the module detail. Added the wrapper guide, member table, and reproducible Node acceptance script.
Documented acceptance script passes values, C errors, unknown-name no-call behavior, and exact Functions parity. Extended tests reject a zero station as the core requires; change the test stations to valid nonzero offsets and continue; the gate is running.
All 40 named members and raw calls match the module in both precisions using its existing native sample arguments. ArrayBuffer, DataView, typed-array offset, compiled-module loading, memory growth, frozen profile copies, malformed calls, and declaration parity pass; gate JavaScript checks passed.
Re-ran both documented Node scripts after adding persistent memory-growth and frozen-profile assertions: output remains `0.1.0 3 5` and `PASS: values, errors, unknown name, declaration parity`. Waiting for the full gate; no wrapper failures remain.
Full workspace Rust/C/Wasm tests and documentation tests passed; validation-report comparison passed. Gate is now checking the no_std build and tests, followed by C and Go checks. All requested implementation files are complete.
Gate no_std tests, rustdoc, microcontroller builds, C symbol checks, 254-check C smoke test, and both C examples passed. Remaining gate steps are Go validation and cross builds; no source changes are needed.
First gate stopped in Go staticcheck because its default cache is on a read-only filesystem. Re-running the unchanged gate with XDG_CACHE_HOME set to the checkout's target/gate-cache; this is a command environment override, with no configuration edits.
Rerun passed the Rust, C, JavaScript, no_std, and document checks again; Go static analysis is now running with a writable cache. The cache override resolved the initial filesystem issue so far.
Go static analysis reports 0 issues; race tests and benchmarks passed. Gate is on its final cross-build checks for five targets and the big-endian vet check.
