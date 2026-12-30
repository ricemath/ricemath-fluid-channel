# Release notes

This file lists what is new for a user of each release. The newest release is first.

## Unreleased

<!-- parts -->
- Docs: new pages for Kotlin, PHP, Swift and Visual Basic say that each package is in preparation and name the page to use now. The Languages line links to them.
- C library: the shared library names itself `libricemath_fluid_channel_capi.so` (Linux) or `@rpath/libricemath_fluid_channel_capi.dylib` (macOS), so a program finds it in the folder where it is installed, not in the build folder. Test: `capi/tests/soname.rs`; the C archive job checks the name and runs the library from a new folder.
- Licences: `NOTICE` carries the licence texts of the crates that the compiled packages contain (libc, libm, once_cell, pyo3, pyo3-ffi). `tools/third_party_notices.py --write` writes the last section; a gate step runs `--check`. libm is MIT only, and `NOTICE` says so. The wheel gate checks that `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in the built wheel equal the root files. Test: `tests/notice_copies.rs` (the npm package and the C archive copy the same files).
- Docs: the Excel page links to `docs/c-api.md` (it linked to a `c-api.md` that is not in the repository). `tools/check_links.mjs` refuses a template mark `@@NAME@@` and a link to a missing file of this repository in the pages (code is left out); test: `tests/check_links.test.mjs`.
- CI: the native, musl and emulated jobs of `.github/workflows/release-ci.yml` run every test file of `capi/tests/` (a loop over the files, not a list), so `measured_c`, `replay` and `uncertain_c` now run on each platform. The emulated jobs leave out four C-compiler tests by name, with the reason beside `LIB_CAPI_EMULATED_SKIP`. The C-library tests build the library when it is absent and honor `CARGO_TARGET_DIR`. The check `every_capi_test_file_runs_in_a_job_or_is_excepted` in `capi/tests/release_ci_package.rs` fails for a workflow without the loop. This run could not start the workflow (no network); the native command was run locally.
- CI: the platform jobs of `.github/workflows/release-ci.yml` find the one unpacked crate folder first and copy `num-core` and the patch line into it; the old wildcard targets made `cp` fail with "No such file or directory". `tools/check_release_cp_targets.mjs` refuses a `cp` or `>>` target with a wildcard (test: `tools/check_release_cp_targets.test.mjs`). The platform jobs were not run offline.
- CI: the two Alpine jobs of `.github/workflows/release-ci.yml` pass the `--config` path to cargo with double quotes and no single quote in the job script, so cargo gets a valid TOML value. Test: `tests/alpine_config_quotes.rs`.
- Tests: the exported-names test in `capi/tests/c_release_uncertain.rs` takes the leading underscore off each `nm` name on macOS, so it passes on the Mac platform jobs. No result changes and no check is removed.
- Package test: `tools/gate.sh` and the release CI now run `cargo test` on the unpacked crate package, as a user gets it. Tests of the repository itself (documents, lint, generators, other languages) are left out of the package.
- Rust API change (for release 0.2.0): the measured-value types of `ricemath_fluid_channel::uncertain` (`Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable`, `Field`) are now the shared types of the ricemath-core crate, so a measured number can go into another ricemath library with no conversion. The paths in this library do not change, and `Fraction` is also exported, so `Measured::from_fraction` works. `Measured::new` now gives the error `ricemath_core::measured::UncertainError`; it changes into the `UncertainError` of this library with `?`, with the same text. `WarningKind` has one more variant (`OutsideCalibration`). No result, warning or error text changes, and the C, wasm and Python packages do not change.
- CI: the GitHub gate runs for pushes to `main`, `dev-*`, `release/**` and tags, and for pull requests; task branches are gated on the developer's machine before merge.
- MATLAB and Octave: `minimum_specific_energy` is now `ricemath.fluidchannel.minimum_specific_energy(section, discharge, g)`, and `standard_step_profile` is `ricemath.fluidchannel.standard_step_profile(section, reach, depth, stations)`, which takes a vector of stations and returns a vector of depths.
- Excel XLL: `FLUIDCHANNEL.STANDARD_STEP_PROFILE` takes a range of stations (one column, at most 256) and spills the depth at each station into a column of cells.
- Excel XLL: the 51 functions with an uncertainty form in the C library have a `_U` function that takes a standard deviation for each input and gives value, std_dev and note.

- Excel (Office.js): the 14 parabola, compound-section and sediment functions have a `_U` form with a standard deviation for each input. Fortran: the same 14 functions, `sequent_depth` and `standard_step_depth` take `fc_measured` inputs.

- JavaScript: the 14 parabola, compound-section and sediment functions take `{ value, stdDev }` inputs. Ada: 40 weir, parabola, compound-section, sediment, section and culvert functions have a Measured form (`Measured_Forms`).

- R, Java and C# have the 14 parabola, compound-section and sediment functions; Excel XLL has 12 more functions (`profile_class` gives its class code as a number); R has a user page.

- C#: each in-scope method that has a C `_propagate` function (37 today) has an overload of the same name with one `Measured(value, stdDev)` for each input (`MeasuredSection`, `MeasuredCulvert`, `MeasuredReach` for sections, culverts and reaches), and a `...Propagate` method with spans and a correlation matrix. `MeasuredResult` has `Value`, `StdDev`, `Gradient`, `Warnings` and `IsAvailable`; the new error kind `ErrorKind.Unavailable` is for an unavailable output. Plain calls do not change. The overloads are written by `tools/gen_csharp_uncertain.py`.

- Ada: `tools/check_ada_uncertainty.py` lists each C function with a `_u` or `_propagate` form that has no Ada Measured overload (46 today, listed in `docs/uncertainty-scope.md`). The gate runs its self-test; the full check joins the gate when the Ada forms are written.

- Ada tests: the reference replay now checks the standard deviation of the new `Hydraulic_Radius` and
  `Centroid_Depth` uncertainty forms against the full reference gradient. New tests cover full correlation,
  the near_limit note, equal nominal bits with the plain call, and the unavailable circular section.

- Ada: `Section_Uncertain` has Measured overloads for `Hydraulic_Radius` and `Centroid_Depth` (rectangle, trapezoid, triangle). The list of the 49 functions still without an Ada form is in `docs/uncertainty-scope.md`.
- Python: the 37 functions that have a C `_propagate` entry point (and their `_f32` forms) accept your own number type (with `nominal` and `std_dev` attributes) in place of any scalar argument. New `NearLimitWarning`. Plain calls do not change.
- R: every function that has a C `_propagate` entry point accepts your own S3 number type (methods `fc_nominal`, `fc_std_dev`, optional `fc_covariance`, and the operators `+`, `-`, `*`) in place of any scalar or section, culvert or reach field. Plain calls do not change. `r/README.md` shows both calls.
- Python: the release workflow builds a source package (it needs Rust, no built C library) and wheels for free-threaded Python 3.14t; both are build artifacts and are not on PyPI yet.
- MATLAB and Octave: scalar measured inputs (a struct with `value` and `std_dev`) in every in-scope function, in the place of a number, returning `value`, `std_dev` and `gradient`; `near_limit` warnings; see `docs/matlab.md`. Plain calls do not change.
- Fortran: 14 new functions (`fc_parabola_*`, `fc_compound_*`, `fc_shields_parameter`, `fc_critical_shear_stress`, `fc_bedload_mpm`, `fc_bedload_eb`), tested against the reference data. COBOL has a user page, `cobol/README.md`, and `tools/gate.sh` builds and runs its tests.
- C release: add the Windows on ARM64 archive and the `x86-64-v3` and `x86-64-v4` archives for Linux and Windows. The normal archive stays the recommended one.
- Ada: new units `Normal` (`Normal_Depth`, `Chezy_Normal_Depth`), `Jump` (`Specific_Force`, `Sequent_Depth`, `Jump_Head_Loss`) and `Profile_Class` (`Classify`), and the procedure `Step.Standard_Step_Profile`. They replay the reference files in f32 and f64. The measured forms of these functions are not written in Ada.
- Java: measured overloads and `...Propagate` methods for `culvertFullFlowDischarge`, `culvertFullFlowLoss`, `culvertOutletControlDischarge`, `culvertOutletControlHeadwater`, `frictionSlope`, `gvfSlope`, `chezyNormalDepth`, `normalDepth`, `bedloadEb`, `bedloadMpm`, `criticalShearStress`, `shieldsParameter`, `compoundConveyanceDcm` and `compoundConveyanceScm`. New record `MeasuredCulvert`. Plain calls do not change.

- Java: measured overloads and `...Propagate` methods for `compoundFlowArea`, `compoundWettedPerimeter`, `compoundTopWidth`, `compoundHydraulicRadius`, `parabolaArea`, `parabolaWettedPerimeter`, `parabolaTopWidth`, `parabolaHydraulicRadius`, `standardStepDepth`, `chezyCoefficient`, `chezyDischarge`, `criticalSlope`, `manningDischarge`, `manningRoughness` and `meanBoundaryShearStress`. New record `MeasuredReach`. `sequentDepth` has no C propagate entry point yet. A test fails when an in-scope function of `docs/uncertainty-scope.md` has no `...Propagate` method. Plain calls do not change.

- Ada: measured overloads of `Flow_Area`, `Wetted_Perimeter` and `Top_Width` (rectangle, trapezoid, triangle) with standard deviation, gradient and `near_limit` notes. Plain calls do not change.
- Fortran: the generic names `fc_<name>` also take `fc_measured` inputs (and an optional correlation matrix) and give `fc_measured_out` with standard deviation, gradient and a note read by `fc_note_text`. Plain calls do not change. The replay test reads all 17 columns of the fixture.
- COBOL: 50 measured entries `<FUNCTION-NAME>-U` (copybooks `FCUDATA` and `FCUPROC`, generated by `tools/gen_cobol_measured.py`) call the C `_propagate` functions with arrays by reference, return gradients and a note read by `FC-NOTE-TEXT-U`; new page `cobol/README.md` and example `measured.cob`. Plain calls do not change.

- Add the C# and .NET assembly `RiceMath.FluidChannel` (folder `csharp/`) with a page, examples in C#, F# and Visual Basic, and tests.
- Pin plain Rust and C function signatures and f32/f64 result bits before adding uncertain numbers.
- Document numeric input limits and seams, with a scalar-call benchmark baseline.
- Add `uncertain` types and the `_u` and `_propagate` forms of `flow_area`, `wetted_perimeter`, `top_width`, `hydraulic_radius` and `centroid_depth` (module `section`). The plain calls do not change.
- Add the C measured calls `rm_fluidchannel_<name>_u` and `_f32_u` with the frozen `rm_measured` types to the optional uncertainty header. The plain header and calls do not change; `rm_fluidchannel_note_text` now names the input.
- Add measured inputs to the JavaScript package: pass `{ value, stdDev }` records in place of numbers and get `{ value, stdDev, gradient, inputs, warnings }`, with TypeScript overloads after the plain signatures. The module exports `rm_fluidchannel_wasm_call_u` and `_u_f32`. The plain calls do not change.
- Add the `sequent_depth_u` and `sequent_depth_propagate` forms (module `uncertain_flow`). The plain call does not change.
- The gate runs the Ada AUnit tests (`ada/tests.gpr`) in a clean build folder and fails when a test fails, when a test program crashes, or when AUnit or gprbuild is missing. It no longer prints SKIPPED for them. The Ada tests and their fixes are unchanged in result.
- Add the `_u` and `_propagate` forms of `parabola_area`, `parabola_top_width`, `parabola_wetted_perimeter`, `parabola_hydraulic_radius`, `compound_flow_area`, `compound_wetted_perimeter`, `compound_top_width` and `compound_hydraulic_radius` (module `shapes`). The plain calls do not change.

## 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Rust: new batch functions `rectangular_weir_discharge_batch` and `broad_crested_weir_discharge_batch` compute many weirs in one call. Each lane has the same bits, or the same error, as the plain function. `batch_kernel` gives the name of the kernel. Slices of different lengths give the error `BatchError`.
- No change to the other functions or their results.
- Python: the package `pyrmathfluidchannel` 0.1.2 has the new pages. No change to its functions or their results.
- Rust: add rectangular and broad-crested weir batch discharge, typed length errors, and the scalar kernel name. Batch lanes preserve scalar bits and errors.
- Rust: add NEON kernels for ARM64 behind the `simd` feature. Results keep the bits of the scalar kernels.

## 0.1.1 (2026-12-08)

The Rust crate `ricemath-fluid-channel` 0.1.1 has the same functions as 0.1.0. The Python package and the JavaScript package use this version number.

- Python: the package `pyrmathfluidchannel` is on PyPI (2026-12-11). It has a native module and type hints for the functions of the crate.
- JavaScript and TypeScript: the package `@ricemath/fluid-channel` is on npm (2026-12-10). It has a README and TypeScript types.
- The C library, the Perl, MATLAB and Octave support and the Excel add-in are in this repository. They are in no package registry. Build them from a checkout.
- Go is in this repository. `go get` does not work yet. Build from a checkout, as `docs/go.md` shows.

## 0.1.0 (2026-12-08)

The first release of the Rust crate `ricemath-fluid-channel`.

- Sections: rectangle, symmetric trapezoid, triangle and part-full circle (`Section`), with `flow_area`, `wetted_perimeter`, `top_width`, `hydraulic_radius` and `centroid_depth`.
- Critical flow: `froude_number` and `critical_depth`.
- Uniform flow: `manning_discharge`, `chezy_discharge`, `critical_slope`, `normal_depth`, `chezy_normal_depth`, `manning_roughness`, `chezy_coefficient` and `mean_boundary_shear_stress`.
- Energy and hydraulic jump: `specific_energy`, `alternate_depth`, `minimum_specific_energy`, `energy_discharge`, `max_discharge_at_energy`, `specific_force`, `sequent_depth` and `jump_head_loss`.
- Gradually varied flow: `friction_slope`, `gvf_slope`, `direct_step_length`, `profile_class`, `standard_step_depth` and `standard_step_profile`.
- Weirs: rectangular, V-notch, broad-crested and trapezoidal discharge, and the head of each. You give the weir coefficient.
- Culverts under outlet control with a full barrel: `culvert_full_flow_loss`, `culvert_outlet_control_headwater`, `culvert_full_flow_discharge` and `culvert_outlet_control_discharge`. There are no inlet-control equations and no coefficient tables.
- The functions work in `f32` and `f64`. The crate runs without the standard library (`no_std`), allocates no memory, uses no `unsafe` code and has `libm` as its only dependency.
- Roughness and weir coefficients are inputs. The crate has no table of values.
