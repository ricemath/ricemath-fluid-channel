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
/// The depth is the one on the rising branch. For a circle that is the root at or below
/// [`MANNING_MAX_DISCHARGE_DEPTH_RATIO`] times the diameter; a discharge above the largest
/// discharge of the circle has no value. The method is in the module doc.
///
/// Units: one consistent set per call. `n` is Manning's roughness, `slope` the bed slope and
/// `k` Manning's unit factor (1 in SI). Each of `discharge`, `n`, `slope` and `k` is finite
/// and greater than 0. The section is checked first.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain (the section's field name, then
/// `"discharge"`, `"n"`, `"slope"` or `"k"`); [`Error::NoValue`] when the discharge is above
/// the largest discharge of a circle or the result is not finite; [`Error::NoConvergence`]
/// when the solver reaches its step limit.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::section::{Section, flow_area, hydraulic_radius};
/// let s = Section::Rectangular { width: 2.0_f64 };
/// let y = 0.5;
/// let area = flow_area(s, y).unwrap();
/// let radius = hydraulic_radius(s, y).unwrap();
/// // Q = (k / n) A R^(2/3) sqrt(S), n = 0.013, S = 0.001, k = 1.
/// let discharge = (1.0 / 0.013) * area * radius.powf(2.0 / 3.0) * 0.001_f64.sqrt();
/// let depth = ricemath_fluid_channel::normal::normal_depth(s, discharge, 0.013, 0.001, 1.0)
///     .unwrap();
/// assert!((depth - y).abs() <= 1e-11 * y);
/// ```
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
/// The depth is the one on the rising branch. For a circle that is the root at or below
/// [`CHEZY_MAX_DISCHARGE_DEPTH_RATIO`] times the diameter; a discharge above the largest
/// discharge of the circle has no value. The method is in the module doc.
///
/// Units: one consistent set per call. `c` is Chezy's coefficient and `slope` the bed slope.
/// Each of `discharge`, `c` and `slope` is finite and greater than 0. The section is checked
/// first.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain (the section's field name, then
/// `"discharge"`, `"c"` or `"slope"`); [`Error::NoValue`] when the discharge is above the
/// largest discharge of a circle or the result is not finite; [`Error::NoConvergence`] when
/// the solver reaches its step limit.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::section::{Section, flow_area, hydraulic_radius};
/// let s = Section::Rectangular { width: 2.0_f64 };
/// let y = 0.5;
/// let area = flow_area(s, y).unwrap();
/// let radius = hydraulic_radius(s, y).unwrap();
/// // Q = C A sqrt(R S), C = 50, S = 0.001.
/// let discharge = 50.0 * area * (radius * 0.001_f64).sqrt();
/// let depth = ricemath_fluid_channel::normal::chezy_normal_depth(s, discharge, 50.0, 0.001)
///     .unwrap();
/// assert!((depth - y).abs() <= 1e-11 * y);
/// ```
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
