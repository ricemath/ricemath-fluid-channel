# Worker notes: FCHAN-PYTHON-PYO3-PYRMFLUIDCHANNEL-1

Plan: new Cargo package python/pyo3 (cdylib, pyo3 0.30.1 from the offline cache, abi3-py311,
extension-module), module pyrmfluidchannel._native_pyo3 with the exception classes of _errors.py
made at module init with type() (no unsafe), a Rust Error -> status/class map like capi, a pyo3
gate step, and pytest tests (pytest-bdd is not installed, so the feature file is the spec and the
test module implements its scenarios as plain pytest functions).
- package, lockfile, lib.rs, feature, tests, gate step written; clippy clean; next: run the pyo3 step by hand
- ruff SLF001 on _raise_*: renamed hooks to raise_status/raise_sample; next: full gate
- 2026-12-07T20:06:04Z launcher: no commit for 63 s; 310 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bf21c616da5c49cdb8e8c52f962fada5.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:07:08Z launcher: no commit for 60 s; 375 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bf21c616da5c49cdb8e8c52f962fada5.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:08:12Z launcher: no commit for 60 s; 439 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bf21c616da5c49cdb8e8c52f962fada5.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:09:16Z launcher: no commit for 61 s; 502 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bf21c616da5c49cdb8e8c52f962fada5.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:10:19Z launcher: no commit for 60 s; 565 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bf21c616da5c49cdb8e8c52f962fada5.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:11:22Z launcher: no commit for 60 s; 628 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bf21c616da5c49cdb8e8c52f962fada5.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:12:30Z launcher: no commit for 62 s; 696 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bf21c616da5c49cdb8e8c52f962fada5.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:13:32Z launcher: no commit for 60 s; 758 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bf21c616da5c49cdb8e8c52f962fada5.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T20:14:33Z launcher: no commit for 60 s; 820 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-bf21c616da5c49cdb8e8c52f962fada5.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- full gate running in the background (slow: Go, wine, Octave steps)
