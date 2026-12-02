Implement the optional cgo package over the existing C API, preserving pure Go as the default.
Write fixture agreement, error mapping, concurrency tests, and four benchmarks before the wrappers.
Limit implementation changes to go/cgo and docs/go.md; record progress here as required.
Run focused Go checks, record benchmark results, and finish with the project gate.
Read header, Go signatures and fixture helpers; use per-call C error details and table-driven f64/f32 agreement tests. CodeGraph index is empty, so source reads follow its unsuccessful query.
- 2026-12-02T22:28:28Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-ddc1426bfc6e4e5a887f78002bfed97e.md.
Wrote all 27 header-declared function pairs into fixture tests before implementation; initial compile should fail on missing cgo wrappers. Header has 27 pairs, not the packet estimate of 30.
Initial test compile failed on missing wrappers as expected. Implemented 54 wrappers using numeric C-boundary packets and generic shape helpers; no unsafe or lint exemptions. Formatted code and tests total 709 lines.
Focused lint found two test-helper issues (exhaustive enum switch and function length); split scalar adaptation and use a condition switch. Lint cache is read-only; use a writable temporary cache on subsequent checks.
Race tests passed: all 2342 fixture rows per precision, including errors; successful equal-bit rows 1497 f64 and 1612 f32 (3109 total). Resolving the final staticcheck test-helper suggestion without lint exemptions; full gate started.
Benchmarks completed: Go/cgo culvert 315.8/647.9 ns/op; Manning 181.0/487.6 ns/op. Added build, coverage, choice guidance and measured results to docs/go.md.
Full gate passed Rust/C checks but stopped at staticcheck because its default cache is read-only. Re-run with writable cache environment; test helper now switches on reflect.Type to satisfy both exhaustive and style linters.
Final focused race replay passed after helper changes: 2342 rows each; exact bits 1497/1677 successful f64 rows and 1612/1676 successful f32 rows. Golangci-lint reports 0 issues. Full gate has passed Go race tests and all four one-iteration benchmarks; cross builds are running.
Complete: tools/gate.sh exited 0 with final line GATE GREEN, including all five CGO_ENABLED=0 cross builds. Final diff is limited to the three cgo files, docs/go.md, and this required progress note; under 800 added lines. No manual git writes, push, publish, fixture changes, or omitted requested tests.
