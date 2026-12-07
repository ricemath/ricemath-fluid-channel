KEY_TAIL: SVERIF-FIX-R2-1-DOC-LOCATORS
TITLE: Close the open documentation findings D6.1, D6.3, D6.4
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D6.1, D6.3, D6.4). No ignored test; the row adds a test to tests/fn_docs.rs that fails today. Public items state units, range and citation status; spec locators for read: none citations are `missing`; every public item has a passing example or a stated reason. Files it may change: src/*.rs documentation comments, spec/*.yaml, tests/fn_docs.rs. Limits: no numerical code, coefficient or fixture change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every spec with read: none, when tests/fn_docs.rs reads its locators, then each is `missing`.
2. Given every public function, when tests/fn_docs.rs reads its doc, then units, range and citation status are present.
3. Given cargo test --doc, when it runs, then every added example passes.
KEY_TAIL: SVERIF-FIX-R2-2-SKIPPED-EVIDENCE
TITLE: Re-run the skipped verification with the oracle environment
SIZE: m
DEPENDS_ON: none
TEXT:
F3 (SKIPPED statements of report.md). Run tools/sverif/fresh_points.py with the venv interpreter where it is permitted, record package versions, run cargo llvm-cov and a bounded mutation sample, and add cross-binding coverage inventories. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the oracle environment, when fresh_points.py runs twice, then the two TSV outputs are byte-identical and the versions are in the report.
2. Given a prerequisite that is still missing, when the report is read, then the statement stays SKIPPED with the named reason.
3. Given each binding, when tests/sverif.rs lists the functions it covers, then all 40 functions are listed or SKIPPED with a reason.
