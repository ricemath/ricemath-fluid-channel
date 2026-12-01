This task completes the remaining hydraulic how-to guides and their index.
I will follow the existing guide structure and use only repository specifications and public APIs.
Each new Rust example will have a matching executable test; documentation links will be checked.
I will run the focused example tests and the declared project gate before finishing.
Read the existing four guides and specifications; four README task groups remain. Added acceptance tests before writing pages.
- 2026-12-01T17:23:14Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-e8540dd162674a0bbfbff22fb8d347da.md, tests/doc_examples.rs.
The new acceptance tests failed on the missing index and unresolved README links, as expected. Wrote four remaining guides and mirrored their Rust examples into named tests.
All four new public-API examples execute successfully. Corrected acceptance-test task selection and synchronized the rustfmt-formatted culvert block before running the gate.
Focused suite passes all 15 tests in 0.00 seconds. The gate found a similar_names lint in the new documentation checker; renamed the binding and clarified roughness units before rerunning.
Completed all eight README task groups with four new guides and an index mapping questions and synonyms to all public calculations. All README/guide links and executable blocks pass; tools/gate.sh ends GATE GREEN, including no_std and the microcontroller build. No pages remain to write.
