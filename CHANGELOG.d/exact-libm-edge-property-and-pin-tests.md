# Exact libm, edge, property and name tests

- The version of libm is exact: `=0.2.16`. A test reads Cargo.toml and fails on another version. No result changes.
- New tests: `tests/edge_inputs.rs` (NaN, infinity, -0.0, subnormal and largest numbers in each argument of each plain function; no panic, no NaN without an error), `tests/properties.rs` (laws with a fixed seed for each module with calculations) and `tests/api_names.rs` (each plain function is in the pins, the edge test and the validation report or `docs/validation-gaps.tsv`).
- The edge test found no function that gave NaN or panicked, so no behaviour changes.
