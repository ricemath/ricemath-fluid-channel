# X29: compound, parabola, horseshoe and egg sections (section-geometry part)

Search of `src/` and `spec/` by name (2026-12-15): no function for these shapes exists. `PLAN.md:54` lists them as not in 0.1.

| Function | Status | Reason |
|---|---|---|
| parabola: area, perimeter, top width, hydraulic radius | not built yet | blocked, see below |
| horseshoe: same four | not built yet | blocked |
| egg: same four | not built yet | blocked |
| compound section geometry | not built yet | blocked |
| compound conveyance, DCM and SCM | not built yet | blocked |

No signatures are fixed yet, because no public function is added.

## Blocker

AGENTS.md section 3.1 says a function row adds nothing to `src/lib.rs` or `src/section.rs`, so a new module cannot be registered. Section 2.2 says a row may not change `tests/fixtures/` or `tools/`, so the oracle reference values (mpmath) cannot be added. Nothing was left out for a licence or a recorded decision. The owner has been asked how to proceed (`NEEDS_OWNER.json`).
