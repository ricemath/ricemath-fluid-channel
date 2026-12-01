//! Specific energy and the alternate depth (the other depth with the same specific energy).
//!
//! Row `SPECIFIC-ENERGY`. Spec: `spec/energy.yaml`. Tests: `tests/energy.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn specific_energy<T: Float>(section: Section<T>, depth: T, discharge: T, g: T) -> Result<T, Error>
//! pub fn alternate_depth<T: Float>(section: Section<T>, depth: T, discharge: T, g: T) -> Result<T, Error>
//! ```
//!
//! `E(y) = y + V^2 / (2 g)` with `V = Q / A`. `E` falls from infinity to its least value at
//! the critical depth `yc`, then rises. The alternate depth of a subcritical depth
//! (`depth > yc`) is the supercritical depth with the same `E`, and the other way round. A
//! circle has no alternate depth when `E(D)` is below `E(depth)`: `Error::NoValue`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names; the column `variant` names the section (`common::section::<T>(variant)`); `a1`..
//! are the arguments after `section`. Rows within 1e-4 of the critical depth are not in the
//! fixtures.
//!
//! `specific_energy`: `let geo = crate::section::geometry(section, depth)?;` then
//! `crate::error::check_non_negative("discharge", discharge)`,
//! `crate::error::check_positive("g", g)`; `let v = discharge / geo.area;`
//! `crate::error::value(depth + v * v / (g + g))`. Do not form `Q * Q`: it overflows in `f32`
//! where the result is finite (a fixture row checks this).
//!
//! `alternate_depth`, in this order:
//!
//! 1. The checks as `specific_energy`, but `check_positive("discharge", discharge)`.
//! 2. `let e1 = <E at depth>;` `let yc = crate::critical::critical_depth(section, discharge,
//!    g)?;` a closure `e(y)` gives `E(y)` as in `specific_energy`.
//! 3. `depth > yc`: `crate::solve::solve_monotone(e, yc * T::HALF, yc, Grow::Down, e1)`.
//! 4. `depth <= yc`, open sections: `solve_monotone(e, yc, yc * T::TWO, Grow::Up, e1)`;
//!    circle of diameter `d`: `e(d)? < e1` is `Error::NoValue`, else
//!    `solve_monotone(e, yc, d, Grow::No, e1)`.
//! 5. The result goes through `crate::error::value`.

use crate::critical::critical_depth;
use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::section::{Section, geometry};
use crate::solve::{Grow, solve_monotone};

/// The specific energy `E = depth + V^2 / (2 g)`, where `V = discharge / area`.
///
/// Use one consistent set of units (for example m, m^3/s and m/s^2); the result has
/// units of length. The checks are section dimensions, depth (finite and positive,
/// at most the diameter for a circle), discharge (finite and non-negative), then
/// `g` (finite and positive). Zero discharge gives the depth exactly.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain; [`Error::NoValue`] if
/// the result is outside the finite range of the type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::section::Section;
/// let s = Section::Rectangular { width: 2.0_f64 };
/// // A = 2 m^2, V = 2 m/s, g = 8 m/s^2: E = 1.25 m exactly.
/// let e = ricemath_fluid_channel::energy::specific_energy(s, 1.0, 4.0, 8.0).unwrap();
/// assert_eq!(e, 1.25);
/// ```
pub fn specific_energy<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    g: T,
) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    check_non_negative("discharge", discharge)?;
    check_positive("g", g)?;
    let v = discharge / geo.area;
    value(depth + v * v / (g + g))
}

/// The other depth satisfying `E(y) = E(depth)`, with `E = y + (Q / A)^2 / (2 g)`.
///
/// The root lies across the critical depth; at the minimum it is the critical depth
/// itself. Use one consistent set of units (for example m, m^3/s and m/s^2); the
/// result has units of length. The checks are section dimensions, depth (finite
/// and positive, at most the diameter for a circle), discharge (finite and
/// positive), then `g` (finite and positive). The method is in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain; [`Error::NoValue`] if
/// a circle has `E(diameter) < E(depth)` or a required value is outside the finite
/// range of the type; [`Error::NoConvergence`] if the solver reaches its step limit.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::section::Section;
/// let s = Section::Rectangular { width: 1.0_f64 };
/// let y = ricemath_fluid_channel::energy::alternate_depth(s, 1.0, 4.0, 8.0).unwrap();
/// // E(1) = 2; the other positive root is (1 + sqrt(5)) / 2.
/// assert!((y - (1.0 + 5.0_f64.sqrt()) / 2.0).abs() < 2e-14);
/// ```
pub fn alternate_depth<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    g: T,
) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    check_positive("discharge", discharge)?;
    check_positive("g", g)?;
    let v = discharge / geo.area;
    let e1 = value(depth + v * v / (g + g))?;
    let yc = critical_depth(section, discharge, g)?;
    let e = |y| specific_energy(section, y, discharge, g);
    let y = if depth > yc {
        solve_monotone(e, yc * T::HALF, yc, Grow::Down, e1)?
    } else if let Section::Circular { diameter } = section {
        if e(diameter)? < e1 {
            return Err(Error::NoValue {
                reason: "the full circle has less energy than the requested depth",
            });
        }
        solve_monotone(e, yc, diameter, Grow::No, e1)?
    } else {
        solve_monotone(e, yc, yc * T::TWO, Grow::Up, e1)?
    };
    value(y)
}
