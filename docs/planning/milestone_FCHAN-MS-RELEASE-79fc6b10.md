# Milestone FCHAN-MS-RELEASE-79fc6b10: Release: the next version

- FCHAN-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/fluid-channel: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | fbcf759b2b0655cf7bc73bcf0dda122e37a799fa
- FCHAN-PYTHON-PYO3-PYRMATHFLUIDCHANNEL | Python pyrmathfluidchannel by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - FCHAN-PYTHON-PYO3-PYRMATHFLUIDCHANNEL-1 | pyrmathfluidchannel pyo3 (a): Cargo package python/pyo3, module skeleton and exception classes | 3e1e2d921a1313f0589ca87dfb73f1224af24282
    - FCHAN-PYTHON-WHEEL-PYRMATHFLUIDCHANNEL | Python wheel pyrmathfluidchannel: the Rust C library inside a platform wheel, import package pyrmathfluidchannel, gate step, wheel workflow | dd8fba5ce41de35a28af74901eb47f97cf6f3f21
  - FCHAN-PYTHON-PYO3-PYRMATHFLUIDCHANNEL-2 | pyrmathfluidchannel pyo3 (b): every public ctypes function in the pyo3 module, by source module | 0c8ea7b236bc6d72e3c4f27ca9d48d72aa234b6a
  - FCHAN-PYTHON-PYO3-PYRMATHFLUIDCHANNEL-3 | pyrmathfluidchannel pyo3 (c): replay, __init__ switch, maturin wheel, CI workflow and docs | 178671819df788ea426eb2518b675ae8359a2479
