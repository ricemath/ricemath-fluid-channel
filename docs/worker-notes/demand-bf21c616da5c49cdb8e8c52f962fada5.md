# demand-bf21c616 attempt notes
Fix post-check findings: unused attribute code in test (line 56) and bloat 468>400 lines.
Plan: shrink python/pyo3/src/lib.rs and the bdd test, keep behaviour; run gate pyo3 step.
- rewrote lib.rs (169) and test (~120) compactly; dropped unused detail.code; running gate pyo3 step next
- clippy needless_pass_by_value and ruff SIM905/RUF005 fixed; focused tests 23 passed; running full gate
- 2026-12-07T20:23:13Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bf21c616da5c49cdb8e8c52f962fada5.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:24:15Z launcher: no commit for 62 s; 243 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bf21c616da5c49cdb8e8c52f962fada5.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:25:18Z launcher: no commit for 60 s; 305 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bf21c616da5c49cdb8e8c52f962fada5.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- full tools/gate.sh: GATE GREEN; done
