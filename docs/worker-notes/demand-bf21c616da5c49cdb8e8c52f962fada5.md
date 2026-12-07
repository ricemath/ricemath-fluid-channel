# Worker notes: FCHAN-PYTHON-PYO3-PYRMFLUIDCHANNEL-1

Plan: new Cargo package python/pyo3 (cdylib, pyo3 0.30.1 from the offline cache, abi3-py311,
extension-module), module pyrmfluidchannel._native_pyo3 with the exception classes of _errors.py
made at module init with type() (no unsafe), a Rust Error -> status/class map like capi, a pyo3
gate step, and pytest tests (pytest-bdd is not installed, so the feature file is the spec and the
test module implements its scenarios as plain pytest functions).
- package, lockfile, lib.rs, feature, tests, gate step written; clippy clean; next: run the pyo3 step by hand
- ruff SLF001 on _raise_*: renamed hooks to raise_status/raise_sample; next: full gate
