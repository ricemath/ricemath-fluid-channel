# ricemath-fluid-channel

This crate calculates open-channel hydraulics in Rust: discharge (m³/s), depth (m) and water surface profiles.
It is for engineers and scientists who design or check channels, weirs and culverts.
It uses the Manning, Chezy, Froude and Belanger relations, and the direct step and standard step methods.
It contains pure mechanics only: you supply the roughness and weir coefficients.
It contains no design-code factors and no coefficient tables.

- `no_std`: the crate works without the standard library.
- No allocation: the crate allocates no memory.
- No unsafe code.
- Every function works with `f32` and `f64`.
- Same bits on every platform: all transcendental math goes through `libm`.
- One dependency: `libm`.

## Install

```sh
cargo add ricemath-fluid-channel
```

Or add this line under `[dependencies]` in your Cargo.toml:

```toml
ricemath-fluid-channel = "0.1"
```

For `no_std`, set `default-features = false` on the dependency. This disables the `std` feature.

## Example

This example calculates the uniform discharge with Manning's equation.
Then it recovers the normal depth from that discharge.
A copy of the example runs as a test in [tests/doc_examples.rs](tests/doc_examples.rs).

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

## What you can calculate

- [Channel area, wetted perimeter and hydraulic radius](docs/guide/channel-section-geometry.md) for rectangles, symmetric trapezoids, triangles and part-full circles.
- [Froude number and critical depth](docs/guide/froude-number-and-critical-depth.md).
- [Manning and Chezy discharge and normal depth](docs/guide/manning-chezy-discharge-and-normal-depth.md).
- [Specific energy and alternate depth](docs/guide/specific-energy-and-alternate-depth.md).
- [Hydraulic jump sequent depth and head loss](docs/guide/hydraulic-jump-sequent-depth-and-head-loss.md), with the momentum function and the rectangular Belanger relation.
- [Gradually varied flow with direct and standard steps](docs/guide/gradually-varied-flow-direct-and-standard-step.md).
- [Rectangular, V-notch and broad-crested weir flow](docs/guide/weir-discharge-and-head.md), with a discharge coefficient that you supply.
- [Full-barrel culvert outlet-control headwater](docs/guide/culvert-outlet-control-headwater.md).

The [guide index and function map](docs/guide/index.md) helps you choose a calculation.

## Functions

The table below lists every calculation that [src/lib.rs](src/lib.rs) exports.
Scalar calculations return `Result<T, Error>`.
`profile_class` returns `Result<gvf::Profile, Error>`.
`standard_step_profile` writes the depths into a slice that you supply, and returns `Result<(), Error>`.

The units in the table are SI examples. The crate accepts any consistent system of units.

- `section` gives the dimensions in m. Side slopes are horizontal/vertical.
- `y` is the depth above the invert (m). `Q` is the discharge (m³/s). `g` is the acceleration (m/s²).
- Manning calls use the roughness `n` and the unit factor `k`: 1 in SI, 1.486 in US customary units.
  See the convention in [src/uniform.rs](src/uniform.rs).
- `C` is the Chezy coefficient (m½/s in SI).
- `cd`, entrance-loss coefficients and slopes are dimensionless. Angles are in radians.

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

The crate root also exports `Section`, `Barrel`, `Culvert`, `Float`, `Error`, `VERSION`,
`MANNING_MAX_DISCHARGE_DEPTH_RATIO` and `CHEZY_MAX_DISCHARGE_DEPTH_RATIO`.
The two ratios mark the maximum discharge of a circular section.

## Errors and number types

Input rules:

- All numeric inputs must be finite.
- Section widths and diameters must be positive.
- Trapezoid side slopes can be zero. Triangle side slopes must be positive.
- Depth must be positive. Depth must not be more than the diameter of a circle.
- Gravity, roughness, Chezy coefficients, Manning unit factors and weir discharge coefficients must be positive.
- Weir head and culvert discharge can be zero.
- V-notch angles must be between zero and π.
- Uniform discharge calls accept a zero bed slope. Normal-depth calls need a positive slope and a positive discharge.
- Energy, momentum, Froude, friction-slope and GVF-slope calls accept a zero discharge.
- Critical, alternate, sequent, jump-loss and step calculations need a positive discharge.
- GVF bed slopes and culvert bed slopes can be negative.
- Direct steps need at least one step.

The [specs](spec/) and the rustdoc of each function give the argument order and the full domains.

The `Error` type is non-exhaustive. It implements `Display` and `core::error::Error`. It has these variants:

- `InvalidInput { name, reason }`: a value is not finite, or an argument is outside its physical domain.
  The checks run before the calculation, in the documented order. The error names the first argument that fails.
- `OutOfRange { name, reason }`: the inputs are valid, but they are outside the range of the method.
  An example is a standard step in the wrong direction for its critical-flow branch.
- `NoValue { reason }`: there is no finite result. Examples are overflow, a circular discharge that cannot occur,
  no alternate, sequent or standard-step root, and a zero GVF or direct-step denominator.
- `NoConvergence { reason }`: an inverse solver gets to its iteration limit.

The functions are generic over the sealed `Float` trait. `Float` is implemented for `f32` and `f64`.
Select the type with a suffix, for example `3.0_f32`. Use the same type for all inputs of a call.
The crate allocates no memory. All transcendental math goes through `libm`.

## Accuracy and validation

- [The validation report](docs/validation-report.json) records 27 functions with 2,342 rows for each type.
  Of these rows, 665 are error rows for `f64` and 666 for `f32`.
- Route O compares the values with mpmath at 100 digits. Route S checks the oracle independently.
  [PLAN.md](PLAN.md) describes the two routes.
- Route X records 998 `f64` and 954 `f32` comparisons with numpy/scipy float64 textbook forms.
  Some functions have no X rows.
- Route P checks properties such as scaling, monotonicity, balances and inverse round trips. See [tests/](tests/).
- The `worst` values of the report measure the error in units of `epsilon * scale`.
  The fixtures give the bound of each row. The values are not percentages and not ULP counts.
- These checks show agreement on the fixture rows only. They do not show accuracy for all inputs.
  They do not show agreement with measured data or with an independent hydraulics package.

## Other languages

### Python

The repository of this crate also contains a binding for Python: the package `pyrmathfluidchannel` in `python/`.
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over the Rust crate in `capi/`.
It exposes the 40 functions in `f64` and `f32`. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module and a JavaScript wrapper in `wasm/`.
The npm package is `@ricemath/fluid-channel`. Use Node 22 or later. Install it with this command:

```sh
npm install @ricemath/fluid-channel
```

Status: complete, published on npm. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go in `go/` (package `fluidchannel`).
Status: complete, not yet published. Install: `go get ricemath.com/fluid-channel@latest`. Documentation: https://pkg.go.dev/ricemath.com/fluid-channel. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl in `perl/`.
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel in `excel-xll/`.
Status: partial. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave in `matlab/`.
Status: partial. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

[The specs](spec/) record these citations. [PROVENANCE.md](PROVENANCE.md) records their permitted use.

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
