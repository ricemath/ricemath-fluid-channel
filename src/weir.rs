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
use crate::shapes::{bad_sd, finish, to_f64_matrix};
use crate::solve::{Grow, solve_monotone};
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, check_correlation, std_dev_of,
};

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
///
/// Reading aid: [Weir](https://en.wikipedia.org/wiki/Weir).
///
/// # References
///
/// Method: `docs/methods/weir.md`, section `rectangular_weir_discharge`.
///
/// - U.S. Department of the Interior (2001), Water Measurement Manual; formula; taken from another work, locator Chapter 2, Section 9, Eqs. (2-17), (2-18), pp. 2-6 and 2-7.
/// - Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator.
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
///
/// Reading aid: [Weir](https://en.wikipedia.org/wiki/Weir).
///
/// # References
///
/// Method: `docs/methods/weir.md`, section `v_notch_weir_discharge`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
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
///
/// Reading aid: [Weir](https://en.wikipedia.org/wiki/Weir).
///
/// # References
///
/// Method: `docs/methods/weir.md`, section `broad_crested_weir_discharge`.
///
/// - U.S. Department of the Interior (2001), Water Measurement Manual; formula; taken from another work, locator Chapter 2, Discharge Equation for Broad-Crested Rectangular Weirs, Eq. (2-40), p. 21 of the chapter PDF.
/// - Chow (1959), Open-Channel Hydraulics; see-also; not read, no locator.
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
///
/// Reading aid: [Weir](https://en.wikipedia.org/wiki/Weir).
///
/// # References
///
/// Method: `docs/methods/weir.md`, section `rectangular_weir_head`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
pub fn rectangular_weir_head<T: Float>(width: T, discharge: T, cd: T, g: T) -> Result<T, Error> {
    check_positive("width", width)?;
    check_non_negative("discharge", discharge)?;
    check_positive("cd", cd)?;
    check_positive("g", g)?;
    let u = discharge * T::from_f64(3.0) / (cd * T::TWO * width * (g + g).sqrt());
    let c = u.cbrt();
    value(c * c)
}

/// Discharge `Q = cd sqrt(2g) H^(3/2) (2b/3 + 8zH/15)` over a trapezoidal notch.
/// # Usage
/// Consistent units: width/head are lengths, g is length/time², discharge is volume/time.
/// `side_slope` is horizontal/vertical per side; zero gives a rectangular weir.
/// Inputs are finite: width, caller coefficient `cd`, and `g` positive; slope and head nonnegative.
/// # Errors
/// [`Error::InvalidInput`] for invalid inputs in argument order; [`Error::NoValue`] for overflow.
/// # Examples
/// ```
/// assert!(ricemath_fluid_channel::weir::trapezoidal_weir_discharge(2.0_f64, 1.0, 0.5, 0.62, 9.81).unwrap() > 0.0);
/// ```
/// # See also
/// [`trapezoidal_weir_head`] and [`rectangular_weir_discharge`].
///
/// Reading aid: [Weir](https://en.wikipedia.org/wiki/Weir).
///
/// # References
///
/// Method: `docs/methods/weir.md`, section `trapezoidal_weir_discharge`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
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
/// # Usage
/// Domains/units match [`trapezoidal_weir_discharge`]; discharge is volume/time; returns length.
/// Zero discharge gives zero. The rectangular upper bound grows downwards to bracket the root.
/// # Errors
/// [`Error::InvalidInput`] in argument order; [`Error::NoValue`] for arithmetic/bracketing failure;
/// [`Error::NoConvergence`] if refinement exhausts the solver limit.
/// # Examples
/// ```
/// assert!(ricemath_fluid_channel::weir::trapezoidal_weir_head(2.0_f64, 1.0, 1.0, 0.62, 9.81).unwrap() > 0.0);
/// ```
/// # See also
/// [`trapezoidal_weir_discharge`], [`rectangular_weir_head`].
///
/// Reading aid: [Weir](https://en.wikipedia.org/wiki/Weir).
///
/// # References
///
/// Method: `docs/methods/weir.md`, section `trapezoidal_weir_head`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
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
/// # Usage
/// Full `angle` is finite radians in (0, pi); discharge is finite nonnegative volume/time.
/// Caller `cd` and `g` are finite positive inputs. Returns length; zero discharge gives zero.
/// # Errors
/// [`Error::InvalidInput`] in argument order; [`Error::NoValue`] for a nonfinite computed head.
/// # Examples
/// ```
/// assert!(ricemath_fluid_channel::weir::v_notch_weir_head(1.0_f64, 1.0, 0.62, 9.81).unwrap() > 0.0);
/// ```
/// # See also
/// [`v_notch_weir_discharge`], [`trapezoidal_weir_head`].
///
/// Reading aid: [Weir](https://en.wikipedia.org/wiki/Weir).
///
/// # References
///
/// Method: `docs/methods/weir.md`, section `v_notch_weir_head`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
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

// ---- Numbers with an uncertainty (`_u` and `_propagate` forms) ----

/// The range rule of an input, for the `near_limit` warning.
#[derive(Clone, Copy)]
enum Rng {
    /// Above 0 (open).
    Pos,
    /// At least 0.
    NonNeg,
    /// Above 0 and below pi (both open).
    Angle,
}

fn slope_reason(name: &str) -> &'static str {
    match name {
        "discharge" => "the slope with respect to discharge is infinite here",
        "head" => "the slope with respect to head is infinite here",
        "width" => "the slope with respect to width is infinite here",
        "angle" => "the slope with respect to angle is infinite here",
        "side_slope" => "the slope with respect to side_slope is infinite here",
        "cd" => "the slope with respect to cd is infinite here",
        _ => "the slope with respect to g is infinite here",
    }
}

/// Common part of every weir `_u` and `_propagate` form. `grad` gives the exact partial
/// derivatives (an infinite one marks a point with no slope) from the values and the plain result.
fn weir_run<T: Float, const N: usize>(
    plain: Result<T, Error>,
    v: [f64; N],
    std_dev: [T; N],
    corr: Option<&[[T; N]; N]>,
    only_used: bool,
    spec: [(&'static str, Rng); N],
    grad: fn(&[f64; N], f64) -> [f64; N],
) -> Result<Propagated<T, N>, UncertainError> {
    let plain = plain?;
    let names = spec.map(|s| s.0);
    let sd = std_dev.map(Float::to_f64);
    bad_sd(&sd, names)?;
    let r = to_f64_matrix(corr);
    if let Some(r) = &r {
        check_correlation(r)?;
    }
    let g = grad(&v, plain.to_f64());
    for ((x, name), u) in g.iter().zip(names).zip(sd) {
        if !x.is_finite() && (!only_used || u > 0.0) {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: slope_reason(name),
            }));
        }
    }
    let gs = g.map(|x| if x.is_finite() { x } else { 0.0 });
    let std = std_dev_of(&gs, &sd, r.as_ref());
    let mut warn = None;
    for ((x, u), (name, rule)) in v.iter().zip(sd).zip(spec) {
        let (lo, hi) = (x - 2.0 * u, x + 2.0 * u);
        let hit = match rule {
            Rng::Pos => lo <= 0.0,
            Rng::NonNeg => lo < 0.0,
            Rng::Angle => lo <= 0.0 || hi >= core::f64::consts::PI,
        };
        if hit {
            warn = Some(name);
            break;
        }
    }
    finish(plain, gs, std, warn)
}

fn rect_q(v: &[f64; 4], _p: f64) -> [f64; 4] {
    let [b, h, cd, g] = *v;
    let s = libm::sqrt(2.0 * g);
    let q = 2.0 / 3.0 * cd * b * s * h * libm::sqrt(h);
    [q / b, cd * b * s * libm::sqrt(h), q / cd, q / (2.0 * g)]
}

fn vnotch_q(v: &[f64; 4], _p: f64) -> [f64; 4] {
    let [a, h, cd, g] = *v;
    let s = libm::sqrt(2.0 * g);
    let (t, c) = (libm::tan(a / 2.0), libm::cos(a / 2.0));
    let h25 = h * h * libm::sqrt(h);
    let q = 8.0 / 15.0 * cd * t * s * h25;
    [
        8.0 / 15.0 * cd * s * h25 * 0.5 / (c * c),
        8.0 / 15.0 * cd * t * s * 2.5 * h * libm::sqrt(h),
        q / cd,
        q / (2.0 * g),
    ]
}

fn broad_q(v: &[f64; 4], _p: f64) -> [f64; 4] {
    let [b, h, cd, g] = *v;
    let w = h * 2.0 / 3.0;
    let q = cd * b * libm::sqrt(g) * w * libm::sqrt(w);
    [
        q / b,
        cd * b * libm::sqrt(g) * libm::sqrt(w),
        q / cd,
        q / (2.0 * g),
    ]
}

fn rect_h(v: &[f64; 4], hh: f64) -> [f64; 4] {
    let [b, q, cd, g] = *v;
    if q == 0.0 {
        return [0.0, f64::INFINITY, 0.0, 0.0];
    }
    [
        -2.0 / 3.0 * hh / b,
        2.0 / 3.0 * hh / q,
        -2.0 / 3.0 * hh / cd,
        -1.0 / 3.0 * hh / g,
    ]
}

fn vnotch_h(v: &[f64; 4], hh: f64) -> [f64; 4] {
    let [a, q, cd, g] = *v;
    if q == 0.0 {
        return [0.0, f64::INFINITY, 0.0, 0.0];
    }
    [
        -0.4 * hh / libm::sin(a),
        0.4 * hh / q,
        -0.4 * hh / cd,
        -0.2 * hh / g,
    ]
}

fn trap_q(v: &[f64; 5], _p: f64) -> [f64; 5] {
    let [b, z, h, cd, g] = *v;
    let k = cd * libm::sqrt(2.0 * g);
    let sh = libm::sqrt(h);
    let q = k * h * sh * (2.0 / 3.0 * b + 8.0 / 15.0 * z * h);
    [
        k * h * sh * 2.0 / 3.0,
        k * h * h * sh * 8.0 / 15.0,
        k * (b * sh + 4.0 / 3.0 * z * h * sh),
        q / cd,
        q / (2.0 * g),
    ]
}

/// The implicit derivative of `Q(h) = discharge`: minus the partial of `Q` over its partial in `h`.
fn trap_h(v: &[f64; 5], h: f64) -> [f64; 5] {
    let [b, z, q, cd, g] = *v;
    if q == 0.0 {
        return [0.0, 0.0, f64::INFINITY, 0.0, 0.0];
    }
    let k = cd * libm::sqrt(2.0 * g);
    let sh = libm::sqrt(h);
    let fh = k * (b * sh + 4.0 / 3.0 * z * h * sh);
    [
        -(k * h * sh * 2.0 / 3.0) / fh,
        -(k * h * h * sh * 8.0 / 15.0) / fh,
        1.0 / fh,
        -(q / cd) / fh,
        -(q / (2.0 * g)) / fh,
    ]
}

/// `rectangular_weir_discharge` with numbers that have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] number for each real input (`width, head, cd, g`), in the order of the plain call. The
/// value has the bits of the plain result. The warning `near_limit` names the first input whose
/// nominal value plus or minus 2 standard deviations leaves its range. An output whose slope is
/// infinite for an input with a standard deviation above 0 is unavailable.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its inputs;
/// [`UncertainError::Unavailable`] at a point with no slope (a discharge of 0 for a head).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::uncertain::Measured;
/// use ricemath_fluid_channel::weir::rectangular_weir_discharge_u;
/// let r = rectangular_weir_discharge_u(Measured::new(2.0_f64, 0.02).unwrap(), Measured::new(0.3, 0.003).unwrap(), Measured::new(0.62, 0.0062).unwrap(), Measured::new(9.81, 0.0981).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`rectangular_weir_discharge`] is the plain call; [`rectangular_weir_discharge_propagate`] gives the gradient.
///
/// # References
///
/// Same method as [`rectangular_weir_discharge`]; see its record.
pub fn rectangular_weir_discharge_u<T: Float>(
    width: Measured<T>,
    head: Measured<T>,
    cd: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [
        width.value().to_f64(),
        head.value().to_f64(),
        cd.value().to_f64(),
        g.value().to_f64(),
    ];
    let sd = [width.std_dev(), head.std_dev(), cd.std_dev(), g.std_dev()];
    Ok(weir_run(
        rectangular_weir_discharge(width.value(), head.value(), cd.value(), g.value()),
        v,
        sd,
        None,
        true,
        [
            ("width", Rng::Pos),
            ("head", Rng::NonNeg),
            ("cd", Rng::Pos),
            ("g", Rng::Pos),
        ],
        rect_q,
    )?
    .output)
}

/// `rectangular_weir_discharge` from arrays: standard deviations of `[width, head, cd, g]`, an optional correlation matrix, and
/// the full gradient (also of an exact input).
///
/// # Usage
///
/// The lower-level form of [`rectangular_weir_discharge_u`]. The gradient holds the partial derivative of every
/// input. An infinite slope of any input gives an unavailable result, also for an exact input.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1 or is not positive semidefinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::weir::rectangular_weir_discharge_propagate;
/// let r = rectangular_weir_discharge_propagate(2.0_f64, 0.3, 0.62, 9.81, [0.02, 0.003, 0.0062, 0.0981], None).unwrap();
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// [`rectangular_weir_discharge_u`] takes one measured number for each input.
///
/// # References
///
/// Same method as [`rectangular_weir_discharge`]; see its record.
pub fn rectangular_weir_discharge_propagate<T: Float>(
    width: T,
    head: T,
    cd: T,
    g: T,
    std_dev: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let v = [width.to_f64(), head.to_f64(), cd.to_f64(), g.to_f64()];
    weir_run(
        rectangular_weir_discharge(width, head, cd, g),
        v,
        std_dev,
        correlation,
        false,
        [
            ("width", Rng::Pos),
            ("head", Rng::NonNeg),
            ("cd", Rng::Pos),
            ("g", Rng::Pos),
        ],
        rect_q,
    )
}

/// `v_notch_weir_discharge` with numbers that have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] number for each real input (`angle, head, cd, g`), in the order of the plain call. The
/// value has the bits of the plain result. The warning `near_limit` names the first input whose
/// nominal value plus or minus 2 standard deviations leaves its range. An output whose slope is
/// infinite for an input with a standard deviation above 0 is unavailable.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its inputs;
/// [`UncertainError::Unavailable`] at a point with no slope (a discharge of 0 for a head).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::uncertain::Measured;
/// use ricemath_fluid_channel::weir::v_notch_weir_discharge_u;
/// let r = v_notch_weir_discharge_u(Measured::new(1.5_f64, 0.015).unwrap(), Measured::new(0.3, 0.003).unwrap(), Measured::new(0.58, 0.0058).unwrap(), Measured::new(9.81, 0.0981).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`v_notch_weir_discharge`] is the plain call; [`v_notch_weir_discharge_propagate`] gives the gradient.
///
/// # References
///
/// Same method as [`v_notch_weir_discharge`]; see its record.
pub fn v_notch_weir_discharge_u<T: Float>(
    angle: Measured<T>,
    head: Measured<T>,
    cd: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [
        angle.value().to_f64(),
        head.value().to_f64(),
        cd.value().to_f64(),
        g.value().to_f64(),
    ];
    let sd = [angle.std_dev(), head.std_dev(), cd.std_dev(), g.std_dev()];
    Ok(weir_run(
        v_notch_weir_discharge(angle.value(), head.value(), cd.value(), g.value()),
        v,
        sd,
        None,
        true,
        [
            ("angle", Rng::Angle),
            ("head", Rng::NonNeg),
            ("cd", Rng::Pos),
            ("g", Rng::Pos),
        ],
        vnotch_q,
    )?
    .output)
}

/// `v_notch_weir_discharge` from arrays: standard deviations of `[angle, head, cd, g]`, an optional correlation matrix, and
/// the full gradient (also of an exact input).
///
/// # Usage
///
/// The lower-level form of [`v_notch_weir_discharge_u`]. The gradient holds the partial derivative of every
/// input. An infinite slope of any input gives an unavailable result, also for an exact input.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1 or is not positive semidefinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::weir::v_notch_weir_discharge_propagate;
/// let r = v_notch_weir_discharge_propagate(1.5_f64, 0.3, 0.58, 9.81, [0.015, 0.003, 0.0058, 0.0981], None).unwrap();
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// [`v_notch_weir_discharge_u`] takes one measured number for each input.
///
/// # References
///
/// Same method as [`v_notch_weir_discharge`]; see its record.
pub fn v_notch_weir_discharge_propagate<T: Float>(
    angle: T,
    head: T,
    cd: T,
    g: T,
    std_dev: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let v = [angle.to_f64(), head.to_f64(), cd.to_f64(), g.to_f64()];
    weir_run(
        v_notch_weir_discharge(angle, head, cd, g),
        v,
        std_dev,
        correlation,
        false,
        [
            ("angle", Rng::Angle),
            ("head", Rng::NonNeg),
            ("cd", Rng::Pos),
            ("g", Rng::Pos),
        ],
        vnotch_q,
    )
}

/// `broad_crested_weir_discharge` with numbers that have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] number for each real input (`width, head, cd, g`), in the order of the plain call. The
/// value has the bits of the plain result. The warning `near_limit` names the first input whose
/// nominal value plus or minus 2 standard deviations leaves its range. An output whose slope is
/// infinite for an input with a standard deviation above 0 is unavailable.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its inputs;
/// [`UncertainError::Unavailable`] at a point with no slope (a discharge of 0 for a head).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::uncertain::Measured;
/// use ricemath_fluid_channel::weir::broad_crested_weir_discharge_u;
/// let r = broad_crested_weir_discharge_u(Measured::new(2.0_f64, 0.02).unwrap(), Measured::new(0.3, 0.003).unwrap(), Measured::new(0.85, 0.0085).unwrap(), Measured::new(9.81, 0.0981).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`broad_crested_weir_discharge`] is the plain call; [`broad_crested_weir_discharge_propagate`] gives the gradient.
///
/// # References
///
/// Same method as [`broad_crested_weir_discharge`]; see its record.
pub fn broad_crested_weir_discharge_u<T: Float>(
    width: Measured<T>,
    head: Measured<T>,
    cd: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [
        width.value().to_f64(),
        head.value().to_f64(),
        cd.value().to_f64(),
        g.value().to_f64(),
    ];
    let sd = [width.std_dev(), head.std_dev(), cd.std_dev(), g.std_dev()];
    Ok(weir_run(
        broad_crested_weir_discharge(width.value(), head.value(), cd.value(), g.value()),
        v,
        sd,
        None,
        true,
        [
            ("width", Rng::Pos),
            ("head", Rng::NonNeg),
            ("cd", Rng::Pos),
            ("g", Rng::Pos),
        ],
        broad_q,
    )?
    .output)
}

/// `broad_crested_weir_discharge` from arrays: standard deviations of `[width, head, cd, g]`, an optional correlation matrix, and
/// the full gradient (also of an exact input).
///
/// # Usage
///
/// The lower-level form of [`broad_crested_weir_discharge_u`]. The gradient holds the partial derivative of every
/// input. An infinite slope of any input gives an unavailable result, also for an exact input.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1 or is not positive semidefinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::weir::broad_crested_weir_discharge_propagate;
/// let r = broad_crested_weir_discharge_propagate(2.0_f64, 0.3, 0.85, 9.81, [0.02, 0.003, 0.0085, 0.0981], None).unwrap();
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// [`broad_crested_weir_discharge_u`] takes one measured number for each input.
///
/// # References
///
/// Same method as [`broad_crested_weir_discharge`]; see its record.
pub fn broad_crested_weir_discharge_propagate<T: Float>(
    width: T,
    head: T,
    cd: T,
    g: T,
    std_dev: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let v = [width.to_f64(), head.to_f64(), cd.to_f64(), g.to_f64()];
    weir_run(
        broad_crested_weir_discharge(width, head, cd, g),
        v,
        std_dev,
        correlation,
        false,
        [
            ("width", Rng::Pos),
            ("head", Rng::NonNeg),
            ("cd", Rng::Pos),
            ("g", Rng::Pos),
        ],
        broad_q,
    )
}

/// `rectangular_weir_head` with numbers that have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] number for each real input (`width, discharge, cd, g`), in the order of the plain call. The
/// value has the bits of the plain result. The warning `near_limit` names the first input whose
/// nominal value plus or minus 2 standard deviations leaves its range. An output whose slope is
/// infinite for an input with a standard deviation above 0 is unavailable.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its inputs;
/// [`UncertainError::Unavailable`] at a point with no slope (a discharge of 0 for a head).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::uncertain::Measured;
/// use ricemath_fluid_channel::weir::rectangular_weir_head_u;
/// let r = rectangular_weir_head_u(Measured::new(2.0_f64, 0.02).unwrap(), Measured::new(0.4, 0.004).unwrap(), Measured::new(0.62, 0.0062).unwrap(), Measured::new(9.81, 0.0981).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`rectangular_weir_head`] is the plain call; [`rectangular_weir_head_propagate`] gives the gradient.
///
/// # References
///
/// Same method as [`rectangular_weir_head`]; see its record.
pub fn rectangular_weir_head_u<T: Float>(
    width: Measured<T>,
    discharge: Measured<T>,
    cd: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [
        width.value().to_f64(),
        discharge.value().to_f64(),
        cd.value().to_f64(),
        g.value().to_f64(),
    ];
    let sd = [
        width.std_dev(),
        discharge.std_dev(),
        cd.std_dev(),
        g.std_dev(),
    ];
    Ok(weir_run(
        rectangular_weir_head(width.value(), discharge.value(), cd.value(), g.value()),
        v,
        sd,
        None,
        true,
        [
            ("width", Rng::Pos),
            ("discharge", Rng::NonNeg),
            ("cd", Rng::Pos),
            ("g", Rng::Pos),
        ],
        rect_h,
    )?
    .output)
}

/// `rectangular_weir_head` from arrays: standard deviations of `[width, discharge, cd, g]`, an optional correlation matrix, and
/// the full gradient (also of an exact input).
///
/// # Usage
///
/// The lower-level form of [`rectangular_weir_head_u`]. The gradient holds the partial derivative of every
/// input. An infinite slope of any input gives an unavailable result, also for an exact input.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1 or is not positive semidefinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::weir::rectangular_weir_head_propagate;
/// let r = rectangular_weir_head_propagate(2.0_f64, 0.4, 0.62, 9.81, [0.02, 0.004, 0.0062, 0.0981], None).unwrap();
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// [`rectangular_weir_head_u`] takes one measured number for each input.
///
/// # References
///
/// Same method as [`rectangular_weir_head`]; see its record.
pub fn rectangular_weir_head_propagate<T: Float>(
    width: T,
    discharge: T,
    cd: T,
    g: T,
    std_dev: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let v = [width.to_f64(), discharge.to_f64(), cd.to_f64(), g.to_f64()];
    weir_run(
        rectangular_weir_head(width, discharge, cd, g),
        v,
        std_dev,
        correlation,
        false,
        [
            ("width", Rng::Pos),
            ("discharge", Rng::NonNeg),
            ("cd", Rng::Pos),
            ("g", Rng::Pos),
        ],
        rect_h,
    )
}

/// `trapezoidal_weir_discharge` with numbers that have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] number for each real input (`width, side_slope, head, cd, g`), in the order of the plain call. The
/// value has the bits of the plain result. The warning `near_limit` names the first input whose
/// nominal value plus or minus 2 standard deviations leaves its range. An output whose slope is
/// infinite for an input with a standard deviation above 0 is unavailable.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its inputs;
/// [`UncertainError::Unavailable`] at a point with no slope (a discharge of 0 for a head).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::uncertain::Measured;
/// use ricemath_fluid_channel::weir::trapezoidal_weir_discharge_u;
/// let r = trapezoidal_weir_discharge_u(Measured::new(2.0_f64, 0.02).unwrap(), Measured::new(0.25, 0.0025).unwrap(), Measured::new(0.3, 0.003).unwrap(), Measured::new(0.62, 0.0062).unwrap(), Measured::new(9.81, 0.0981).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`trapezoidal_weir_discharge`] is the plain call; [`trapezoidal_weir_discharge_propagate`] gives the gradient.
///
/// # References
///
/// Same method as [`trapezoidal_weir_discharge`]; see its record.
pub fn trapezoidal_weir_discharge_u<T: Float>(
    width: Measured<T>,
    side_slope: Measured<T>,
    head: Measured<T>,
    cd: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [
        width.value().to_f64(),
        side_slope.value().to_f64(),
        head.value().to_f64(),
        cd.value().to_f64(),
        g.value().to_f64(),
    ];
    let sd = [
        width.std_dev(),
        side_slope.std_dev(),
        head.std_dev(),
        cd.std_dev(),
        g.std_dev(),
    ];
    Ok(weir_run(
        trapezoidal_weir_discharge(
            width.value(),
            side_slope.value(),
            head.value(),
            cd.value(),
            g.value(),
        ),
        v,
        sd,
        None,
        true,
        [
            ("width", Rng::Pos),
            ("side_slope", Rng::NonNeg),
            ("head", Rng::NonNeg),
            ("cd", Rng::Pos),
            ("g", Rng::Pos),
        ],
        trap_q,
    )?
    .output)
}

/// `trapezoidal_weir_discharge` from arrays: standard deviations of `[width, side_slope, head, cd, g]`, an optional correlation matrix, and
/// the full gradient (also of an exact input).
///
/// # Usage
///
/// The lower-level form of [`trapezoidal_weir_discharge_u`]. The gradient holds the partial derivative of every
/// input. An infinite slope of any input gives an unavailable result, also for an exact input.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1 or is not positive semidefinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::weir::trapezoidal_weir_discharge_propagate;
/// let r = trapezoidal_weir_discharge_propagate(2.0_f64, 0.25, 0.3, 0.62, 9.81, [0.02, 0.0025, 0.003, 0.0062, 0.0981], None).unwrap();
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// [`trapezoidal_weir_discharge_u`] takes one measured number for each input.
///
/// # References
///
/// Same method as [`trapezoidal_weir_discharge`]; see its record.
pub fn trapezoidal_weir_discharge_propagate<T: Float>(
    width: T,
    side_slope: T,
    head: T,
    cd: T,
    g: T,
    std_dev: [T; 5],
    correlation: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = [
        width.to_f64(),
        side_slope.to_f64(),
        head.to_f64(),
        cd.to_f64(),
        g.to_f64(),
    ];
    weir_run(
        trapezoidal_weir_discharge(width, side_slope, head, cd, g),
        v,
        std_dev,
        correlation,
        false,
        [
            ("width", Rng::Pos),
            ("side_slope", Rng::NonNeg),
            ("head", Rng::NonNeg),
            ("cd", Rng::Pos),
            ("g", Rng::Pos),
        ],
        trap_q,
    )
}

/// `trapezoidal_weir_head` with numbers that have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] number for each real input (`width, side_slope, discharge, cd, g`), in the order of the plain call. The
/// value has the bits of the plain result. The warning `near_limit` names the first input whose
/// nominal value plus or minus 2 standard deviations leaves its range. An output whose slope is
/// infinite for an input with a standard deviation above 0 is unavailable.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its inputs;
/// [`UncertainError::Unavailable`] at a point with no slope (a discharge of 0 for a head).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::uncertain::Measured;
/// use ricemath_fluid_channel::weir::trapezoidal_weir_head_u;
/// let r = trapezoidal_weir_head_u(Measured::new(2.0_f64, 0.02).unwrap(), Measured::new(0.25, 0.0025).unwrap(), Measured::new(0.4, 0.004).unwrap(), Measured::new(0.62, 0.0062).unwrap(), Measured::new(9.81, 0.0981).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`trapezoidal_weir_head`] is the plain call; [`trapezoidal_weir_head_propagate`] gives the gradient.
///
/// # References
///
/// Same method as [`trapezoidal_weir_head`]; see its record.
pub fn trapezoidal_weir_head_u<T: Float>(
    width: Measured<T>,
    side_slope: Measured<T>,
    discharge: Measured<T>,
    cd: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [
        width.value().to_f64(),
        side_slope.value().to_f64(),
        discharge.value().to_f64(),
        cd.value().to_f64(),
        g.value().to_f64(),
    ];
    let sd = [
        width.std_dev(),
        side_slope.std_dev(),
        discharge.std_dev(),
        cd.std_dev(),
        g.std_dev(),
    ];
    Ok(weir_run(
        trapezoidal_weir_head(
            width.value(),
            side_slope.value(),
            discharge.value(),
            cd.value(),
            g.value(),
        ),
        v,
        sd,
        None,
        true,
        [
            ("width", Rng::Pos),
            ("side_slope", Rng::NonNeg),
            ("discharge", Rng::NonNeg),
            ("cd", Rng::Pos),
            ("g", Rng::Pos),
        ],
        trap_h,
    )?
    .output)
}

/// `trapezoidal_weir_head` from arrays: standard deviations of `[width, side_slope, discharge, cd, g]`, an optional correlation matrix, and
/// the full gradient (also of an exact input).
///
/// # Usage
///
/// The lower-level form of [`trapezoidal_weir_head_u`]. The gradient holds the partial derivative of every
/// input. An infinite slope of any input gives an unavailable result, also for an exact input.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1 or is not positive semidefinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::weir::trapezoidal_weir_head_propagate;
/// let r = trapezoidal_weir_head_propagate(2.0_f64, 0.25, 0.4, 0.62, 9.81, [0.02, 0.0025, 0.004, 0.0062, 0.0981], None).unwrap();
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// [`trapezoidal_weir_head_u`] takes one measured number for each input.
///
/// # References
///
/// Same method as [`trapezoidal_weir_head`]; see its record.
pub fn trapezoidal_weir_head_propagate<T: Float>(
    width: T,
    side_slope: T,
    discharge: T,
    cd: T,
    g: T,
    std_dev: [T; 5],
    correlation: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let v = [
        width.to_f64(),
        side_slope.to_f64(),
        discharge.to_f64(),
        cd.to_f64(),
        g.to_f64(),
    ];
    weir_run(
        trapezoidal_weir_head(width, side_slope, discharge, cd, g),
        v,
        std_dev,
        correlation,
        false,
        [
            ("width", Rng::Pos),
            ("side_slope", Rng::NonNeg),
            ("discharge", Rng::NonNeg),
            ("cd", Rng::Pos),
            ("g", Rng::Pos),
        ],
        trap_h,
    )
}

/// `v_notch_weir_head` with numbers that have an uncertainty.
///
/// # Usage
///
/// One [`Measured`] number for each real input (`angle, discharge, cd, g`), in the order of the plain call. The
/// value has the bits of the plain result. The warning `near_limit` names the first input whose
/// nominal value plus or minus 2 standard deviations leaves its range. An output whose slope is
/// infinite for an input with a standard deviation above 0 is unavailable.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call refuses its inputs;
/// [`UncertainError::Unavailable`] at a point with no slope (a discharge of 0 for a head).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::uncertain::Measured;
/// use ricemath_fluid_channel::weir::v_notch_weir_head_u;
/// let r = v_notch_weir_head_u(Measured::new(1.5_f64, 0.015).unwrap(), Measured::new(0.4, 0.004).unwrap(), Measured::new(0.58, 0.0058).unwrap(), Measured::new(9.81, 0.0981).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`v_notch_weir_head`] is the plain call; [`v_notch_weir_head_propagate`] gives the gradient.
///
/// # References
///
/// Same method as [`v_notch_weir_head`]; see its record.
pub fn v_notch_weir_head_u<T: Float>(
    angle: Measured<T>,
    discharge: Measured<T>,
    cd: Measured<T>,
    g: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = [
        angle.value().to_f64(),
        discharge.value().to_f64(),
        cd.value().to_f64(),
        g.value().to_f64(),
    ];
    let sd = [
        angle.std_dev(),
        discharge.std_dev(),
        cd.std_dev(),
        g.std_dev(),
    ];
    Ok(weir_run(
        v_notch_weir_head(angle.value(), discharge.value(), cd.value(), g.value()),
        v,
        sd,
        None,
        true,
        [
            ("angle", Rng::Angle),
            ("discharge", Rng::NonNeg),
            ("cd", Rng::Pos),
            ("g", Rng::Pos),
        ],
        vnotch_h,
    )?
    .output)
}

/// `v_notch_weir_head` from arrays: standard deviations of `[angle, discharge, cd, g]`, an optional correlation matrix, and
/// the full gradient (also of an exact input).
///
/// # Usage
///
/// The lower-level form of [`v_notch_weir_head_u`]. The gradient holds the partial derivative of every
/// input. An infinite slope of any input gives an unavailable result, also for an exact input.
///
/// # Errors
///
/// As the `_u` form, and [`UncertainError::BadCorrelation`] for a matrix that is not symmetric,
/// has a diagonal other than 1 or is not positive semidefinite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_channel::weir::v_notch_weir_head_propagate;
/// let r = v_notch_weir_head_propagate(1.5_f64, 0.4, 0.58, 9.81, [0.015, 0.004, 0.0058, 0.0981], None).unwrap();
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// [`v_notch_weir_head_u`] takes one measured number for each input.
///
/// # References
///
/// Same method as [`v_notch_weir_head`]; see its record.
pub fn v_notch_weir_head_propagate<T: Float>(
    angle: T,
    discharge: T,
    cd: T,
    g: T,
    std_dev: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let v = [angle.to_f64(), discharge.to_f64(), cd.to_f64(), g.to_f64()];
    weir_run(
        v_notch_weir_head(angle, discharge, cd, g),
        v,
        std_dev,
        correlation,
        false,
        [
            ("angle", Rng::Angle),
            ("discharge", Rng::NonNeg),
            ("cd", Rng::Pos),
            ("g", Rng::Pos),
        ],
        vnotch_h,
    )
}

#[rustfmt::skip]
#[path = "generated/weir.rs"]
mod forms;
pub use forms::*;
