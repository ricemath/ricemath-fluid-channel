# ricemath-fluid-channel

Open-channel hydraulics in Rust for engineers and scientists: compute discharge (m³/s), depth (m), and water surface steps with Manning, Chezy, Froude, Belanger, and the direct and standard step methods.

## What you can compute

- [Compute channel area, wetted perimeter, and hydraulic radius](docs/guide/channel-section-geometry.md) for rectangles, symmetric trapezoids, triangles, and part-full circles.
- [Compute Froude number and critical depth](docs/guide/froude-number-and-critical-depth.md).
- [Compute Manning and Chezy discharge and normal depth](docs/guide/manning-chezy-discharge-and-normal-depth.md).
- [Compute specific energy and alternate depth](docs/guide/specific-energy-and-alternate-depth.md).
- [Compute hydraulic jump sequent depth and head loss](docs/guide/hydraulic-jump-sequent-depth-and-head-loss.md) using the momentum function and the rectangular Belanger relation.
- [Compute gradually varied flow with direct and standard steps](docs/guide/gradually-varied-flow-direct-and-standard-step.md).
- [Compute rectangular, V-notch, and broad-crested weir flow](docs/guide/weir-discharge-and-head.md) with a caller-supplied discharge coefficient.
- [Compute full-barrel culvert outlet-control headwater](docs/guide/culvert-outlet-control-headwater.md).

Browse the [how-to guide index and function map](docs/guide/index.md) to choose a calculation.
The crate implements pure mechanics. Roughness and weir coefficients are caller inputs;
it provides no design-code factors or coefficient tables.

## Install and compute Manning discharge

Version 0.1.0 is ready for the owner but has not been published to crates.io; `publish = false`
remains set. For a local checkout, add this line under `[dependencies]`, adjusting the path:

```toml
ricemath-fluid-channel = { path = "../ricemath-fluid-channel" }
```

Compute uniform discharge and recover its normal depth using Manning's equation.
This example uses the public crate root and runs in [tests/doc_examples.rs](tests/doc_examples.rs).

```rust
use ricemath_fluid_channel::{Error, Section, manning_discharge, normal_depth};

// SI inputs: width and depth in m; slope is rise/run; k = 1.
let section = Section::Rectangular { width: 3.0_f64 };
let depth = 1.0;
let discharge = manning_discharge(section, depth, 0.03, 0.001, 1.0)?;
let recovered = normal_depth(section, discharge, 0.03, 0.001, 1.0)?;
assert!(discharge > 0.0); // Discharge is in m^3/s.
assert!((recovered - depth).abs() < 1e-12);
Ok::<(), Error>(())
```

## Find a function

Every calculation re-exported by [src/lib.rs](src/lib.rs) is listed below.
Scalar calculations return `Result<T, Error>`; `profile_class` returns `Result<gvf::Profile, Error>`,
and `standard_step_profile` writes a caller-provided depth slice and returns `Result<(), Error>`.
Units shown are SI examples; the crate accepts any
consistent unit system. `section` supplies dimensions in m and side slopes as horizontal/vertical;
`y` is depth above the invert (m), `Q` is discharge (m³/s), and `g` is acceleration (m/s²).
For Manning calls, supply roughness `n` and unit factor `k` (1 in SI, 1.486 in US customary units)
using the convention of [src/uniform.rs](src/uniform.rs). `C` is the Chezy coefficient
(m½/s in SI); `cd`, entrance-loss coefficients, and slopes are dimensionless. Angles are in radians.

| Function | Returns (SI units) | Main inputs (SI units) | Note |
|---|---|---|---|
| `flow_area` | Flow area (m²) | section, y (m) | Wetted cross-sectional area. |
| `wetted_perimeter` | Wetted perimeter (m) | section, y (m) | Excludes the free surface. |
| `top_width` | Free-surface width (m) | section, y (m) | Zero at a full circular section. |
| `hydraulic_radius` | Hydraulic radius (m) | section, y (m) | Area divided by wetted perimeter. |
| `centroid_depth` | Centroid depth (m) | section, y (m) | Measured below the free surface. |
| `froude_number` | Froude number (dimensionless) | section, y (m), Q (m³/s), g (m/s²) | Uses hydraulic depth, area/top width. |
| `critical_depth` | Critical depth (m) | section, Q (m³/s), g (m/s²) | Solves the critical-flow balance. |
| `manning_discharge` | Uniform discharge (m³/s) | section, y (m), n, slope, k | Manning equation. |
| `chezy_discharge` | Uniform discharge (m³/s) | section, y (m), C (m½/s), slope | Chezy equation. |
| `critical_slope` | Critical bed slope (dimensionless) | section, Q (m³/s), n, k, g (m/s²) | Manning friction slope at critical depth. |
| `manning_roughness` | Manning roughness n | section, y (m), Q (m³/s), slope, k | Inverts Manning discharge for positive discharge and slope. |
| `chezy_coefficient` | Chezy coefficient (m½/s) | section, y (m), Q (m³/s), slope | Inverts Chezy discharge for positive discharge and slope. |
| `mean_boundary_shear_stress` | Mean shear stress (Pa) | section, y (m), slope, density (kg/m³), g (m/s²) | Mean over the wetted perimeter. |
| `normal_depth` | Normal depth (m) | section, Q (m³/s), n, slope, k | Manning inverse; smaller root for a circle. |
| `chezy_normal_depth` | Normal depth (m) | section, Q (m³/s), C (m½/s), slope | Chezy inverse; smaller root for a circle. |
| `specific_energy` | Specific energy head (m) | section, y (m), Q (m³/s), g (m/s²) | Depth plus velocity head. |
| `alternate_depth` | Alternate depth (m) | section, y (m), Q (m³/s), g (m/s²) | Other depth with equal specific energy. |
| `minimum_specific_energy` | Minimum specific energy head (m) | section, Q (m³/s), g (m/s²) | Specific energy at critical flow. |
| `energy_discharge` | Discharge (m³/s) | section, y (m), specific energy (m), g (m/s²) | Energy must be at least the depth. |
| `max_discharge_at_energy` | Maximum discharge (m³/s) | section, specific energy (m), g (m/s²) | Critical discharge at the given energy. |
| `specific_force` | Momentum function (m³) | section, y (m), Q (m³/s), g (m/s²) | Specific force, not force in newtons. |
| `sequent_depth` | Sequent/conjugate depth (m) | section, y (m), Q (m³/s), g (m/s²) | Equal momentum; Belanger form for rectangles. |
| `jump_head_loss` | Hydraulic jump head loss (m) | section, y (m), Q (m³/s), g (m/s²) | Energy difference between conjugate depths. |
| `friction_slope` | Friction slope (dimensionless) | section, y (m), Q (m³/s), n, k | Manning friction relation. |
| `gvf_slope` | Depth gradient dy/dx (dimensionless) | section, y (m), Q (m³/s), n, bed slope, k, g (m/s²) | x increases along the flow. |
| `profile_class` | GVF profile class (`gvf::Profile`) | section, y (m), Q (m³/s), n, bed slope, k, g (m/s²) | Classifies depth relative to critical and normal depths; zone boundaries return an error. |
| `direct_step_length` | Signed distance (m) | section, Q (m³/s), n, bed slope, k, g (m/s²), depths (m), steps (count) | Discrete sum; positive downstream. |
| `standard_step_depth` | Next station depth (m) | section, Q (m³/s), n, bed slope, k, g (m/s²), y and dx (m) | dx positive upstream for subcritical flow; negative downstream for supercritical flow. |
| `standard_step_profile` | Depths in caller-provided slice (m) | section, step::Reach, initial depth (m), stations (m), output slice | Repeated standard steps; stations follow the standard-step sign convention. |
| `rectangular_weir_discharge` | Discharge (m³/s) | width and head (m), cd, g (m/s²) | Sharp-crested rectangular weir. |
| `v_notch_weir_discharge` | Discharge (m³/s) | full notch angle (rad), head (m), cd, g (m/s²) | Sharp-crested triangular weir. |
| `broad_crested_weir_discharge` | Discharge (m³/s) | width and head (m), cd, g (m/s²) | Critical flow over a broad crest. |
| `rectangular_weir_head` | Head over crest (m) | width (m), Q (m³/s), cd, g (m/s²) | Inverse sharp-crested rectangular relation. |
| `trapezoidal_weir_discharge` | Discharge (m³/s) | bottom width (m), side slope, head (m), cd, g (m/s²) | Sharp-crested trapezoidal weir; side slope is horizontal/vertical. |
| `trapezoidal_weir_head` | Head over crest (m) | bottom width (m), side slope, Q (m³/s), cd, g (m/s²) | Inverse sharp-crested trapezoidal relation. |
| `v_notch_weir_head` | Head above notch vertex (m) | full notch angle (rad), Q (m³/s), cd, g (m/s²) | Inverse sharp-crested triangular relation. |
| `culvert_full_flow_loss` | Total head loss (m) | Culvert dimensions and length (m), n, entrance loss, Q (m³/s), k, g (m/s²) | Full circle or box; includes entrance, friction, and exit. |
| `culvert_outlet_control_headwater` | Headwater above inlet invert (m) | Culvert, Q (m³/s), k, g (m/s²), outlet depth (m), bed slope | Full barrel; headwater may be negative. |
| `culvert_full_flow_discharge` | Discharge (m³/s) | Culvert, total head loss (m), k, g (m/s²) | Inverts the full-barrel head-loss relation. |
| `culvert_outlet_control_discharge` | Discharge (m³/s) | Culvert, headwater (m), k, g (m/s²), outlet depth (m), bed slope | Inverts outlet-control headwater for a full barrel. |

`Section`, `Barrel`, `Culvert`, `Float`, and `Error` are also available at the root,
along with `VERSION`, `MANNING_MAX_DISCHARGE_DEPTH_RATIO`, and
`CHEZY_MAX_DISCHARGE_DEPTH_RATIO`. The ratios mark the circular discharge maxima.

## Handle errors and choose input types

All numeric inputs must be finite. Section widths and diameters must be positive;
trapezoid side slopes may be zero, while triangle side slopes must be positive.
Depth must be positive and cannot exceed a circle's diameter. Gravity, roughness,
Chezy coefficients, Manning unit factors, and weir discharge coefficients must be positive.
Weir head and culvert discharge may be zero; V-notch angles must be between zero and π.
Uniform discharge calls allow zero bed slope; normal-depth calls require positive slope and discharge.
Energy, momentum, Froude, friction-slope, and GVF-slope calls accept zero discharge;
critical, alternate, sequent, jump-loss, and step calculations require positive discharge.
GVF bed slopes and culvert bed slopes may be negative. Direct steps require at least one step.
See [spec/](spec/) and each function's rustdoc for argument order and complete domains.

The non-exhaustive `Error` type implements `Display` and `core::error::Error`:

- `InvalidInput { name, reason }`: a nonfinite value or an argument outside its physical domain.
  Checks run before computation, in the documented order; the first failing argument is named.
- `OutOfRange { name, reason }`: valid inputs outside the method's range, such as a standard
  step in the wrong direction for its critical-flow branch.
- `NoValue { reason }`: no finite result, including overflow, an unattainable circular discharge,
  no alternate/sequent/standard-step root, or a zero GVF/direct-step denominator.
- `NoConvergence { reason }`: an inverse solver reaches its iteration limit.

Functions are generic over the sealed `Float` trait, implemented for `f32` and `f64`.
Select the type with a suffix such as `3.0_f32`; use the same type for all inputs in a call.
For `no_std`, add `default-features = false` to the dependency declaration.
The crate allocates nothing and routes transcendental math through `libm`.

## Accuracy and validation

[The validation report](docs/validation-report.json) records 27 functions with 2,342 rows per type: 665 error rows for `f64` and 666 for `f32`.
Route O compares values with mpmath at 100 digits; route S independently checks the oracle, as described in [PLAN.md](PLAN.md).
Route X records 998 `f64` and 954 `f32` comparisons with numpy/scipy float64 textbook forms; some functions have no X rows.
Route P checks properties such as scaling, monotonicity, balances, and inverse round trips; see [tests/](tests/).
Report `worst` values measure error in units of `epsilon * scale`, with per-row bounds from the fixtures; they are neither percentages nor ULP counts.
These checks establish agreement on the fixture rows, not accuracy for all inputs or agreement with measured data or an independent hydraulics package.

## C library

The C library `capi/` exposes the 40 functions listed in [docs/c-api.md](docs/c-api.md) to C with the bits of the Rust result.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
The C library is not published.

A pure Go port of every function is in `go/` (package `fluidchannel`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
A Perl binding through FFI::Platypus is in `perl/`; see [docs/perl.md](docs/perl.md).

- MATLAB/Octave functions: [docs/matlab.md](docs/matlab.md).
- [Excel XLL](docs/excel-xll.md)
## JavaScript and WebAssembly

The module `wasm/` and its JavaScript wrapper `wasm/js/` call the same functions from JavaScript with the bits of the Rust result.
It is not published. Build, use and rules are in [docs/wasm.md](docs/wasm.md).

## Python

The package `pyrmfluidchannel` in `python/` calls the C library through ctypes.
The PyPI package is `pyrmfluidchannel` (platform wheels with the C library inside); setup, API and a
checked example are in [docs/python.md](docs/python.md).

## Citations and licence

[The specs](spec/) record these citations; [PROVENANCE.md](PROVENANCE.md) records their permitted use:

- Textbook geometry, Froude and critical flow, Manning and Chezy relations, energy and momentum
  (Belanger), GVF, step methods, weir relations, and full-barrel energy balance:
  `read: none`, locator `missing`.
- V. T. Chow, *Open-Channel Hydraulics*, McGraw-Hill, 1959: `read: none`, locator `missing`.
- FHWA HDS-5 is named in the culvert citation but was not read: `read: none`, locator `missing`.
  Its inlet-control equations and coefficient tables are outside this release.
- numpy 2.5.5 and scipy 1.18.1 (BSD-3-Clause): `read: none`; the recorded locator is route X
  values only, using numpy float64 textbook forms and scipy `brentq` for roots; source was not read.
  The oracle uses mpmath 1.4.1 (BSD-3-Clause), as recorded in provenance.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml). See [NOTICE](NOTICE)
for the third-party material statement.
