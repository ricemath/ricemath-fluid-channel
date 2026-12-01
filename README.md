# ricemath-fluid-channel

Open-channel hydraulics in Rust for `f32` and `f64`: the geometry of rectangular, trapezoidal,
triangular and circular sections, the Froude number and the critical depth, uniform flow and the
normal depth (Manning, Chezy), specific energy and alternate depths, the hydraulic jump (specific
force, sequent depth, energy loss), gradually varied flow (friction slope, profile slope, direct
step, standard step), weirs with a coefficient of the caller, and culverts under outlet control.
`no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the section geometry, the Froude number and the critical
depth, the private bracketing solver, the oracle fixtures of every planned function and the gate.
The SkyBuild factory writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the
crate has `publish = false`.

Every function is checked against an mpmath oracle at 100 digits (two independent calculations that
must agree), against numpy and scipy in float64, and by properties (the critical depth balances
`Q^2 T = g A^3`, a circle at `y` and at `D - y` fills the circle, inverse functions round-trip). The
crate is pure mechanics: it holds no design-code factor and no coefficient table; roughness and weir
coefficients are inputs.

```rust
use ricemath_fluid_channel::{Section, critical_depth, flow_area};

let s = Section::Trapezoidal { bottom_width: 2.0_f64, side_slope: 1.5 };
let a = flow_area(s, 1.0).unwrap(); // 3.5
let yc = critical_depth(Section::Circular { diameter: 1.2_f64 }, 0.5, 9.80665).unwrap();
```

The crate is unit-neutral: give the inputs of one call in one consistent set of units (for example
SI: m, m^2, m^3/s, m/s^2). The gravitational acceleration `g` and the unit factor `k` of Manning's
equation (1 for SI, 1.486 for US customary units) are inputs. The Froude number, slopes, roughness
and discharge coefficients have no unit; angles are in radians.

## Functions

The release row fills this table (function, what it gives, input rules, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
