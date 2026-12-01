# FCHAN-NORMAL-DEPTH

Implement `normal_depth` and `chezy_normal_depth` exactly as the `src/normal.rs` module doc: section check, then positive inputs, conveyance from `section::geometry`, `solve_monotone`, and the circle's lower root below the max-discharge depth. Replay and route P tests go in `tests/normal.rs`. Set `spec/normal.yaml` to `implemented`. No other source files.

Read AGENTS.md, PLAN.md, the normal stub, `critical.rs` (the model), `solve.rs`, error checks, geometry, and the replay helper. Fixture error names match that check order.
Next: write `tests/normal.rs` and `src/normal.rs`, then `cargo test --offline --test normal`.
Wrote `src/normal.rs`, `tests/normal.rs`, and set `spec/normal.yaml` to implemented. Next: rustfmt and `cargo test --offline --test normal`.
`cargo test --offline --test normal`: 9 passed (replay f64/f32 and route P). `widen` needed a non_exhaustive wildcard. Next: clippy, then `tools/gate.sh`.
Gate was green. Diff vs seed was 489 insertions, over the 400-line cap, so the route P tests were tightened. Next: retest and recount.
- 2026-12-01T09:18:16Z launcher: no commit for 60 s; 810 s elapsed. Files changed so far: docs/worker-notes/demand-8ad8c5d93f784f40ac8fef7cb227d824.md, spec/normal.yaml, src/normal.rs, tests/normal.rs.
