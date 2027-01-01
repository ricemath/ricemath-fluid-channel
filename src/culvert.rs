//! Culverts under outlet control with the barrel flowing full: head loss and headwater depth.
//!
//! Row `CULVERT-OUTLET-CONTROL`. Spec: `spec/culvert.yaml`. Fixtures: `tests/fixtures/values.tsv`
//! and `values_f32.tsv`, functions `culvert_full_flow_loss` and `culvert_outlet_control_headwater`.
//!
//! `H = (1 + ke + 2 g n^2 L / (k^2 R^(4/3))) V^2 / (2 g)`, `V = Q / A`, `R = A / P`
//! (circle `A = pi D^2 / 4`, `P = pi D`; box `A = span * rise`, `P = 2 (span + rise)`).
//! `HW = outlet_depth + H - L S` (it may be below 0). One consistent set of units per call;
//! `k` and `g` are inputs. A full box wets its crown, so these closed forms are not
//! `section::geometry`. Inlet control is not in release 0.1 (`PLAN.md`).
//!
//! Checks, in order: the barrel (`diameter`, or `span` then `rise`), `length` at least 0,
//! `n` greater than 0, `entrance_loss` at least 0, `discharge` at least 0, `k` and `g`
//! greater than 0, then `outlet_depth` at least 0 and `slope` finite. Then
//! `c = (a / p).cbrt()`, `v = discharge / a`,
//! `fric = (g + g) * (n * n) * length / (k * k * (c * c * c * c))`,
//! `loss = (1 + entrance_loss + fric) * (v * v) / (g + g)`, and
//! `value(outlet_depth + loss - length * slope)`.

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
/// # Usage
///
/// Use for entrance, friction and exit head loss in a full barrel; the result is a length.
/// Use [`culvert_outlet_control_headwater`] to include outlet depth and barrel fall.
/// Use consistent units: barrel dimensions and length in m, discharge in m^3/s, `g` in m/s^2.
/// All inputs must be finite: barrel dimensions, roughness `n`, `k` and `g` strictly positive;
/// barrel length, entrance loss coefficient and discharge nonnegative.
/// Use `k = 1` in SI, `1.486` in US customary units, with matching roughness and lengths.
/// Do not apply this full-barrel equation to part-full flow or inlet control.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive barrel dimensions, `n`, `k`
/// or `g`, or negative length, entrance loss coefficient or discharge.
/// [`Error::NoValue`] if the computed head loss is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::culvert_full_flow_loss;
/// use ricemath_fluid_channel::{Barrel, Culvert};
/// let c = Culvert {
///     barrel: Barrel::Box { span: 2.0_f64, rise: 2.0 },
///     length: 0.0,
///     n: 0.013,
///     entrance_loss: 0.0,
/// };
/// // A = 4, V = 1, ke = 0, L = 0, g = 10: H = V^2 / (2 g) = 0.05 m.
/// let h = culvert_full_flow_loss(c, 4.0, 1.0, 10.0).unwrap();
/// assert_eq!(h, 0.05);
/// ```
///
/// # See also
///
/// - [`culvert_outlet_control_headwater`]: include outlet depth and barrel fall.
/// - [`friction_slope`](crate::friction_slope): compute open-channel Manning friction.
///
/// Reading aid: [Culvert](https://en.wikipedia.org/wiki/Culvert).
///
/// # References
///
/// Method: `docs/methods/culvert.md`, section `culvert_full_flow_loss`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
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
/// # Usage
///
/// Use for headwater above the inlet invert under full-barrel outlet control; the result is a length.
/// Use [`culvert_full_flow_loss`] when only the loss is needed.
/// Use consistent units: barrel dimensions and length in m, discharge in m^3/s, `g` in m/s^2.
/// All inputs must be finite: barrel dimensions, roughness `n`, `k` and `g` strictly positive;
/// barrel length, entrance loss coefficient and discharge nonnegative.
/// Use `k = 1` in SI, `1.486` in US customary units, with matching roughness and lengths.
/// Outlet depth must be finite and nonnegative; dimensionless bed slope must be finite.
/// Slope is positive downhill; headwater may be negative. This does not check inlet control.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive barrel dimensions, `n`, `k`
/// or `g`, or negative length, entrance loss coefficient, discharge or outlet depth.
/// [`Error::NoValue`] if the computed barrel loss or headwater is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::culvert_outlet_control_headwater;
/// use ricemath_fluid_channel::{Barrel, Culvert};
/// let c = Culvert {
///     barrel: Barrel::Box { span: 2.0_f64, rise: 2.0 },
///     length: 8.0,
///     n: 0.013,
///     entrance_loss: 0.5,
/// };
/// // Q = 0 so H = 0. HW = 2 - 8 * 0.125 = 1.
/// let hw = culvert_outlet_control_headwater(
///     c, 0.0, 1.0, 9.81, 2.0, 0.125,
/// )
/// .unwrap();
/// assert_eq!(hw, 1.0);
/// ```
///
/// # See also
///
/// - [`culvert_full_flow_loss`]: compute the loss without outlet depth or barrel fall.
/// - [`specific_energy`](crate::specific_energy): evaluate open-channel energy above an invert.
///
/// Reading aid: [Culvert](https://en.wikipedia.org/wiki/Culvert).
///
/// # References
///
/// Method: `docs/methods/culvert.md`, section `culvert_outlet_control_headwater`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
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

fn full_loss<T: Float>(culvert: Culvert<T>, discharge: T, k: T, g: T) -> Result<T, Error> {
    let (a, p) = barrel_geometry(culvert.barrel);
    let c = (a / p).cbrt();
    let v = discharge / a;
    let fric = (g + g) * (culvert.n * culvert.n) * culvert.length / (k * k * (c * c * c * c));
    let loss = (T::ONE + culvert.entrance_loss + fric) * (v * v) / (g + g);
    value(loss)
}

fn barrel_geometry<T: Float>(barrel: Barrel<T>) -> (T, T) {
    match barrel {
        Barrel::Box { span, rise } => (span * rise, (span + rise) * T::TWO),
        Barrel::Circular { diameter: d } => (T::PI * T::from_f64(0.25) * (d * d), T::PI * d),
    }
}

/// Discharge of a full culvert barrel at a specified head loss.
///
/// # Usage
///
/// Inverts [`culvert_full_flow_loss`]: `Q = A sqrt(2 g loss / (1 + ke + fric))`.
/// Use consistent units, a full barrel and finite nonnegative loss.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid culvert, negative/nonfinite loss, or nonpositive/nonfinite `k`, `g`.
/// [`Error::NoValue`] if the computed discharge is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::culvert::{Barrel, Culvert, culvert_full_flow_discharge};
/// let c = Culvert { barrel: Barrel::Box { span: 2.0_f64, rise: 2.0 },
///                   length: 0.0, n: 0.013, entrance_loss: 0.0 };
/// assert_eq!(culvert_full_flow_discharge(c, 0.05, 1.0, 10.0), Ok(4.0));
/// ```
///
/// # See also
///
/// [`culvert_outlet_control_discharge`] includes outlet depth and barrel fall.
///
/// Reading aid: [Culvert](https://en.wikipedia.org/wiki/Culvert).
///
/// # References
///
/// Method: `docs/methods/culvert.md`, section `culvert_full_flow_discharge`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn culvert_full_flow_discharge<T: Float>(
    culvert: Culvert<T>,
    loss: T,
    k: T,
    g: T,
) -> Result<T, Error> {
    check_culvert(culvert)?;
    check_non_negative("loss", loss)?;
    check_positive("k", k)?;
    check_positive("g", g)?;
    full_discharge(culvert, loss, k, g)
}

/// Discharge at an outlet-control headwater above the inlet invert.
///
/// # Usage
///
/// Inverts [`culvert_outlet_control_headwater`] with `loss = headwater - outlet_depth + L S`.
/// Use consistent units and a full barrel; slope is positive downhill.
/// Negative headwater is valid if loss is nonnegative; zero loss gives zero discharge.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid culvert fields, nonfinite `headwater`,
/// nonpositive or nonfinite `k` or `g`, negative or nonfinite `outlet_depth`,
/// or nonfinite `slope`, checked in that order.
/// [`Error::NoValue`] for headwater below zero flow or a nonfinite computed discharge.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::culvert::{Barrel, Culvert, culvert_outlet_control_discharge};
/// let c = Culvert { barrel: Barrel::Circular { diameter: 1.2_f64 },
///                   length: 8.0, n: 0.013, entrance_loss: 0.5 };
/// assert_eq!(culvert_outlet_control_discharge(c, 1.0, 1.0, 9.81, 2.0, 0.125), Ok(0.0));
/// ```
///
/// # See also
///
/// [`culvert_full_flow_discharge`] accepts the head loss directly.
///
/// Reading aid: [Culvert](https://en.wikipedia.org/wiki/Culvert).
///
/// # References
///
/// Method: `docs/methods/culvert.md`, section `culvert_outlet_control_discharge`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn culvert_outlet_control_discharge<T: Float>(
    culvert: Culvert<T>,
    headwater: T,
    k: T,
    g: T,
    outlet_depth: T,
    slope: T,
) -> Result<T, Error> {
    check_culvert(culvert)?;
    check_finite("headwater", headwater)?;
    check_positive("k", k)?;
    check_positive("g", g)?;
    check_non_negative("outlet_depth", outlet_depth)?;
    check_finite("slope", slope)?;
    let loss = headwater - outlet_depth + culvert.length * slope;
    if loss < T::ZERO {
        return Err(Error::NoValue {
            reason: "headwater below zero flow",
        });
    }
    full_discharge(culvert, loss, k, g)
}

fn full_discharge<T: Float>(culvert: Culvert<T>, loss: T, k: T, g: T) -> Result<T, Error> {
    let (a, p) = barrel_geometry(culvert.barrel);
    let c = (a / p).cbrt();
    let fric = (g + g) * (culvert.n * culvert.n) * culvert.length / (k * k * (c * c * c * c));
    let coefficient = T::ONE + culvert.entrance_loss + fric;
    value(a * ((g + g) * loss / coefficient).sqrt())
}

#[rustfmt::skip]
#[path = "generated/culvert.rs"]
mod forms;
pub use forms::*;
