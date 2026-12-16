# X29: compound, parabola, horseshoe and egg sections (section-geometry part)

Search of `src/` and `spec/` by name (2026-12-15): no function for these shapes exists. `PLAN.md:54` lists them as not in 0.1.

| Function | Status | Reason |
|---|---|---|
| parabola: area, perimeter, top width, hydraulic radius | left out for now | waits for the oracle row |
| horseshoe: same four | left out for now | waits for the oracle row |
| egg: same four | left out for now | waits for the oracle row |
| compound section geometry | left out for now | waits for the oracle row |
| compound conveyance, DCM and SCM | left out for now | waits for the oracle row |

No signatures are fixed yet, because no public function is added.

## Why nothing is built yet

The owner decided to split the work: first a row for the oracle formulas and fixtures (`tools/oracle/`, `tests/fixtures/`), then a row for the module and its registration in `src/lib.rs`.

The oracle row has not landed on this branch. The scope of this task does not include `tools/` or `tests/fixtures/`, and `AGENTS.md` section 2.2 does not let a function row change them. Nothing was left out for a licence or a recorded decision.
