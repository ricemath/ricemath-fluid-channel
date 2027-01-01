//! The hydraulic jump: the specific force (momentum function), the sequent depth and the
//! energy loss of the jump.
//!
//! Row `HYDRAULIC-JUMP`. Spec: `spec/jump.yaml`. Fixture replay and properties:
//! `tests/jump.rs`.
//!
//! Public signatures (the spec file holds the formula, input rules, citations and routes):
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
/// # Usage
///
/// Use the momentum function to compare possible jump depths; use [`sequent_depth`] for the other root.
/// Use consistent units: depth and section lengths in m, discharge in m^3/s, `g` in m/s^2;
/// the result is in m^3. Section dimensions must satisfy [`Section`] (side slopes horizontal/vertical).
/// All inputs must be finite: `depth > 0`, `discharge >= 0`, `g > 0`.
/// Circular depth must not exceed the diameter. This quantity is not a force in newtons.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid section dimensions, nonfinite inputs, nonpositive
/// depth or `g`, negative discharge, or circular depth above the diameter.
/// [`Error::NoValue`] if the computed momentum function is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::specific_force;
/// use ricemath_fluid_channel::Section;
/// let s = Section::Rectangular { width: 2.0_f64 };
/// let m = specific_force(s, 1.0, 0.0, 10.0).unwrap();
/// assert!((m - 1.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`sequent_depth`]: find the other equal-momentum depth.
/// - [`specific_energy`](crate::specific_energy): evaluate energy rather than momentum.
///
/// Reading aid: [Hydraulic jump](https://en.wikipedia.org/wiki/Hydraulic_jump).
///
/// # References
///
/// Method: `docs/methods/jump.md`, section `specific_force`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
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
/// # Usage
///
/// Use to find the equal-momentum depth paired with a jump depth; the result is a length.
/// Use [`crate::alternate_depth`] for equal energy instead of equal momentum.
/// Use consistent units: depth and section lengths in m, discharge in m^3/s, `g` in m/s^2.
/// Section dimensions must satisfy [`Section`]; side slopes are horizontal/vertical.
/// All inputs must be finite: `depth > 0`, `discharge > 0`, `g > 0`.
/// Circular depth must not exceed the diameter; a paired depth may not fit in the circle.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid section dimensions, nonfinite or nonpositive depth,
/// discharge or `g`, or circular depth above the diameter.
/// [`Error::NoValue`] if no paired depth fits in a circle, a required value is outside the
/// type's range, or the solver cannot bracket a root.
/// [`Error::NoConvergence`] if the bracketing solver reaches its refinement limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::sequent_depth;
/// use ricemath_fluid_channel::Section;
/// let s = Section::Rectangular { width: 1.0_f64 };
/// let y = sequent_depth(s, 1.0, 2.0, 1.0).unwrap();
/// assert!((y - (33.0_f64.sqrt() - 1.0) / 2.0).abs() < 1e-14);
/// ```
///
/// # See also
///
/// - [`specific_force`]: evaluate the conserved momentum function.
/// - [`jump_head_loss`]: compute the energy dissipated by the jump.
/// - [`alternate_depth`](crate::alternate_depth): find an equal-energy depth.
///
/// Reading aid: [Hydraulic jump](https://en.wikipedia.org/wiki/Hydraulic_jump).
///
/// # References
///
/// Method: `docs/methods/jump.md`, section `sequent_depth`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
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
/// # Usage
///
/// Use to compute the energy dissipated between paired jump depths, as a nonnegative length.
/// Use [`sequent_depth`] if only the paired depth is needed; either paired depth may be supplied here.
/// Use consistent units: depth and section lengths in m, discharge in m^3/s, `g` in m/s^2.
/// Section dimensions must satisfy [`Section`]; side slopes are horizontal/vertical.
/// All inputs must be finite: `depth > 0`, `discharge > 0`, `g > 0`.
/// Circular depth must not exceed the diameter. Do not supply an equal-energy alternate depth.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid section dimensions, nonfinite or nonpositive depth,
/// discharge or `g`, or circular depth above the diameter.
/// [`Error::NoValue`] if no sequent depth fits in a circle, a required value is outside the
/// type's range, a root cannot be bracketed, or the computed loss is nonfinite.
/// [`Error::NoConvergence`] if the sequent-depth solver reaches its refinement limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::jump_head_loss;
/// use ricemath_fluid_channel::Section;
/// let s = Section::Rectangular { width: 1.0_f64 };
/// let h = jump_head_loss(s, 1.0, 1.0, 1.0).unwrap();
/// assert!(h.abs() < 1e-15); // Critical flow has zero loss.
/// ```
///
/// # See also
///
/// - [`sequent_depth`]: compute the paired depth.
/// - [`specific_energy`](crate::specific_energy): evaluate energy at either depth.
///
/// Reading aid: [Hydraulic jump](https://en.wikipedia.org/wiki/Hydraulic_jump).
///
/// # References
///
/// Method: `docs/methods/jump.md`, section `jump_head_loss`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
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

#[rustfmt::skip]
#[path = "generated/jump.rs"]
mod forms;
pub use forms::*;
