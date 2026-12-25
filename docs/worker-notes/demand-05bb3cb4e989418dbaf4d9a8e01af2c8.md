# Worker notes demand-05bb3cb4e989418dbaf4d9a8e01af2c8
Plan: make tests needing cc/cobc/python3/bash skip when missing (tool_present helper), gate exports RICEMATH_REPO_TESTS=1 already.
Fix gate review findings: clippy (eprintln, expect), cargo fmt diff in capi/tests/docs_examples.rs.
Verify with focused tests only; not the whole gate.
- min 5: tool_present already in tests/ and capi/tests/; clippy denies expect/unwrap/print_stderr, so run clippy on tests next and fix
- clippy --workspace --tests passes (exit 0). Committed fmt fix. Running Rust-only-PATH proof cargo test in background (/tmp/fchan-proof.txt).
