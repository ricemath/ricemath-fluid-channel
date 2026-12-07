KEY_TAIL: SVERIF-FIX-R3-1-DOC-ITEMS
TITLE: Close the open documentation findings D6.1 and D6.3
SIZE: m
DEPENDS_ON: none
TEXT:
D6.1, D6.3. No ignored test; the row adds a test to tests/fn_docs.rs that fails today. The standard_step_profile doc states the f32 rule and the citation status; VERSION and the Float items have an example or a stated reason. Files it may change: src/*.rs documentation comments, tests/fn_docs.rs. Limits: no numerical code, coefficient or fixture change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the doc of standard_step_profile, when tests/fn_docs.rs reads it, then the f32 rule and the citation status are present.
2. Given VERSION and each Float item, when tests/fn_docs.rs reads the docs, then each has an example or a stated reason.
3. Given cargo test --doc, when it runs, then every added example passes.
