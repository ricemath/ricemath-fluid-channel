//! The standard step method: the depth at a station a distance `dx` from a station of known
//! depth (one step of a water surface profile).
//!
//! Row `STANDARD-STEP`. Spec: `spec/step.yaml`. Tests: `tests/step.rs`.
//!
//! Signature (the spec file holds the formula, input rules, citations and routes):
//!
//! ```text
//! pub fn standard_step_depth<T: Float>(section: Section<T>, discharge: T, n: T, slope: T, k: T, g: T, depth: T, dx: T) -> Result<T, Error>
//! ```
//!
//! The energy equation between station 1 (depth `depth`) and station 2 at the distance `dx`
//! upstream (`dx > 0`) or downstream (`dx < 0`), with the bed `S0 dx` higher upstream and the
//! mean friction slope: `E2 - dx Sf2 / 2 = E1 + dx Sf1 / 2 - S0 dx`, `E` the specific energy,
//! `Sf` the Manning friction slope. A subcritical depth (above the critical depth `yc`) is
//! stepped upstream (`dx > 0`), a supercritical depth downstream (`dx < 0`); the other
//! direction is `Error::OutOfRange { name: "dx", .. }`. The result is the root on the same
//! side of `yc`; when there is none (the profile reaches the critical depth within `dx`), the
//! result is `Error::NoValue`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `standard_step_depth`; the column `variant` names the section
//! (`common::section::<T>(variant)`); `a1`..`a7` are `discharge, n, slope, k, g, depth, dx`.
//! Rows within 1e-4 of the critical depth or of the end of the branch are not in the
//! fixtures.
//!
//! In this order:
//!
//! 1. `crate::section::check_section(section)?`; `check_positive` of `discharge`, `n`;
//!    `check_finite("slope")`; `check_positive` of `k`, `g`; `crate::section::geometry(section,
//!    depth)?` (it checks `depth`); `check_finite("dx")` and `dx == 0` is
//!    `Error::InvalidInput { name: "dx", .. }`.
//! 2. `let yc = crate::critical::critical_depth(section, discharge, g)?;` `let sub = depth >
//!    yc;` `sub != (dx > 0)` is `Error::OutOfRange { name: "dx", .. }`.
//! 3. `E(y) = y + v * v / (g + g)` (`v = Q / A`); `Sf(y) = u * u` with `c = (A / P).cbrt()`,
//!    `u = n * Q / (k * A * (c * c))`; `let rhs = E(depth) + dx * Sf(depth) * T::HALF - slope *
//!    dx;` the closure `f(y) = E(y) - dx * Sf(y) * T::HALF`. `f(yc) > rhs` is `Error::NoValue`.
//! 4. Supercritical: `crate::solve::solve_monotone(f, yc * T::HALF, yc, Grow::Down, rhs)`.
//!    Subcritical, open sections: `solve_monotone(f, yc, yc * T::TWO, Grow::Up, rhs)`; circle
//!    of diameter `d`: `f(d)? < rhs` is `Error::NoValue`, else `solve_monotone(f, yc, d,
//!    Grow::No, rhs)`.
//! 5. The result goes through `crate::error::value`.

use crate::critical::critical_depth;
use crate::error::{Error, check_finite, check_positive, value};
use crate::float::Float;
use crate::section::{Section, check_section, geometry};
use crate::solve::{Grow, solve_monotone};

/// The depth one standard step from `depth`, solving
/// `E2 - dx Sf2 / 2 = E1 + dx Sf1 / 2 - slope dx` on the same critical-flow branch.
/// Here `E = y + (Q / A)^2 / (2 g)` and `Sf = (n Q / (k A R^(2/3)))^2`.
///
/// Use one consistent unit system; `k` is Manning's unit factor and `g` is gravitational
/// acceleration. Positive `dx` measures upstream, negative `dx` downstream.
/// The section is checked first, then positive finite `discharge` and `n`, finite `slope`,
/// positive finite `k` and `g`, the section's depth domain, and finite nonzero `dx`.
/// Subcritical flow requires positive `dx`; supercritical flow requires negative `dx`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain; [`Error::OutOfRange`] naming
/// `dx` for the wrong direction; [`Error::NoValue`] for no root on the branch or a result
/// outside the finite range of the type; [`Error::NoConvergence`] for a solver step limit.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::section::Section;
/// let section = Section::Rectangular { width: 3.0_f64 };
/// let depth = ricemath_fluid_channel::step::standard_step_depth(
///     section, 1.0, 0.013, 0.001, 1.0, 9.80665, 1.0, 10.0,
/// ).unwrap();
/// assert!(depth > 0.98 && depth < 1.0);
/// ```
pub fn standard_step_depth<T: Float>(
    section: Section<T>,
    discharge: T,
    n: T,
    slope: T,
    k: T,
    g: T,
    depth: T,
    dx: T,
) -> Result<T, Error> {
    check_section(section)?;
    check_positive("discharge", discharge)?;
    check_positive("n", n)?;
    check_finite("slope", slope)?;
    check_positive("k", k)?;
    check_positive("g", g)?;
    geometry(section, depth)?;
    check_finite("dx", dx)?;
    if dx == T::ZERO {
        return Err(Error::InvalidInput {
            name: "dx",
            reason: "must not be zero",
        });
    }
    let yc = critical_depth(section, discharge, g)?;
    let sub = depth > yc;
    if sub != (dx > T::ZERO) {
        return Err(Error::OutOfRange {
            name: "dx",
            reason: "must be positive for subcritical flow and negative for supercritical flow",
        });
    }
    let energy_and_friction = |y: T| -> Result<(T, T), Error> {
        let geo = geometry(section, y)?;
        let v = discharge / geo.area;
        let c = (geo.area / geo.perimeter).cbrt();
        let u = n * discharge / (k * geo.area * (c * c));
        Ok((y + v * v / (g + g), u * u))
    };
    let (e, sf) = energy_and_friction(depth)?;
    let rhs = e + dx * sf * T::HALF - slope * dx;
    let f = |y: T| -> Result<T, Error> {
        let (e, sf) = energy_and_friction(y)?;
        Ok(e - dx * sf * T::HALF)
    };
    if f(yc)? > rhs {
        return Err(Error::NoValue {
            reason: "there is no root on the given critical-flow branch",
        });
    }
    let result = if sub {
        if let Section::Circular { diameter } = section {
            if f(diameter)? < rhs {
                return Err(Error::NoValue {
                    reason: "the root would exceed the circular section diameter",
                });
            }
            solve_monotone(f, yc, diameter, Grow::No, rhs)?
        } else {
            solve_monotone(f, yc, yc * T::TWO, Grow::Up, rhs)?
        }
    } else {
        solve_monotone(f, yc * T::HALF, yc, Grow::Down, rhs)?
    };
    value(result)
}
