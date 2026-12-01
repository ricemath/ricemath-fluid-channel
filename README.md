# ricemath-fluid-channel

Open-channel hydraulics in Rust for `f32` and `f64`: the geometry of rectangular, trapezoidal,
triangular and circular sections, the Froude number and the critical depth, uniform flow and the
normal depth (Manning, Chezy), specific energy and alternate depths, the hydraulic jump (specific
force, sequent depth, energy loss), gradually varied flow (friction slope, profile slope, direct
step, standard step), weirs with a coefficient of the caller, and culverts under outlet control.
`no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All release 0.1 functions are implemented and validated. Version 0.1.0 is ready for the owner;
nothing is on crates.io yet. The crate keeps `publish = false`. See the
[release checklist](docs/release-checklist-0.1.md) for the owner's first publish.
Every function is checked against an mpmath oracle at 100 digits (two independent calculations that
must agree), against numpy and scipy in float64, and by properties (the critical depth balances
`Q^2 T = g A^3`, a circle at `y` and at `D - y` fills the circle, inverse functions round-trip). The
crate is pure mechanics: it holds no design-code factor and no coefficient table; roughness and weir
coefficients are inputs.

```rust
use ricemath_fluid_channel::{Section, critical_depth, flow_area, normal_depth};

let s = Section::Trapezoidal { bottom_width: 2.0_f64, side_slope: 1.5 };
let a = flow_area(s, 1.0).unwrap(); // 3.5
// SI: discharge 4 m^3/s, caller roughness n = 0.03, slope = 0.001, k = 1.
let yn = normal_depth(s, 4.0, 0.03, 0.001, 1.0).unwrap();
assert!(yn > 0.0);
let yc = critical_depth(Section::Circular { diameter: 1.2_f64 }, 0.5, 9.80665).unwrap();
```

The crate is unit-neutral: give the inputs of one call in one consistent set of units (for example
SI: m, m^2, m^3/s, m/s^2). The gravitational acceleration `g` and the unit factor `k` of Manning's
equation (1 for SI, 1.486 for US customary units) are inputs. The Froude number, slopes, roughness
and discharge coefficients have no unit; angles are in radians.

## Functions

The summaries and short ranges below come from [`spec/`](spec/). All numeric inputs must be
finite. "Section, depth" means positive width, bottom width and diameter; nonnegative trapezoid
side slope, positive triangle side slope; depth > 0 and at most the circle diameter D.
Unrestricted bed slopes are finite. Unrepresentable results give `NoValue`; see each spec for
full input and error rules. Q is discharge; C is the Chezy coefficient.

Errors are the largest route O errors (`worst`) in [`docs/validation-report.json`](docs/validation-report.json),
in units of `epsilon * scale` from the fixture header, not percentages or ULP counts.
They measure agreement on the fixture rows, not a bound over every possible input.

| Function | What it gives | Stated range (short form) | f64 error | f32 error |
|---|---|---|---:|---:|
| `flow_area` | Flow area | Section, depth | 1.908e+00 | 1.820e+00 |
| `wetted_perimeter` | Wetted perimeter | Section, depth | 9.476e-01 | 7.138e-01 |
| `top_width` | Top width | Section, depth | 9.904e-01 | 4.858e-01 |
| `hydraulic_radius` | Hydraulic radius | Section, depth | 1.717e+00 | 1.636e+00 |
| `centroid_depth` | Centroid depth | Section, depth | 1.328e+01 | 7.424e+00 |
| `froude_number` | Froude number at a depth | Section, depth; Q >= 0; g > 0 | 2.780e+00 | 2.640e+00 |
| `critical_depth` | Critical depth | Section; Q, g > 0 | 1.270e+00 | 1.359e+00 |
| `manning_discharge` | Uniform discharge by Manning | Section, depth; n, k > 0; slope >= 0 | 2.975e+00 | 2.973e+00 |
| `chezy_discharge` | Uniform discharge by Chezy | Section, depth; C > 0; slope >= 0 | 2.812e+00 | 2.822e+00 |
| `critical_slope` | Critical slope | Section; Q, n, k, g > 0 | 1.021e+00 | 8.825e-01 |
| `normal_depth` | Normal depth by Manning (inverse solve) | Section; Q, n, slope, k > 0; circle above maximum Q: NoValue | 1.278e+00 | 1.167e+00 |
| `chezy_normal_depth` | Normal depth by Chezy (inverse solve) | Section; Q, C, slope > 0; circle above maximum Q: NoValue | 5.938e-01 | 6.656e-01 |
| `specific_energy` | Specific energy | Section, depth; Q >= 0; g > 0 | 3.870e+00 | 3.341e+00 |
| `alternate_depth` | Alternate depth | Section, depth; Q, g > 0; circle with E(D) < E(depth): NoValue | 9.588e-01 | 1.238e+00 |
| `specific_force` | Specific force | Section, depth; Q >= 0; g > 0 | 1.127e+01 | 5.734e+00 |
| `sequent_depth` | Sequent depth of a hydraulic jump | Section, depth; Q, g > 0; circle with M(D) < M(depth): NoValue | 1.555e+00 | 1.845e+00 |
| `jump_head_loss` | Energy loss of a hydraulic jump | Section, depth; Q, g > 0; circle with M(D) < M(depth): NoValue | 1.241e+00 | 1.065e+00 |
| `friction_slope` | Friction slope | Section, depth; Q >= 0; n, k > 0 | 3.968e+00 | 5.523e+00 |
| `gvf_slope` | Slope of a gradually varied flow profile | Section, depth; Q >= 0; n, k, g > 0; Fr = 1: NoValue | 1.607e+00 | 2.721e+00 |
| `direct_step_length` | Direct step length of a profile | Section, depths; Q, n, k, g > 0; steps >= 1; S0 = mean Sf: NoValue | 2.340e+00 | 3.067e+00 |
| `standard_step_depth` | Depth one standard step upstream (subcritical) or downstream (supercritical) | Section, depth; Q, n, k, g > 0; dx > 0 subcritical, dx < 0 supercritical; no branch root: NoValue | 7.391e-01 | 7.071e-01 |
| `rectangular_weir_discharge` | Sharp-crested rectangular weir discharge | width, cd, g > 0; head >= 0 | 7.284e-01 | 8.136e-01 |
| `v_notch_weir_discharge` | V-notch weir discharge | cd, g > 0; head >= 0; 0 < angle < pi | 1.376e+00 | 1.170e+00 |
| `broad_crested_weir_discharge` | Broad-crested weir discharge | width, cd, g > 0; head >= 0 | 1.831e+00 | 1.415e+00 |
| `rectangular_weir_head` | Head of a rectangular weir | width, cd, g > 0; Q >= 0 | 9.427e-01 | 9.618e-01 |
| `culvert_full_flow_loss` | Head loss of a full culvert barrel | Barrel dimensions, n, k, g > 0; length, entrance_loss, Q >= 0 | 1.338e+00 | 9.282e-01 |
| `culvert_outlet_control_headwater` | Headwater depth under outlet control | Barrel dimensions, n, k, g > 0; length, entrance_loss, Q, outlet_depth >= 0; full barrel only | 6.690e-01 | 4.704e-01 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
