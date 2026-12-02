Review the existing Go helpers, culvert implementation and replay tests against the Rust reference.
Reduce the four-file change from 542 to at most 400 lines without weakening checks or changing fixtures.
Run focused Go tests, the replay mutation check, and the declared project gate.
Compared Go with Rust: retain O/X/P formulas and all replay counts; reduce duplicated validation and result handling first.
Focused race tests pass for all 300 fixture rows and properties; continuing to remove duplication while preserving replay formulas.
Reused cmp.Or for ordered error selection and fixture.Float for optional fields; consolidated float predicate checks and f32/f64 checks into replay.
