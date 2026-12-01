//! The hydraulic jump: the specific force (momentum function), the sequent depth and the
//! energy loss of the jump.
//!
//! Status: planned. Row `HYDRAULIC-JUMP` writes this module and its test file
//! `tests/jump.rs`, and sets `status: implemented` in `spec/jump.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn specific_force<T: Float>(section: Section<T>, depth: T, discharge: T, g: T) -> Result<T, Error>
//! pub fn sequent_depth<T: Float>(section: Section<T>, depth: T, discharge: T, g: T) -> Result<T, Error>
//! pub fn jump_head_loss<T: Float>(section: Section<T>, depth: T, discharge: T, g: T) -> Result<T, Error>
//! ```
//!
//! `M(y) = Q^2 / (g A) + A ybar` (ybar: `crate::section::centroid_depth`; `A ybar` is the
//! field `first_moment` of `crate::section::Geometry`). `M` falls to its least value at the
//! critical depth `yc`, then rises. A jump keeps `M`: the sequent depth of `depth` is the
//! other depth with the same `M`. A circle has no sequent depth when `M(D)` is below
//! `M(depth)`: `Error::NoValue`. The loss is `E(lower) - E(upper) >= 0` of the two depths,
//! with `E(y) = y + V^2 / (2 g)`, `V = Q / A`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names; the column `variant` names the section (`common::section::<T>(variant)`); `a1`..
//! are the arguments after `section`. Rows within 1e-4 of the critical depth are not in the
//! fixtures.
//!
//! `specific_force`: `let geo = crate::section::geometry(section, depth)?;` then
//! `crate::error::check_non_negative("discharge", discharge)`,
//! `crate::error::check_positive("g", g)`; then
//! `crate::error::value(discharge / geo.area * discharge / g + geo.first_moment)`.
//!
//! `sequent_depth`, in this order:
//!
//! 1. The checks as `specific_force`, but `check_positive("discharge", discharge)`.
//! 2. Rectangle: `let v = discharge / geo.area; let f2 = v * v / (g * depth);` and
//!    `depth * (T::from_f64(4.0) * f2) / ((T::ONE + T::from_f64(8.0) * f2).sqrt() + T::ONE)`
//!    (the Belanger form `y (sqrt(1 + 8 F^2) - 1) / 2` without its cancellation at a small
//!    `F`; a fixture row checks this).
//! 3. Other sections: `let m1 = <M at depth>;` `let yc =
//!    crate::critical::critical_depth(section, discharge, g)?;` a closure `m(y)` as in
//!    `specific_force`; `depth > yc`: `crate::solve::solve_monotone(m, yc * T::HALF, yc,
//!    Grow::Down, m1)`; else open sections `solve_monotone(m, yc, yc * T::TWO, Grow::Up, m1)`,
//!    circle of diameter `d`: `m(d)? < m1` is `Error::NoValue`, else
//!    `solve_monotone(m, yc, d, Grow::No, m1)`.
//! 4. The result goes through `crate::error::value`.
//!
//! `jump_head_loss`: `let y2 = sequent_depth(section, depth, discharge, g)?;` `lo` and `hi`
//! the smaller and the larger of `depth` and `y2`. Rectangle: `let d = hi - lo;`
//! `value(d * d * d / (T::from_f64(4.0) * lo * hi))`. Other sections: `(E(lo) - E(hi)).abs()`
//! with `E` as above, through `value`.

use crate::critical::critical_depth;
use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::section::{Section, geometry};
use crate::solve::{Grow, solve_monotone};

/// Specific force `M = Q^2 / (g A) + A ybar`, where `ybar` is the centroid depth
/// below the surface. Use consistent units; `M` has units of length cubed.
///
/// Checks section dimensions, positive depth (at most the circular diameter),
/// finite nonnegative discharge, and finite positive `g`, in that order.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid inputs and [`Error::NoValue`]
/// when the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::section::Section;
/// let s = Section::Rectangular { width: 2.0_f64 };
/// let m = ricemath_fluid_channel::jump::specific_force(s, 1.0, 0.0, 10.0).unwrap();
/// assert!((m - 1.0).abs() < 1e-15);
/// ```
pub fn specific_force<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    g: T,
) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    check_non_negative("discharge", discharge)?;
    check_positive("g", g)?;
    value(discharge / geo.area * discharge / g + geo.first_moment)
}

/// The other depth with equal specific force `M(y2) = M(depth)`.
/// The rectangle uses `4 F^2 y / (sqrt(1 + 8 F^2) + 1)`; other sections use
/// the bracketing solver. Use consistent units; the result is a length.
///
/// Checks section dimensions, positive depth (at most the circular diameter),
/// finite positive discharge, and finite positive `g`, in that order.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid inputs, [`Error::NoValue`] if
/// no conjugate depth fits in a circle or the result is not finite, and
/// [`Error::NoConvergence`] if the solver reaches its step limit.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::section::Section;
/// let s = Section::Rectangular { width: 1.0_f64 };
/// let y = ricemath_fluid_channel::jump::sequent_depth(s, 1.0, 2.0, 1.0).unwrap();
/// assert!((y - (33.0_f64.sqrt() - 1.0) / 2.0).abs() < 1e-14);
/// ```
pub fn sequent_depth<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    g: T,
) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    check_positive("discharge", discharge)?;
    check_positive("g", g)?;
    let y2 = if let Section::Rectangular { .. } = section {
        let v = discharge / geo.area;
        let f2 = v * v / (g * depth);
        depth * (T::from_f64(4.0) * f2) / ((T::ONE + T::from_f64(8.0) * f2).sqrt() + T::ONE)
    } else {
        let m1 = specific_force(section, depth, discharge, g)?;
        let yc = critical_depth(section, discharge, g)?;
        let m = |y| specific_force(section, y, discharge, g);
        if depth > yc {
            solve_monotone(m, yc * T::HALF, yc, Grow::Down, m1)?
        } else if let Section::Circular { diameter } = section {
            if m(diameter)? < m1 {
                return Err(Error::NoValue {
                    reason: "the sequent depth exceeds the circular diameter",
                });
            }
            solve_monotone(m, yc, diameter, Grow::No, m1)?
        } else {
            solve_monotone(m, yc, yc * T::TWO, Grow::Up, m1)?
        }
    };
    value(y2)
}

/// Jump energy loss `|E(lower) - E(upper)|`, with `E = y + (Q / A)^2 / (2 g)`.
/// The rectangle uses `(upper - lower)^3 / (4 lower upper)`.
/// Use consistent units; the result is a nonnegative length.
///
/// Checks section dimensions, positive depth (at most the circular diameter),
/// finite positive discharge, and finite positive `g`, in that order.
///
/// # Errors
///
/// Returns the errors of [`sequent_depth`], or [`Error::NoValue`] when the
/// computed loss is not finite.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::section::Section;
/// let s = Section::Rectangular { width: 1.0_f64 };
/// let h = ricemath_fluid_channel::jump::jump_head_loss(s, 1.0, 1.0, 1.0).unwrap();
/// assert!(h.abs() < 1e-15); // Critical flow has zero loss.
/// ```
pub fn jump_head_loss<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    g: T,
) -> Result<T, Error> {
    let y2 = sequent_depth(section, depth, discharge, g)?;
    let lo = depth.min(y2);
    let hi = depth.max(y2);
    if let Section::Rectangular { .. } = section {
        let d = hi - lo;
        value(d * d * d / (T::from_f64(4.0) * lo * hi))
    } else {
        let energy = |y| -> Result<T, Error> {
            let geo = geometry(section, y)?;
            let v = discharge / geo.area;
            Ok(y + v * v / (T::TWO * g))
        };
        value((energy(lo)? - energy(hi)?).abs())
    }
}
