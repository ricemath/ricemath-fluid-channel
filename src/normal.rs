//! The normal depth of uniform flow by Manning's and by Chezy's equation (an inverse solve).
//!
//! Row: `NORMAL-DEPTH`. Spec: `spec/normal.yaml`. Fixture rows: `tests/fixtures/values.tsv`
//! (and the `_f32` twin), functions `normal_depth` and `chezy_normal_depth`.
//!
//! ```text
//! Manning: Q = (k / n) A R^(2/3) sqrt(S),  R = A / P
//! Chezy:   Q = C A sqrt(R S)
//! ```
//!
//! Units: any consistent set (design point C2 of `PLAN.md`). The depth is measured from the
//! invert. `k` is Manning's unit factor (1 in SI, 1.486 in US customary units) and is an
//! input, as are Manning's `n` and Chezy's `C`. The discharge is a magnitude.
//!
//! The two ratios are the roots of `5 theta (1 - cos theta) = 2 (theta - sin theta)` and
//! `3 theta (1 - cos theta) = theta - sin theta` (theta the full central angle), as
//! `y / D = (1 - cos(theta / 2)) / 2`; the generator of the seed computed them at 60 digits.
//! Above that depth the discharge of a circle falls again: the function gives the depth on the
//! rising branch (the smaller depth), and a discharge above the largest one is
//! `Error::NoValue`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names; the column `variant` names the section (`common::section::<T>(variant)`); `a1`..
//! are the arguments after `section`. Rows within 1e-4 of the largest discharge of a circle
//! are not in the fixtures.
//!
//! `normal_depth`, in this order:
//!
//! 1. `crate::section::check_section(section)?`, then `crate::error::check_positive` of
//!    `discharge`, `n`, `slope` and `k`, in this order.
//! 2. `let t = discharge * n / (k * slope.sqrt());` and the conveyance
//!    `h(y) = A * (c * c)` with `c = (A / P).cbrt()` from `crate::section::geometry(section,
//!    y)?` (a closure that returns `Result<T, Error>`).
//! 3. Open sections: `if h(1)? < t` call `crate::solve::solve_monotone(h, 1, 2, Grow::Up, t)`,
//!    else `solve_monotone(h, 0.5, 1, Grow::Down, t)` (`T::ONE`, `T::TWO`, `T::HALF`).
//! 4. Circle of diameter `d`: `let ym = T::from_f64(MANNING_MAX_DISCHARGE_DEPTH_RATIO) * d;`
//!    `h(ym)? < t` is `Error::NoValue`; else `solve_monotone(h, ym * T::HALF, ym,
//!    Grow::Down, t)`.
//! 5. The result goes through `crate::error::value`.
//!
//! `chezy_normal_depth`: the same with `check_positive` of `discharge`, `c`, `slope`;
//! `t = discharge / (c * slope.sqrt())`, `h(y) = A * (A / P).sqrt()` and
//! `CHEZY_MAX_DISCHARGE_DEPTH_RATIO`.

use crate::error::{Error, check_positive, value};
use crate::float::Float;
use crate::section::{Section, check_section, geometry};
use crate::solve::{Grow, solve_monotone};

/// The depth ratio y / D of the largest Manning discharge of a circular section.
pub const MANNING_MAX_DISCHARGE_DEPTH_RATIO: f64 = 0.938_181_216_160_607_1;

/// The depth ratio y / D of the largest Chezy discharge of a circular section.
pub const CHEZY_MAX_DISCHARGE_DEPTH_RATIO: f64 = 0.949_713_845_237_237_9;

/// Manning conveyance `A (A / P)^(2/3)`, with the cube root squared (`c * c`).
fn manning_conveyance<T: Float>(section: Section<T>, depth: T) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    let c = (geo.area / geo.perimeter).cbrt();
    Ok(geo.area * (c * c))
}

/// Chezy conveyance `A (A / P)^(1/2)`.
fn chezy_conveyance<T: Float>(section: Section<T>, depth: T) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    Ok(geo.area * (geo.area / geo.perimeter).sqrt())
}

/// Solves `h(y) = target` on the rising branch.
///
/// `peak` is `Some(ym)` for a circle (the bracket stays at or below the depth of the largest
/// discharge; a target above `h(ym)` is [`Error::NoValue`]) and `None` for an open section
/// (the bracket starts at depth 1 and grows up or down).
fn solve_rising<T: Float, H: Fn(T) -> Result<T, Error>>(
    h: H,
    target: T,
    peak: Option<T>,
) -> Result<T, Error> {
    let depth = if let Some(ym) = peak {
        if h(ym)? < target {
            return Err(Error::NoValue {
                reason: "the discharge is above the largest discharge of a circular section",
            });
        }
        solve_monotone(h, ym * T::HALF, ym, Grow::Down, target)?
    } else if h(T::ONE)? < target {
        solve_monotone(h, T::ONE, T::TWO, Grow::Up, target)?
    } else {
        solve_monotone(h, T::HALF, T::ONE, Grow::Down, target)?
    };
    value(depth)
}

/// The depth of the largest discharge, or `None` for a section that is not a circle.
fn circle_peak<T: Float>(section: Section<T>, ratio: f64) -> Option<T> {
    match section {
        Section::Circular { diameter } => Some(T::from_f64(ratio) * diameter),
        Section::Rectangular { .. } | Section::Trapezoidal { .. } | Section::Triangular { .. } => {
            None
        }
    }
}

/// The normal depth of `section` for the discharge `discharge` by Manning's equation:
/// `Q = (k / n) A R^(2/3) sqrt(S)` with `R = A / P`.
///
/// # Usage
///
/// Use for uniform-flow depth with Manning roughness; use [`chezy_normal_depth`] for a Chezy coefficient.
/// Use consistent units: section lengths and result in m, discharge in m^3/s; bed `slope` is dimensionless.
/// Section dimensions must satisfy [`Section`]; side slopes are horizontal/vertical.
/// Discharge, roughness `n`, bed `slope` and unit factor `k` must be finite and strictly positive.
/// Use `k = 1` in SI, `1.486` in US customary units, with matching roughness and lengths.
/// Zero or adverse bed slope is invalid. A circle returns the root at or below
/// [`MANNING_MAX_DISCHARGE_DEPTH_RATIO`] times its diameter, not the deeper root when two exist.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid section dimensions, nonfinite inputs, or nonpositive
/// discharge, `n`, `slope` or `k`.
/// [`Error::NoValue`] if discharge exceeds a circle's maximum, no root can be bracketed,
/// or a required value is outside the type's range.
/// [`Error::NoConvergence`] if the bracketing solver reaches its refinement limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::normal_depth;
/// use ricemath_fluid_channel::{Section, flow_area, hydraulic_radius};
/// let s = Section::Rectangular { width: 2.0_f64 };
/// let y = 0.5;
/// let area = flow_area(s, y).unwrap();
/// let radius = hydraulic_radius(s, y).unwrap();
/// // Q = (k / n) A R^(2/3) sqrt(S), n = 0.013, S = 0.001, k = 1.
/// let discharge = (1.0 / 0.013) * area * radius.powf(2.0 / 3.0) * 0.001_f64.sqrt();
/// let depth = normal_depth(s, discharge, 0.013, 0.001, 1.0)
///     .unwrap();
/// assert!((depth - y).abs() <= 1e-11 * y);
/// ```
///
/// # See also
///
/// - [`manning_discharge`](crate::manning_discharge): compute discharge from depth.
/// - [`chezy_normal_depth`]: use Chezy friction instead.
/// - [`critical_depth`](crate::critical_depth): find critical rather than uniform flow.
///
/// Reading aid: [Normal depth](https://en.wikipedia.org/wiki/Normal_depth).
///
/// # References
///
/// Method: `docs/methods/normal.md`, section `normal_depth`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn normal_depth<T: Float>(
    section: Section<T>,
    discharge: T,
    n: T,
    slope: T,
    k: T,
) -> Result<T, Error> {
    check_section(section)?;
    check_positive("discharge", discharge)?;
    check_positive("n", n)?;
    check_positive("slope", slope)?;
    check_positive("k", k)?;
    let target = discharge * n / (k * slope.sqrt());
    solve_rising(
        |depth| manning_conveyance(section, depth),
        target,
        circle_peak(section, MANNING_MAX_DISCHARGE_DEPTH_RATIO),
    )
}

/// The normal depth of `section` for the discharge `discharge` by Chezy's equation:
/// `Q = C A sqrt(R S)` with `R = A / P`.
///
/// # Usage
///
/// Use for uniform-flow depth with a Chezy coefficient; use [`normal_depth`] for Manning roughness.
/// Use consistent units: section lengths and result in m, discharge in m^3/s; bed `slope` is dimensionless.
/// Section dimensions must satisfy [`Section`]; side slopes are horizontal/vertical.
/// Discharge, Chezy coefficient `c` and bed `slope` must be finite and strictly positive.
/// The units of `c` are length^(1/2)/time (m^(1/2)/s in SI); do not pass Manning roughness as `c`.
/// Zero or adverse bed slope is invalid. A circle returns the root at or below
/// [`CHEZY_MAX_DISCHARGE_DEPTH_RATIO`] times its diameter, not the deeper root when two exist.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid section dimensions, nonfinite inputs, or nonpositive
/// discharge, `c` or `slope`.
/// [`Error::NoValue`] if discharge exceeds a circle's maximum, no root can be bracketed,
/// or a required value is outside the type's range.
/// [`Error::NoConvergence`] if the bracketing solver reaches its refinement limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::chezy_normal_depth;
/// use ricemath_fluid_channel::{Section, flow_area, hydraulic_radius};
/// let s = Section::Rectangular { width: 2.0_f64 };
/// let y = 0.5;
/// let area = flow_area(s, y).unwrap();
/// let radius = hydraulic_radius(s, y).unwrap();
/// // Q = C A sqrt(R S), C = 50, S = 0.001.
/// let discharge = 50.0 * area * (radius * 0.001_f64).sqrt();
/// let depth = chezy_normal_depth(s, discharge, 50.0, 0.001)
///     .unwrap();
/// assert!((depth - y).abs() <= 1e-11 * y);
/// ```
///
/// # See also
///
/// - [`chezy_discharge`](crate::chezy_discharge): compute discharge from depth.
/// - [`normal_depth`]: use Manning friction instead.
/// - [`critical_depth`](crate::critical_depth): find critical rather than uniform flow.
///
/// Reading aid: [Chézy formula](https://en.wikipedia.org/wiki/Ch%C3%A9zy_formula).
///
/// # References
///
/// Method: `docs/methods/normal.md`, section `chezy_normal_depth`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn chezy_normal_depth<T: Float>(
    section: Section<T>,
    discharge: T,
    c: T,
    slope: T,
) -> Result<T, Error> {
    check_section(section)?;
    check_positive("discharge", discharge)?;
    check_positive("c", c)?;
    check_positive("slope", slope)?;
    let target = discharge / (c * slope.sqrt());
    solve_rising(
        |depth| chezy_conveyance(section, depth),
        target,
        circle_peak(section, CHEZY_MAX_DISCHARGE_DEPTH_RATIO),
    )
}

#[rustfmt::skip]
#[path = "generated/normal.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::solve_rising;
    use crate::Error;
    use core::cell::Cell;

    #[test]
    fn mutation_peak_endpoint_is_a_valid_root() {
        assert_eq!(
            solve_rising(Ok, 2.0_f64, Some(2.0)).unwrap().to_bits(),
            2.0_f64.to_bits()
        );
        assert_eq!(
            solve_rising(Ok, 1.0_f64, Some(2.0)).unwrap().to_bits(),
            1.0_f64.to_bits()
        );
        assert!(matches!(
            solve_rising(Ok, 3.0_f64, Some(2.0)),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn mutation_unit_target_uses_the_lower_bracket() {
        let calls = Cell::new(0_u32);
        let half_seen = Cell::new(false);
        let root = solve_rising(
            |y: f64| {
                calls.set(calls.get() + 1);
                half_seen.set(half_seen.get() || y.to_bits() == 0.5_f64.to_bits());
                Ok(y)
            },
            1.0,
            None,
        )
        .unwrap();
        assert_eq!(root.to_bits(), 1.0_f64.to_bits());
        assert_eq!(calls.get(), 3);
        assert!(half_seen.get());
    }
}
