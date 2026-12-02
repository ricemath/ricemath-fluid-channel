I will port the float helpers and fixture replay support, then implement the four culvert functions.
I will first write tests that fail on the base and preserve the Rust validation order and tolerances.
Only the four requested Go files and this required worker record will be written.
I will run the focused race tests, a deliberate replay perturbation, and the project gate.
Wrote forward and inverse replay tests and property ports first; now implementing validation and replay with unchanged oracle bounds.
Base tests failed with missing culvert symbols as required. Implementation and replay now written; running focused race tests and checking formatting/line budget.
All 300 fixture rows pass focused race tests; forward and inverse properties pass. Checking strict Go lint before reducing the initial draft to the requested line budget.
Strict lint found unused future math wrappers and NaN self-comparison; added wrapper checks and used math.IsNaN. Full gate started with a writable temporary lint cache.
Refactored shared validation and culvert dispatch to remove repeated code while preserving first-error reporting and arithmetic order.
Deliberately multiplied CulvertFullFlowLoss by 1+2^-40; the f64 replay failed with failed rows, then restored the implementation. Persistent 1+1e-6 rejection test also passes.
Fixed lint findings in compressed test assertions. The implementation is functionally complete, but the draft remains above the requested 400-line limit; continuing to reduce duplication without dropping required checks.
Consolidated replay collection into one shared runner with a captured-error reporter, preserving all route checks and rejection behavior. Re-running focused tests and lint.
Gate stopped because staticcheck tried a read-only cache; restarted with XDG_CACHE_HOME under /tmp. Split replay monotonicity checks to satisfy function-size lint and preserved checked step-number conversion.
Strict Go lint now reports zero issues. All fixture and property checks remain present; moved the common first-error helper into float.go so later modules can use it independently of culvert internals.
The gate passed Rust/C checks, strict Go lint, and race tests; cross builds are still running. Four requested Go files plus this mandatory record are the only paths changed from the dependency base. The Go files remain over 400 lines.
Final focused race run passes every replay and property test. Diff whitespace check passes; strict lint passes after moving the helper. Remaining task gap is reducing 542 Go lines to the 400-line cap without removing required coverage.
Stopped with tools/gate.sh exit 0 and last line GATE GREEN; all 300 fixture rows and property/rejection tests pass. Partial handoff: the four Go files total 542 lines, exceeding the 400-line cap. No git writes, push, publication, fixture edits, or dependency changes were made.
