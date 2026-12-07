# demand-bf21c616 attempt notes
Fix post-check findings: unused attribute code in test (line 56) and bloat 468>400 lines.
Plan: shrink python/pyo3/src/lib.rs and the bdd test, keep behaviour; run gate pyo3 step.
- rewrote lib.rs (169) and test (~120) compactly; dropped unused detail.code; running gate pyo3 step next
- clippy needless_pass_by_value and ruff SIM905/RUF005 fixed; focused tests 23 passed; running full gate
