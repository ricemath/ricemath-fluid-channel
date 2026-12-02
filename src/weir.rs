//! Weirs: the discharge over a sharp-crested rectangular weir, a sharp-crested V-notch weir
//! and a broad-crested weir, and the head over a sharp-crested rectangular weir.
//!
//! Row: `WEIRS`. Spec: `spec/weir.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `rectangular_weir_discharge`, `v_notch_weir_discharge`,
//! `broad_crested_weir_discharge` and `rectangular_weir_head`.
//!
//! The discharge coefficient `cd` is an input of the caller: the crate has no table or
//! correlation of weir coefficients in release 0.1 (`PLAN.md`). `angle` is the full notch
//! angle in radians. `head` is the head over the crest (or the vertex) upstream of the weir.
//! These functions do not take a [`crate::section::Section`].
//!
//! Units: any consistent set (for example SI: m, m^3/s, m/s^2). `g` is the gravitational
//! acceleration of the caller.
//!
//! ```text
//! sharp-crested rectangular: Q = cd (2/3) sqrt(2 g) b H^(3/2)
//! V-notch:                   Q = cd (8/15) sqrt(2 g) tan(angle / 2) H^(5/2)
//! broad-crested:             Q = cd b sqrt(g) (2 H / 3)^(3/2)
//! rectangular head:          H = (3 Q / (2 cd b sqrt(2 g)))^(2/3)
//! ```
//!
//! `H^(3/2)` is `head * head.sqrt()` and `H^(2/3)` is `c * c` with `c = u.cbrt()`.
//!
//! Checks first, in the order of the arguments: `check_positive("width")` (for `"angle"`:
//! finite and `0 < angle < pi`, else [`Error::InvalidInput`] with the name `"angle"`),
//! `check_non_negative("head")` (`"discharge"` for the head function), `check_positive("cd")`,
//! `check_positive("g")`. Then one result, through `value`:
//!
//! - rectangular: `2/3 * cd * width * (g + g).sqrt() * (head * head.sqrt())`
//! - V-notch: `8/15 * cd * (angle / 2).tan() * (g + g).sqrt() * (head * head * head.sqrt())`
//! - broad-crested: `w = head * 2 / 3`, then `cd * width * g.sqrt() * (w * w.sqrt())`
//! - head: `u = discharge * 3 / (cd * 2 * width * (g + g).sqrt())`, `c = u.cbrt()`, `c * c`

use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::solve::{Grow, solve_monotone};

/// The discharge `Q = cd (2/3) sqrt(2 g) b H^(3/2)` of a sharp-crested rectangular weir.
///
/// # Usage
///
/// Use this for discharge over a sharp-crested rectangular crest; use
/// [`rectangular_weir_head`] to find head, or [`broad_crested_weir_discharge`] for a broad crest.
/// Use consistent units: crest `width` and upstream `head` above the crest are lengths,
/// `g` is length/time², and the result is volume/time. All inputs are finite;
/// `width`, caller-supplied dimensionless `cd`, and `g` are positive; `head` is nonnegative.
/// Do not substitute bed depth for head above the crest. Zero head is allowed;
/// no coefficient table is supplied, so choose `cd` for the weir being modeled.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive `width`, `cd` or `g`,
/// or negative `head`. [`Error::NoValue`] if arithmetic produces a nonfinite discharge.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::rectangular_weir_discharge;
/// fn main() -> Result<(), ricemath_fluid_channel::Error> {
///     // SI; cd = 1 is an illustrative caller input.
///     let q = rectangular_weir_discharge(3.0_f64, 0.5, 1.0, 9.80665)?;
///     assert!(q > 0.0 && q.is_finite());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`rectangular_weir_head`] is the inverse; [`broad_crested_weir_discharge`] uses a broad crest.
/// [`v_notch_weir_discharge`] uses a triangular notch.
pub fn rectangular_weir_discharge<T: Float>(width: T, head: T, cd: T, g: T) -> Result<T, Error> {
    check_positive("width", width)?;
    check_non_negative("head", head)?;
    check_positive("cd", cd)?;
    check_positive("g", g)?;
    value(T::TWO / T::from_f64(3.0) * cd * width * (g + g).sqrt() * (head * head.sqrt()))
}

/// The discharge `Q = cd (8/15) sqrt(2 g) tan(angle / 2) H^(5/2)` of a sharp-crested V-notch.
///
/// # Usage
///
/// Use this for discharge over a sharp-crested triangular notch; use
/// [`rectangular_weir_discharge`] for a rectangular crest. `angle` is the full notch angle
/// in radians, strictly between 0 and pi. `head` is upstream height above the vertex (length),
/// `g` is length/time², and the result is volume/time in a consistent unit system.
/// All inputs are finite; `head` is nonnegative, and caller-supplied dimensionless `cd`
/// and `g` are positive. Zero head is allowed. Do not pass degrees or the half angle;
/// no coefficient table is supplied, so choose `cd` for the notch being modeled.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, `angle` outside `0 < angle < pi`,
/// negative `head`, or nonpositive `cd` or `g`.
/// [`Error::NoValue`] if arithmetic produces a nonfinite discharge.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::v_notch_weir_discharge;
/// fn main() -> Result<(), ricemath_fluid_channel::Error> {
///     // SI, right-angle notch; cd = 1 is an illustrative caller input.
///     let q = v_notch_weir_discharge(core::f64::consts::FRAC_PI_2, 0.5, 1.0, 9.80665)?;
///     assert!(q > 0.0 && q.is_finite());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`rectangular_weir_discharge`] uses a sharp-crested rectangular opening.
/// [`broad_crested_weir_discharge`] uses a broad crest.
pub fn v_notch_weir_discharge<T: Float>(angle: T, head: T, cd: T, g: T) -> Result<T, Error> {
    if !angle.is_finite() {
        return Err(Error::InvalidInput {
            name: "angle",
            reason: "must be finite",
        });
    }
    if angle <= T::ZERO || angle >= T::PI {
        return Err(Error::InvalidInput {
            name: "angle",
            reason: "must be greater than 0 and less than pi",
        });
    }
    check_non_negative("head", head)?;
    check_positive("cd", cd)?;
    check_positive("g", g)?;
    value(
        T::from_f64(8.0) / T::from_f64(15.0)
            * cd
            * (angle * T::HALF).tan()
            * (g + g).sqrt()
            * (head * head * head.sqrt()),
    )
}

/// The discharge `Q = cd b sqrt(g) (2 H / 3)^(3/2)` of a broad-crested weir.
///
/// # Usage
///
/// Use this for discharge over a broad crest; use [`rectangular_weir_discharge`]
/// for a sharp-crested rectangular weir.
/// Use consistent units: crest `width` and upstream `head` above the crest are lengths,
/// `g` is length/time², and the result is volume/time. All inputs are finite;
/// `width`, caller-supplied dimensionless `cd`, and `g` are positive; `head` is nonnegative.
/// Do not substitute bed depth for head above the crest. Zero head is allowed;
/// no coefficient table is supplied, so choose `cd` for the weir being modeled.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive `width`, `cd` or `g`,
/// or negative `head`. [`Error::NoValue`] if arithmetic produces a nonfinite discharge.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::broad_crested_weir_discharge;
/// fn main() -> Result<(), ricemath_fluid_channel::Error> {
///     // SI; cd = 1 is an illustrative caller input.
///     let q = broad_crested_weir_discharge(3.0_f64, 0.5, 1.0, 9.80665)?;
///     assert!(q > 0.0 && q.is_finite());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`rectangular_weir_discharge`] uses a sharp crest.
/// [`v_notch_weir_discharge`] uses a sharp-crested triangular notch.
pub fn broad_crested_weir_discharge<T: Float>(width: T, head: T, cd: T, g: T) -> Result<T, Error> {
    check_positive("width", width)?;
    check_non_negative("head", head)?;
    check_positive("cd", cd)?;
    check_positive("g", g)?;
    let w = head * T::TWO / T::from_f64(3.0);
    value(cd * width * g.sqrt() * (w * w.sqrt()))
}

/// The head `H = (3 Q / (2 cd b sqrt(2 g)))^(2/3)` of a sharp-crested rectangular weir.
///
/// # Usage
///
/// Use this to infer upstream head above a sharp-crested rectangular crest from discharge;
/// use [`rectangular_weir_discharge`] when head is known. In a consistent unit system,
/// crest `width` and returned head are lengths, `discharge` is volume/time, and `g` is length/time².
/// All inputs are finite; `width`, caller-supplied dimensionless `cd`, and `g` are positive;
/// `discharge` is nonnegative. Zero discharge is allowed. The result is head above the crest,
/// not bed depth. No coefficient table is supplied: use the same `cd` as in the forward call.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite inputs, nonpositive `width`, `cd` or `g`,
/// or negative `discharge`. [`Error::NoValue`] if arithmetic produces a nonfinite head.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::rectangular_weir_head;
/// fn main() -> Result<(), ricemath_fluid_channel::Error> {
///     // SI; cd = 1 is an illustrative caller input.
///     let head = rectangular_weir_head(3.0_f64, 1.0, 1.0, 9.80665)?;
///     assert!(head > 0.0 && head.is_finite());
///     Ok(())
/// }
/// ```
///
/// # See also
///
/// [`rectangular_weir_discharge`] is the forward relation for the same crest and coefficient.
/// [`broad_crested_weir_discharge`] computes discharge for a broad crest.
pub fn rectangular_weir_head<T: Float>(width: T, discharge: T, cd: T, g: T) -> Result<T, Error> {
    check_positive("width", width)?;
    check_non_negative("discharge", discharge)?;
    check_positive("cd", cd)?;
    check_positive("g", g)?;
    let u = discharge * T::from_f64(3.0) / (cd * T::TWO * width * (g + g).sqrt());
    let c = u.cbrt();
    value(c * c)
}

/// Discharge over a sharp-crested trapezoidal notch, from the strip integral.
///
/// # Usage
/// Use consistent units: `width` and `head` are lengths, `g` is length/time²,
/// and discharge is volume/time. `side_slope` is horizontal/vertical per side.
/// All inputs are finite; width, caller coefficient `cd`, and `g` are positive;
/// slope and head are nonnegative. Zero slope gives a rectangular weir.
///
/// # Errors
/// [`Error::InvalidInput`] for inputs outside these domains, checked in argument order.
/// [`Error::NoValue`] for a nonfinite computed discharge.
///
/// # Examples
/// ```
/// use ricemath_fluid_channel::weir::trapezoidal_weir_discharge;
/// assert!(trapezoidal_weir_discharge(2.0_f64, 1.0, 0.5, 0.62, 9.81).unwrap() > 0.0);
/// ```
///
/// # See also
/// [`trapezoidal_weir_head`], [`rectangular_weir_discharge`], [`v_notch_weir_discharge`].
pub fn trapezoidal_weir_discharge<T: Float>(
    width: T,
    side_slope: T,
    head: T,
    cd: T,
    g: T,
) -> Result<T, Error> {
    check_positive("width", width)?;
    check_non_negative("side_slope", side_slope)?;
    check_non_negative("head", head)?;
    check_positive("cd", cd)?;
    check_positive("g", g)?;
    value(
        cd * (g + g).sqrt()
            * (head * head.sqrt())
            * (T::TWO / T::from_f64(3.0) * width
                + T::from_f64(8.0) / T::from_f64(15.0) * side_slope * head),
    )
}

/// Head above a sharp-crested trapezoidal crest for a given discharge.
///
/// # Usage
/// Units and domains match [`trapezoidal_weir_discharge`]; `discharge` is
/// nonnegative volume/time and the returned head is a length. Use the same caller
/// coefficient in forward and inverse calls. Zero discharge returns zero.
/// The rectangular head bounds the root above; the bracket grows downwards.
///
/// # Errors
/// [`Error::InvalidInput`] for invalid inputs, checked in argument order.
/// [`Error::NoValue`] for nonfinite arithmetic or failure to bracket the root;
/// [`Error::NoConvergence`] if refinement exhausts the solver limit.
///
/// # Examples
/// ```
/// use ricemath_fluid_channel::weir::trapezoidal_weir_head;
/// assert!(trapezoidal_weir_head(2.0_f64, 1.0, 1.0, 0.62, 9.81).unwrap() > 0.0);
/// ```
///
/// # See also
/// [`trapezoidal_weir_discharge`], [`rectangular_weir_head`].
pub fn trapezoidal_weir_head<T: Float>(
    width: T,
    side_slope: T,
    discharge: T,
    cd: T,
    g: T,
) -> Result<T, Error> {
    check_positive("width", width)?;
    check_non_negative("side_slope", side_slope)?;
    check_non_negative("discharge", discharge)?;
    check_positive("cd", cd)?;
    check_positive("g", g)?;
    if discharge == T::ZERO {
        return Ok(T::ZERO);
    }
    // Round the mathematical upper bound outwards before downward bracketing.
    let h0 =
        rectangular_weir_head(width, discharge, cd, g)? * (T::ONE + T::from_f64(4.0) * T::EPSILON);
    solve_monotone(
        |h| trapezoidal_weir_discharge(width, side_slope, h, cd, g),
        h0 * T::HALF,
        h0,
        Grow::Down,
        discharge,
    )
}

/// Head above a sharp-crested V-notch vertex for a given discharge.
///
/// # Usage
/// `angle` is the full notch angle in radians, finite and strictly between 0 and pi.
/// Discharge is finite nonnegative volume/time; caller coefficient `cd` and gravity
/// `g` are finite positive inputs. The result is a length in consistent units.
/// Zero discharge returns zero. Use the same coefficient as in the forward call.
///
/// # Errors
/// [`Error::InvalidInput`] for invalid inputs, checked in argument order.
/// [`Error::NoValue`] for a nonfinite computed head.
///
/// # Examples
/// ```
/// use ricemath_fluid_channel::weir::v_notch_weir_head;
/// assert!(v_notch_weir_head(1.0_f64, 1.0, 0.62, 9.81).unwrap() > 0.0);
/// ```
///
/// # See also
/// [`v_notch_weir_discharge`], [`trapezoidal_weir_head`].
pub fn v_notch_weir_head<T: Float>(angle: T, discharge: T, cd: T, g: T) -> Result<T, Error> {
    if !angle.is_finite() {
        return Err(Error::InvalidInput {
            name: "angle",
            reason: "must be finite",
        });
    }
    if angle <= T::ZERO || angle >= T::PI {
        return Err(Error::InvalidInput {
            name: "angle",
            reason: "must be greater than 0 and less than pi",
        });
    }
    check_non_negative("discharge", discharge)?;
    check_positive("cd", cd)?;
    check_positive("g", g)?;
    let u = T::from_f64(15.0) * discharge
        / (T::from_f64(8.0) * cd * (angle * T::HALF).tan() * (g + g).sqrt());
    value(u.powf(T::from_f64(0.4)))
}
