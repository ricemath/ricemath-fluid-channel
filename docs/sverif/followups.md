KEY_TAIL: SVERIF-FIX-1-ROOT-EXPORTS
TITLE: Export the later hydraulic functions from the crate root
SIZE: m
DEPENDS_ON: none
TEXT:
F1 (D1.17). Add the 13 missing crate-root re-exports listed in report.md. Turn on tests/sverif.rs::later_functions_are_reexported and replace its source-presence probe with a consumer import test of every missing function. Allowed files: src/lib.rs, tests/sverif.rs. Preserve all module signatures, numerical methods, fixtures and dependencies.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 13 module functions, when a Rust consumer imports them at the crate root, then tests/sverif.rs::later_functions_are_reexported compiles and passes without ignore.
2. Given existing clients, when the gate runs, then all existing function, binding and no_std tests still pass.

KEY_TAIL: SVERIF-FIX-2-DOC-CONTRACTS
TITLE: State the number-type policy and reconcile the release scope
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D6.1, D6.2, D6.3, D6.4, D6.12). Audit public-item units, range, citations, examples and the D45 f32 policy. Reconcile stale PLAN.md scope/count sentences with implemented specs. Allowed files: src/*.rs documentation comments, spec/*.yaml citation locators, PLAN.md, tests/fn_docs.rs. Do not change numerical code, coefficients, dependencies, citations read status or any fixture. No ignored numerical test is activated by this documentation row.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public item, when tests/fn_docs.rs checks the required documentation, then units, range, citation status and number-type policy are explicit.
2. Given the implemented spec inventory, when tests/fn_docs.rs checks scope statements, then the documented function count and included surfaces agree with the inventory.
3. Given examples, when cargo test --doc runs, then every added example passes.

KEY_TAIL: SVERIF-FIX-3-VERIFICATION-GAPS
TITLE: Complete the skipped verification evidence
SIZE: m
DEPENDS_ON: none
TEXT:
F3: complete the SKIPPED entries of report.md in bounded module groups, starting with edge argument names, fresh boundary grids, cross-binding coverage inventories and source-backed doc checks. Allowed files: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. No ignored F1 test is activated here; do not fix production code or widen tolerances. Use independent repository oracles. If a module needs more than 40 minutes of authoring, retain its unresolved statement ids and define a dependent continuation. Exact package versions, upstream source text, LLVM tools and fresh mutation results must be obtained or remain explicitly SKIPPED with the actual reason.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each covered module, when tests/sverif.rs replays its generated points and edge inputs, then both float types meet the existing conditioned bounds and error-field contracts.
2. Given a check lacking a tool or source, when docs/sverif/report.md is read, then it retains SKIPPED with the specific unavailable prerequisite and never claims a pass.
3. Given the generated TSV, when tests/sverif.rs checks freshness and function counts, then every function has at least three fresh inputs and no existing fixture input is reused after rounding.
