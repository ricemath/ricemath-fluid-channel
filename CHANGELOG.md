# Release notes

This file lists what is new for a user of each release. The newest release is first.

## Unreleased

- Java: measured overloads and `...Propagate` methods for `culvertFullFlowDischarge`, `culvertFullFlowLoss`, `culvertOutletControlDischarge`, `culvertOutletControlHeadwater`, `frictionSlope`, `gvfSlope`, `chezyNormalDepth`, `normalDepth`, `bedloadEb`, `bedloadMpm`, `criticalShearStress`, `shieldsParameter`, `compoundConveyanceDcm` and `compoundConveyanceScm`. New record `MeasuredCulvert`. Plain calls do not change.

- Java: measured overloads and `...Propagate` methods for `compoundFlowArea`, `compoundWettedPerimeter`, `compoundTopWidth`, `compoundHydraulicRadius`, `parabolaArea`, `parabolaWettedPerimeter`, `parabolaTopWidth`, `parabolaHydraulicRadius`, `standardStepDepth`, `chezyCoefficient`, `chezyDischarge`, `criticalSlope`, `manningDischarge`, `manningRoughness` and `meanBoundaryShearStress`. New record `MeasuredReach`. `sequentDepth` has no C propagate entry point yet. A test fails when an in-scope function of `docs/uncertainty-scope.md` has no `...Propagate` method. Plain calls do not change.

- Ada: measured overloads of `Flow_Area`, `Wetted_Perimeter` and `Top_Width` (rectangle, trapezoid, triangle) with standard deviation, gradient and `near_limit` notes. Plain calls do not change.
- Fortran: the generic names `fc_<name>` also take `fc_measured` inputs (and an optional correlation matrix) and give `fc_measured_out` with standard deviation, gradient and a note read by `fc_note_text`. Plain calls do not change. The replay test reads all 17 columns of the fixture.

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
