# FCHAN-MUTANTS-8 worker notes
Plan: read the 17 MISSED sites in gvf/critical/step/solve/energy, write killing tests in
tests/mutants_8_gvf_critical.rs (or cfg(test) modules for private fns), document equivalents
in docs/mutants/8-gvf-critical.md, then run cargo mutants on the files and tools/gate.sh.
- 17 sites unchanged since row 7; reasons re-checked; new fact: GROWTH_STEPS=2200 > f64 halving range, so 2 extra growth steps of critical.rs:132/134/140 mutants never reach the limit.
- wrote tests (2 pass) and docs/mutants/8-gvf-critical.md; next: cargo mutants run + gate
