# SVERIF report

Base: 313d4b7 (inherited implementation before this repair); checked 2026-12-06. Grade D: F1 is an API export omission; no sampled wrong numerical result was found.

Evidence: generated TSV has 240 independent O points (six per F40), 17 significant digits, with X where supported. Local Python 3.13, mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3 were used; no package/source download was requested. These versions differ from the recorded oracle environment. Later inputs are perturbed fixture seeds, then recomputed by repository oracle modules; Rust is never called by the generator.

| Statement | Result | Evidence / limit |
|---|---|---|
| D1.1 | yes | `fresh_points_f64` and `fresh_points_f32`: all 40 functions called; 240 rows per type pass. |
| D1.2 | yes | `fresh_points_f64` and `fresh_points_f32`: all 40 functions called; 240 rows per type pass. |
| D1.3 | yes | `fresh_points_f64` and `fresh_points_f32`: all 40 functions called; 240 rows per type pass. |
| D1.4 | yes | `fresh_points_f64` and `fresh_points_f32`: all 40 functions called; 240 rows per type pass. |
| D1.5 | yes | `fresh_points_f64` and `fresh_points_f32`: all 40 functions called; 240 rows per type pass. |
| D1.6 | yes | `fresh_points_f64` and `fresh_points_f32`: all 40 functions called; 240 rows per type pass. |
| D1.7 | yes | `fresh_points_f64` and `fresh_points_f32`: all 40 functions called; 240 rows per type pass. |
| D1.8 | yes | `fresh_points_f64` and `fresh_points_f32`: all 40 functions called; 240 rows per type pass. |
| D1.9 | yes | `python3 -I tools/check_specs.py`: 16 specs, 40 functions, 40 implemented, all consistent; PROVENANCE.md has no upstream module. |
| D1.10 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D1.11 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D1.12 | yes | Source declarations in src/section.rs, error.rs, float.rs and Cargo.toml; gate checks clippy, no_std and dependencies. |
| D1.13 | yes | Source declarations in src/section.rs, error.rs, float.rs and Cargo.toml; gate checks clippy, no_std and dependencies. |
| D1.14 | yes | Source declarations in src/section.rs, error.rs, float.rs and Cargo.toml; gate checks clippy, no_std and dependencies. |
| D1.15 | yes | tests/normal.rs::circle_ratios_are_the_peak passes for both exported constants; peak depth and adjacent values are compared. |
| D1.16 | yes | src/lib.rs VERSION uses CARGO_PKG_VERSION; gate version and binding example tests pass. |
| D1.17 | no | F1: 13 later functions absent from crate-root re-exports; ignored regression fails. |
| D1.18 | yes | Stub/panic scan of src/, capi/src/ and wasm/src/: no todo!, unimplemented! or panic! calls. |
| D1.19 | yes | `python3 -I tools/check_specs.py`: 16 specs, 40 functions, 40 implemented, all consistent; PROVENANCE.md has no upstream module. |
| D1.20 | yes | `python3 -I tools/check_specs.py`: 16 specs, 40 functions, 40 implemented, all consistent; PROVENANCE.md has no upstream module. |
| D1.21 | yes | Source declarations in src/section.rs, error.rs, float.rs and Cargo.toml; gate checks clippy, no_std and dependencies. |
| D2.1 | SKIPPED | F3: Six points per geometry function; requested 200 per section not generated. |
| D2.2 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.3 | SKIPPED | F3: Requested 100-point boundary sweep not generated. |
| D2.4 | SKIPPED | F3: Fresh O replay passes; original critical routines have no X implementation in the oracle. |
| D2.5 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.6 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.7 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.8 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.9 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.10 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.11 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.12 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.13 | SKIPPED | F3: Fresh replay passes; no additional fresh weak-jump point. |
| D2.14 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.15 | SKIPPED | F3: Fresh replay passes; the complete requested N set is not guaranteed by the sampler. |
| D2.16 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.17 | SKIPPED | F3: Fresh endpoint replay passes; intermediate station oracle outputs not retained. |
| D2.18 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.19 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.20 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.21 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.22 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.23 | yes | Fresh O/X replay passes for both types; six points per function, k=16/64 from shared tolerance helpers. Coverage is sampled, not a proof over the domain. |
| D2.24 | SKIPPED | F3: Fresh f32 O replay passes; coefficient-specific bit-equality audit incomplete. |
| D2.25 | yes | Gate cargo test workspace and no-default-features: original and later fixture replays pass. |
| D3.1 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.2 | yes | `nonfinite_inputs_have_typed_errors`: every float argument slot in the fresh set rejects both infinities as InvalidInput in f32/f64. |
| D3.3 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.4 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.5 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.6 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.7 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.8 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.9 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.10 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.11 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.12 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.13 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.14 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.15 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.16 | yes | tests/energy_curve.rs::energy_below_depth_is_invalid passes in the gate. |
| D3.17 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.18 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.19 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.20 | yes | tests/step_profile.rs::bad_stations_and_lengths_are_invalid and earlier_depths_are_kept_on_a_step_error pass. |
| D3.21 | yes | tests/profile_class.rs::depth_order_and_boundaries and critical_bed_classes_and_horizontal_boundaries pass. |
| D3.22 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.23 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.24 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D3.25 | yes | src/error.rs derives Clone/Debug/PartialEq/Eq, uses the default Error::source, and error::tests::errors_display passes all four display variants. |
| D3.26 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.1 | SKIPPED | F3: Requested 1000 sorted depths per section not run. |
| D4.2 | yes | tests/section.rs::trapezoid_is_rectangle_plus_triangle and circle_halves_are_complements pass. |
| D4.3 | yes | tests/section.rs::trapezoid_is_rectangle_plus_triangle and circle_halves_are_complements pass. |
| D4.4 | SKIPPED | F3: Unqualified strict depth monotonicity excludes the circular descending-discharge branch; scope needs clarification. |
| D4.5 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.6 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.7 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.8 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.9 | yes | tests/energy_curve.rs::minimum_energy_inverts_maximum_discharge and discharge_at_the_root_is_the_maximum_and_less_off_it pass. |
| D4.10 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.11 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.12 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.13 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.14 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.15 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.16 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.17 | yes | tests/weir_heads.rs::route_p passes, including zero-side-slope and weir inverse identities. |
| D4.18 | yes | tests/weir_heads.rs::route_p passes, including zero-side-slope and weir inverse identities. |
| D4.19 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.20 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.21 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.22 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D4.23 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D5.1 | yes | Header name inventory: all F40 names present; gate compares exported C symbols to the generated header. |
| D5.2 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D5.3 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D5.4 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D5.5 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D5.6 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D5.7 | yes | Textual inventory of Go, cgo, wasm, ctypes and C: zero missing F40 names; open rows were not queried. This proves presence only; numerical replay is separate. |
| D5.8 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D5.9 | yes | Textual inventory of Go, cgo, wasm, ctypes and C: zero missing F40 names; open rows were not queried. This proves presence only; numerical replay is separate. |
| D5.10 | yes | Gate: wasm replay 5410 fixture rows with equal bits; Python 107 tests pass; Go/cgo race tests and C workspace replay pass. Later replay coverage beyond original fixtures remains in F3. |
| D5.11 | SKIPPED | F3: No 100-point-per-function cross-binding fresh replay harness exists in this row. |
| D5.12 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D5.13 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D5.15 | SKIPPED | F3: MATLAB gate reports seven unbound functions (the two culvert inverses, three energy-curve functions, profile_class, standard_step_profile); XLL textual inventory lacks the later 13. Extra surfaces are outside the five audited binding chains. |
| D5.14 | yes | Textual inventory of Go, cgo, wasm, ctypes and C: zero missing F40 names; open rows were not queried. This proves presence only; numerical replay is separate. |
| D6.1 | no | F2: standard_step_profile doc lacks per-item units, citation and f32 rule. |
| D6.2 | no | F2: standard_step_profile doc has no caller-type/round-once statement. |
| D6.3 | no | F2: 42 function/module doctests pass; VERSION and Float items do not each have an example. |
| D6.4 | no | F2: 11 original specs record read: none but their route-X citation locator contains a method description instead of missing; other book locators are missing. |
| D6.5 | yes | All 16 specs contain the 13 required top-level fields (standard-library scan). |
| D6.6 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D6.7 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D6.8 | yes | src/lib.rs crate docs specify consistent units, g and k, SI 1 and US 1.486; section/weir docs state dimensionless side slope and radians. |
| D6.9 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D6.10 | yes | PROVENANCE.md read: mpmath/numpy/scipy and unread books recorded; source denylist remains excluded. |
| D6.11 | yes | Gate compares generated validation-report.json and checks docs/examples; README and CHANGELOG exist. |
| D6.12 | no | F2: PLAN.md still says 27 functions and excludes profiles/bindings while specs enumerate 40. |
| D6.13 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D6.14 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D7.1 | yes | `python3 -I tools/check_fixtures.py`: 5 files match tests/fixtures/MANIFEST. |
| D7.2 | yes | Both original fixture headers name Python 3.14.4, mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1, generator 1.0, date and 100-digit precision; these match PROVENANCE.md. |
| D7.3 | yes | Standard-library row count: 2342 rows per original fixture; check_specs reports 40 functions including later specs. |
| D7.4 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D7.5 | yes | Oracle Python source scan found no Rust/ctypes/subprocess/cargo invocation; generator imports repository formulas and scientific packages only. |
| D7.6 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D7.7 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D7.8 | yes | Gate tests/replay_guard.rs: 10 passed, including deliberately wrong forms rejected by shared helpers. |
| D7.9 | SKIPPED | F3: cargo mutants is installed; no fresh 20-mutant sample run. |
| D7.10 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |
| D7.11 | yes | Gate cargo test --no-default-features: 29 unit tests pass; fixture and doc tests also pass. |
| D7.12 | SKIPPED | F3: Existing gate tests provide partial evidence; the full per-item, per-edge or source audit specified by this statement was not completed. |

F1 (D), D1.17: missing root imports: chezy_coefficient, culvert_full_flow_discharge, culvert_outlet_control_discharge, energy_discharge, manning_roughness, max_discharge_at_energy, mean_boundary_shear_stress, minimum_specific_energy, profile_class, standard_step_profile, trapezoidal_weir_discharge, trapezoidal_weir_head, v_notch_weir_head. Module functions exist. Proof: `cargo test --offline --test sverif -- --ignored` exits 101: `later_functions_are_reexported ... FAILED`; assertion `include_str!("../src/lib.rs").contains("minimum_specific_energy")` is false. Result: 0 passed; 1 failed; 0 ignored. No code fix in this row.

F2 (B), D6.1/D6.2/D6.3/D6.12: documentation completeness and stale scope statements. `python3 -I tools/lint/check_fn_docs.py` prints `ok, 40 public functions have their sections`; this structural check does not prove units/citations/f32 policy on every item. Example read: src/step.rs standard_step_profile has usage/errors/examples/see-also but no explicit f32 policy or citation.

F3 (B): all SKIPPED rows above are grouped here. Missing tools/sources: cargo-public-api absent (used source declarations); llvm-cov installed but llvm-tools-preview absent, so summary command fails before coverage; exact provenance package versions and upstream book texts unavailable; no upstream code module exists. Coverage is not correctness evidence. No fresh mutation sample, exhaustive edge grid or cross-binding fresh harness was run. SKIPPED rows are unresolved, never passes.

Binding replay audit: C capi/tests/replay.rs originally streams the 27-function fixtures; later surfaces require their separate tests. capi/tests/mutants_1_fields.rs covers depths/depths_len mapping, not all error variants. Python tests/test_replay.py enumerates all 40 functions. Go replay and cgo tests use typed errors; full NoConvergence reachability per binding was not established. No absent pyo3/SIMD surface is a finding. Extra XLL omissions are recorded under D5.15 without grading absent/open expansion work.

Validation: focused sverif tests: 5 passed, 1 ignored, 0 failed (0.14 s); ignored run: 1 failed as expected. Full gate result pending.

SVERIF: D 2026-12-06 313d4b7
