Review the existing Go helpers, culvert implementation and replay tests against the Rust reference.
Reduce the four-file change from 542 to at most 400 lines without weakening checks or changing fixtures.
Run focused Go tests, the replay mutation check, and the declared project gate.
Compared Go with Rust: retain O/X/P formulas and all replay counts; reduce duplicated validation and result handling first.
Focused race tests pass for all 300 fixture rows and properties; continuing to remove duplication while preserving replay formulas.
Reused cmp.Or for ordered error selection and fixture.Float for optional fields; consolidated float predicate checks and f32/f64 checks into replay.
- 2026-12-02T18:04:04Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: docs/worker-notes/demand-fc251d109d2e4ae0a6439cb3c0d6fc46.md, go/culvert.go, go/culvert_test.go, go/float.go, go/replay_test.go.
Focused tests remain green; lint requires explicit bounded step parsing and separate enum constants. Preserved per-row inverse k via replay observers.
Reduced the four Go files to 400 lines; all fixture bounds and inverse per-row k values remain unchanged. Running final lint, mutation check and gate.
The actual CulvertFullFlowLoss multiplied by 1+2^-40 failed replay with 'failed rows'; restored immediately. Gate needs writable staticcheck cache, so rerunning with XDG_CACHE_HOME in /tmp.
