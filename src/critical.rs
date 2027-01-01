//! Critical flow: the Froude number of a section at a depth, and the critical depth.
//!
//! Row: seed. Spec: `spec/critical.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `froude_number` and `critical_depth`.
//!
//! ```text
//! Froude number:  Fr = V / sqrt(g A / T),  V = Q / A
//! critical depth: Fr = 1, that is Q^2 T = g A^3
//! rectangle:      y_c = (q^2 / g)^(1/3), q = Q / b
//! triangle:       y_c = (2 Q^2 / (g z^2))^(1/5)
//! ```
//!
//! Units: any consistent set (for example SI: m, m^3/s, m/s^2). `g` is the gravitational
//! acceleration of the caller (9.80665 m/s^2 is standard gravity in SI). The Froude number has
//! no unit. The discharge `Q` is a magnitude.
//!
//! Method of [`critical_depth`] (design point C5 of `PLAN.md`): the closed forms for the
//! rectangle (`c = cbrt(Q / b / sqrt(g))`, `y_c = c * c`) and the triangle
//! (`u = Q / (z sqrt(g / 2))`, `y_c = u^0.4`); else the private bracketing solver
//! `crate::solve::solve_monotone` on `f(y) = (V * V) * (T / (g A))` (`V = Q / A`), which falls
//! from infinity to 0 as `y` rises, with the target 1. The trapezoid starts at the rectangle
//! value `y0` of its bed width: the bracket `[y0 / 2, y0]` grows down when `f(y0) < 1`, else
//! `[y0, 2 y0]` grows up. The circle solves in `[D / 2, D]` with no growth when
//! `f(D / 2) >= 1` (`f(D) = 0`), else in `[D / 4, D / 2]` growing down.

use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::section::{Section, check_section, geometry};
use crate::solve::{Grow, solve_monotone};

/// The Froude number `Fr = V sqrt(T / (g A))` with `V = Q / A` of `section` at `depth` for
/// the discharge `discharge` and the gravitational acceleration `g`.
///
/// # Usage
///
/// Use to classify flow by its dimensionless Froude number; use [`critical_depth`] to find `Fr = 1`.
/// Use consistent units: depth and section lengths in m, discharge in m^3/s, `g` in m/s^2.
/// Section dimensions must satisfy [`Section`]; side slopes are horizontal/vertical.
/// All inputs must be finite: `depth > 0`, `discharge >= 0`, `g > 0`.
/// Circular depth must not exceed the diameter; a full circle returns 0, not 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid section dimensions, nonfinite inputs, nonpositive
/// depth or `g`, negative discharge, or circular depth above the diameter.
/// [`Error::NoValue`] if the computed result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::froude_number;
/// use ricemath_fluid_channel::Section;
/// let s = Section::Rectangular { width: 1.0_f64 };
/// // V = 4 m/s at 0.4 m depth with g = 10: Fr = 4 / sqrt(4) = 2.
/// let fr = froude_number(s, 0.4, 1.6, 10.0).unwrap();
/// assert!((fr - 2.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// - [`critical_depth`]: find the depth where `Fr = 1`.
/// - [`gvf_slope`](crate::gvf_slope): compute the depth gradient using `Fr`.
///
/// Reading aid: [Froude number](https://en.wikipedia.org/wiki/Froude_number).
///
/// # References
///
/// Method: `docs/methods/critical.md`, section `froude_number`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn froude_number<T: Float>(
    section: Section<T>,
    depth: T,
    discharge: T,
    g: T,
) -> Result<T, Error> {
    let geo = geometry(section, depth)?;
    check_non_negative("discharge", discharge)?;
    check_positive("g", g)?;
    let v = discharge / geo.area;
    value(v * (geo.top_width / (g * geo.area)).sqrt())
}

/// The critical depth of `section` for the discharge `discharge`: the depth where the Froude
/// number is 1, that is `Q^2 T = g A^3`.
///
/// # Usage
///
/// Use to find the depth at `Fr = 1`; use [`froude_number`] to assess an existing depth.
/// Use consistent units: section lengths and result in m, discharge in m^3/s, `g` in m/s^2.
/// Section dimensions must satisfy [`Section`]; side slopes are horizontal/vertical.
/// Discharge and `g` must be finite and strictly positive; zero discharge is invalid.
/// For a circle, the result is below the diameter. Critical depth differs from normal depth.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid section dimensions, nonfinite discharge or `g`,
/// or discharge or `g` at most zero.
/// [`Error::NoValue`] if the depth is outside the type's range or no bracket can be found.
/// [`Error::NoConvergence`] if the bracketing solver reaches its refinement limit.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::critical_depth;
/// use ricemath_fluid_channel::Section;
/// let s = Section::Rectangular { width: 2.0_f64 };
/// // q = Q / b = 4 m^2/s, g = 8 m/s^2: y_c = (q^2 / g)^(1/3) = 2^(1/3) m.
/// let yc = critical_depth(s, 8.0, 8.0).unwrap();
/// assert!((yc - 2.0_f64.cbrt()).abs() < 4e-15);
/// ```
///
/// # See also
///
/// - [`froude_number`]: evaluate `Fr` at a given depth.
/// - [`normal_depth`](crate::normal_depth): solve uniform flow using Manning friction.
///
/// Reading aid: [Open-channel flow](https://en.wikipedia.org/wiki/Open-channel_flow).
///
/// # References
///
/// Method: `docs/methods/critical.md`, section `critical_depth`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn critical_depth<T: Float>(section: Section<T>, discharge: T, g: T) -> Result<T, Error> {
    check_section(section)?;
    check_positive("discharge", discharge)?;
    check_positive("g", g)?;
    let q = discharge;
    let froude_squared = |y: T| -> Result<T, Error> {
        let geo = geometry(section, y)?;
        let v = q / geo.area;
        Ok((v * v) * (geo.top_width / (g * geo.area)))
    };
    let y = match section {
        Section::Rectangular { width } => {
            let c = (q / width / g.sqrt()).cbrt();
            c * c
        }
        Section::Triangular { side_slope } => {
            let u = q / (side_slope * (g * T::HALF).sqrt());
            u.powf(T::from_f64(0.4))
        }
        Section::Trapezoidal { bottom_width, .. } => {
            let c = (q / bottom_width / g.sqrt()).cbrt();
            let y0 = c * c;
            if froude_squared(y0)? < T::ONE {
                solve_monotone(froude_squared, y0 * T::HALF, y0, Grow::Down, T::ONE)?
            } else {
                solve_monotone(froude_squared, y0, y0 * T::TWO, Grow::Up, T::ONE)?
            }
        }
        Section::Circular { diameter } => {
            let half = diameter * T::HALF;
            if froude_squared(half)? < T::ONE {
                solve_monotone(froude_squared, half * T::HALF, half, Grow::Down, T::ONE)?
            } else {
                solve_monotone(froude_squared, half, diameter, Grow::No, T::ONE)?
            }
        }
    };
    if y > T::ZERO {
        value(y)
    } else {
        Err(Error::NoValue {
            reason: "the critical depth is below the smallest value of the type",
        })
    }
}

#[rustfmt::skip]
#[path = "generated/critical.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{critical_depth, froude_number};
    use crate::error::Error;
    use crate::float::Float;
    use crate::section::Section;

    #[test]
    fn the_froude_number_is_one_at_the_critical_depth() {
        let sections = [
            Section::Trapezoidal {
                bottom_width: 2.0_f64,
                side_slope: 1.5,
            },
            Section::Circular { diameter: 1.2 },
            Section::Triangular { side_slope: 0.75 },
        ];
        for s in sections {
            for q in [1e-3, 0.5, 3.0] {
                let yc = critical_depth(s, q, 9.80665).unwrap();
                let fr = froude_number(s, yc, q, 9.80665).unwrap();
                assert!(Float::abs(fr - 1.0) <= 1e-12, "{s:?} {q} {fr}");
            }
        }
    }

    #[test]
    fn checks_in_order() {
        assert!(matches!(
            critical_depth(Section::Circular { diameter: -1.0_f32 }, 0.0, 0.0),
            Err(Error::InvalidInput {
                name: "diameter",
                ..
            })
        ));
        assert!(matches!(
            critical_depth(Section::Circular { diameter: 1.0_f64 }, 0.0, 9.8),
            Err(Error::InvalidInput {
                name: "discharge",
                ..
            })
        ));
        assert!(matches!(
            froude_number(Section::Rectangular { width: 1.0_f64 }, 1.0, 1.0, 0.0),
            Err(Error::InvalidInput { name: "g", .. })
        ));
    }
}
