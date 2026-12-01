//! Culverts under outlet control with the barrel flowing full: the head loss through the
//! barrel and the headwater depth above the inlet invert.
//!
//! Row: `CULVERT-OUTLET-CONTROL`. Spec: `spec/culvert.yaml`. Fixture rows:
//! `tests/fixtures/values.tsv` (and the `_f32` twin), functions `culvert_full_flow_loss` and
//! `culvert_outlet_control_headwater`.
//!
//! ```text
//! H  = (1 + ke + 2 g n^2 L / (k^2 R^(4/3))) V^2 / (2 g)
//! V  = Q / A,   R = A / P
//! circle:  A = pi D^2 / 4,  P = pi D
//! box:     A = span * rise, P = 2 (span + rise)
//! HW = outlet_depth + H - L S
//! ```
//!
//! Units: one consistent set per call (design point C2 of `PLAN.md`). `g` is the
//! gravitational acceleration and `k` is Manning's unit factor (1 in SI). The inlet-control
//! equations and coefficient tables are not in release 0.1 (`PLAN.md`). A full box wets its
//! crown, so the area and the perimeter are these closed forms (the operation order below),
//! not the open-channel geometry.
//!
//! Checks first (`crate::error`): the barrel (`check_positive` of `diameter`, or of `span`
//! then `rise`), `check_non_negative("length")`, `check_positive("n")`,
//! `check_non_negative("entrance_loss")`, then `check_non_negative("discharge")`,
//! `check_positive("k")`, `check_positive("g")`, and for the headwater
//! `check_non_negative("outlet_depth")`, `check_finite("slope")`. Then, left to right:
//!
//! 1. The area `a` and the wetted perimeter `p` of the full barrel, as above.
//! 2. `c = (a / p).cbrt()`, `v = discharge / a`,
//!    `fric = (g + g) * (n * n) * length / (k * k * (c * c * c * c))`,
//!    `loss = (1 + entrance_loss + fric) * (v * v) / (g + g)`, then `value(loss)`.
//! 3. Headwater: `value(outlet_depth + loss - length * slope)`. It may be below 0.

use crate::error::{Error, check_finite, check_non_negative, check_positive, value};
use crate::float::Float;

/// The cross section of a culvert barrel that flows full.
///
/// Every dimension is a length in the caller's unit, finite and greater than 0. A function
/// checks the barrel first: [`Error::InvalidInput`] names `diameter`, or `span` then `rise`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Barrel<T> {
    /// A circular barrel.
    Circular {
        /// The diameter (finite and greater than 0).
        diameter: T,
    },
    /// A rectangular box. The crown is wetted: the perimeter is `2 (span + rise)`.
    Box {
        /// The span, the horizontal width (finite and greater than 0).
        span: T,
        /// The rise, the vertical height (finite and greater than 0).
        rise: T,
    },
}

/// A culvert barrel of one section, one length and one roughness, flowing full.
///
/// Lengths are in the caller's unit. `n` is Manning's coefficient and `entrance_loss` is
/// the entrance coefficient `ke` (both dimensionless). `length` and `entrance_loss` are
/// finite and at least 0; `n` is finite and greater than 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Culvert<T> {
    /// The barrel cross section.
    pub barrel: Barrel<T>,
    /// The barrel length `L` (finite and at least 0).
    pub length: T,
    /// Manning's roughness `n` (finite and greater than 0).
    pub n: T,
    /// The entrance loss coefficient `ke` (finite and at least 0). The exit coefficient is 1.
    pub entrance_loss: T,
}

/// The head loss `H = (1 + ke + 2 g n^2 L / (k^2 R^(4/3))) V^2 / (2 g)` of a full barrel.
///
/// `V = Q / A` and `R = A / P` of [`Culvert::barrel`] (circle `A = pi D^2 / 4`, `P = pi D`;
/// box `A = span * rise`, `P = 2 (span + rise)`). `ke` is [`Culvert::entrance_loss`].
///
/// Units: one consistent set (for example SI: m and m^3/s, with `k = 1` and `g` in m/s^2).
/// The result is a length in that set. `discharge` is a magnitude, finite and at least 0.
/// `k` and `g` are finite and greater than 0. The barrel, `length`, `n` and `entrance_loss`
/// are checked as [`Culvert`], then `discharge`, `k` and `g`, in that order.
///
/// A discharge of 0 gives a loss of 0. A length of 0 leaves the entrance and the exit only,
/// `(1 + ke) V^2 / (2 g)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when an input is outside its domain (the name is the barrel field
/// or the argument). [`Error::NoValue`] when the loss is not a finite value of the type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::culvert::{Barrel, Culvert};
/// let c = Culvert {
///     barrel: Barrel::Box { span: 2.0_f64, rise: 2.0 },
///     length: 0.0,
///     n: 1.0,
///     entrance_loss: 0.0,
/// };
/// // A = 4, V = 1, ke = 0, L = 0, g = 1: H = V^2 / (2 g) = 0.5.
/// let h = ricemath_fluid_channel::culvert::culvert_full_flow_loss(c, 4.0, 1.0, 1.0).unwrap();
/// assert_eq!(h, 0.5);
/// ```
pub fn culvert_full_flow_loss<T: Float>(
    culvert: Culvert<T>,
    discharge: T,
    k: T,
    g: T,
) -> Result<T, Error> {
    check_culvert(culvert)?;
    check_non_negative("discharge", discharge)?;
    check_positive("k", k)?;
    check_positive("g", g)?;
    full_loss(culvert, discharge, k, g)
}

/// The outlet-control headwater `HW = outlet_depth + H - L S` above the inlet invert.
///
/// `H` is [`culvert_full_flow_loss`] of the same barrel, discharge, `k` and `g`. `S` is
/// `slope` (rise over run), positive when the barrel falls in the direction of the flow.
/// `HW` may be below 0; this release has no inlet-control comparison.
///
/// Units are the same consistent set as [`culvert_full_flow_loss`]. `outlet_depth` is a
/// depth at the outlet, finite and at least 0. `slope` is finite and may be negative.
/// Checks are those of [`culvert_full_flow_loss`], then `outlet_depth`, then `slope`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when an input is outside its domain (the name is the barrel field
/// or the argument). [`Error::NoValue`] when the headwater is not a finite value of the type.
///
/// # Example
///
/// ```
/// use ricemath_fluid_channel::culvert::{Barrel, Culvert};
/// let c = Culvert {
///     barrel: Barrel::Box { span: 2.0_f64, rise: 2.0 },
///     length: 8.0,
///     n: 1.0,
///     entrance_loss: 0.5,
/// };
/// // Q = 0 so H = 0. HW = 2 - 8 * 0.125 = 1.
/// let hw = ricemath_fluid_channel::culvert::culvert_outlet_control_headwater(
///     c, 0.0, 1.0, 1.0, 2.0, 0.125,
/// )
/// .unwrap();
/// assert_eq!(hw, 1.0);
/// ```
pub fn culvert_outlet_control_headwater<T: Float>(
    culvert: Culvert<T>,
    discharge: T,
    k: T,
    g: T,
    outlet_depth: T,
    slope: T,
) -> Result<T, Error> {
    check_culvert(culvert)?;
    check_non_negative("discharge", discharge)?;
    check_positive("k", k)?;
    check_positive("g", g)?;
    check_non_negative("outlet_depth", outlet_depth)?;
    check_finite("slope", slope)?;
    let loss = full_loss(culvert, discharge, k, g)?;
    value(outlet_depth + loss - culvert.length * slope)
}

/// The barrel, then `length`, `n` and `entrance_loss`.
fn check_culvert<T: Float>(culvert: Culvert<T>) -> Result<(), Error> {
    match culvert.barrel {
        Barrel::Circular { diameter } => check_positive("diameter", diameter)?,
        Barrel::Box { span, rise } => {
            check_positive("span", span)?;
            check_positive("rise", rise)?;
        }
    }
    check_non_negative("length", culvert.length)?;
    check_positive("n", culvert.n)?;
    check_non_negative("entrance_loss", culvert.entrance_loss)
}

/// Steps 1 and 2 of the module doc. The caller has already checked every input.
fn full_loss<T: Float>(culvert: Culvert<T>, discharge: T, k: T, g: T) -> Result<T, Error> {
    let (a, p) = match culvert.barrel {
        Barrel::Box { span, rise } => (span * rise, (span + rise) * T::TWO),
        Barrel::Circular { diameter: d } => (T::PI * T::from_f64(0.25) * (d * d), T::PI * d),
    };
    let c = (a / p).cbrt();
    let v = discharge / a;
    let fric = (g + g) * (culvert.n * culvert.n) * culvert.length / (k * k * (c * c * c * c));
    let loss = (T::ONE + culvert.entrance_loss + fric) * (v * v) / (g + g);
    value(loss)
}
