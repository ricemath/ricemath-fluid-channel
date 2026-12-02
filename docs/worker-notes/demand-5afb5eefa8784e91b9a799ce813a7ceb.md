Implement the eleven requested C wrappers using the existing core functions and error-detail helpers.
Read the repository rules and existing boundary before writing tests that fail on the base.
Keep implementation changes in capi/src/lib.rs; preserve generated fixtures and core mathematics.
Verify both float widths, error positions, pointer handling and layouts, then run tools/gate.sh.
- 2026-12-02T11:10:25Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-5afb5eefa8784e91b9a799ce813a7ceb.md.
- 2026-12-02T11:11:56Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-5afb5eefa8784e91b9a799ce813a7ceb.md.
Tests first failed because the new structs and exports were absent; after implementation all 25 C API tests pass, including both widths and error details. Next run the gate and inspect the export set and line budget.
Base comparison: listed signatures and validation behavior are preserved; culvert_full_flow_loss now uses an extracted barrel_geometry helper with the same operations. Later core APIs remain outside this C scope.
Clippy and lint checks pass without exceptions. Verified the source declares exactly 27 f64/f32 wrapper pairs plus three infallible exports (57 names); implementation adds 324 lines relative to the error-detail dependency.
Workspace tests and validation-report comparison pass. The gate is building no_std tests; the C API no_std test run is queued behind its build lock. Only capi/src/lib.rs and this required worker note differ from the dependency head.
The gate's core no_std tests pass. Extra C API host no_std testing fails in unchanged infrastructure: existing test helpers require Vec/String and the host static/cdylib lacks panic support; no task code caused those diagnostics, so preserve scope and report the limitation.
Finished: tools/gate.sh exits 0 with GATE GREEN, including workspace tests, strict clippy, documentation and the microcontroller no_std build. All requested wrappers and tests are written; the extra host C API no_std command remains limited by unchanged test helpers and panic configuration.
