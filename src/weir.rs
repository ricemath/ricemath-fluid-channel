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

/// The discharge `Q = cd (2/3) sqrt(2 g) b H^(3/2)` of a sharp-crested rectangular weir.
///
/// `width` is the crest length `b` and `head` is the head `H` over the crest. `cd` is the
/// discharge coefficient of the caller and `g` is the gravitational acceleration. Units are
/// one consistent set (for example SI: m, m^3/s, m/s^2). `H^(3/2)` is `head * head.sqrt()`.
///
/// The inputs are checked in order: `width` finite and greater than 0, `head` finite and at
/// least 0, `cd` finite and greater than 0, `g` finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain; [`Error::NoValue`] when the
/// result is not a finite value of the type.
///
/// # Example
///
/// ```
/// // cd = 1, width = 1.5 m, head = 1 m, g = 2 m/s^2: Q = (2/3) * sqrt(4) * 1.5 = 2.
/// let q = ricemath_fluid_channel::weir::rectangular_weir_discharge(1.5_f64, 1.0, 1.0, 2.0)
///     .unwrap();
/// assert_eq!(q, 2.0);
/// ```
pub fn rectangular_weir_discharge<T: Float>(width: T, head: T, cd: T, g: T) -> Result<T, Error> {
    check_positive("width", width)?;
    check_non_negative("head", head)?;
    check_positive("cd", cd)?;
    check_positive("g", g)?;
    value(T::TWO / T::from_f64(3.0) * cd * width * (g + g).sqrt() * (head * head.sqrt()))
}

/// The discharge `Q = cd (8/15) sqrt(2 g) tan(angle / 2) H^(5/2)` of a sharp-crested V-notch.
///
/// `angle` is the full notch angle in radians and `head` is the head `H` over the vertex.
/// `cd` is the discharge coefficient of the caller and `g` is the gravitational acceleration.
/// Units are one consistent set (for example SI: m, m^3/s, m/s^2). `H^(5/2)` is
/// `head * head * head.sqrt()`.
///
/// The inputs are checked in order: `angle` finite and between 0 and pi (not including the
/// ends), `head` finite and at least 0, `cd` finite and greater than 0, `g` finite and
/// greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain (the name is `"angle"` when the
/// angle is not finite or is not strictly between 0 and pi); [`Error::NoValue`] when the
/// result is not a finite value of the type.
///
/// # Example
///
/// ```
/// // A right angle has tan(angle / 2) = 1. cd = 1, head = 1 m, g = 0.5 m/s^2: Q = 8/15
/// // within 1e-15.
/// let q = ricemath_fluid_channel::weir::v_notch_weir_discharge(
///     core::f64::consts::FRAC_PI_2,
///     1.0,
///     1.0,
///     0.5,
/// )
/// .unwrap();
/// assert!((q - 8.0 / 15.0).abs() < 1e-15);
/// ```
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
/// `width` is the crest length `b` and `head` is the head `H` over the crest. `cd` is the
/// discharge coefficient of the caller and `g` is the gravitational acceleration. Units are
/// one consistent set (for example SI: m, m^3/s, m/s^2). With `w = 2 H / 3`, `(2 H / 3)^(3/2)`
/// is `w * w.sqrt()`.
///
/// The inputs are checked in order: `width` finite and greater than 0, `head` finite and at
/// least 0, `cd` finite and greater than 0, `g` finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain; [`Error::NoValue`] when the
/// result is not a finite value of the type.
///
/// # Example
///
/// ```
/// // head = 1.5 m makes 2 H / 3 = 1. cd = 1, width = 2 m, g = 4 m/s^2: Q = 4.
/// let q = ricemath_fluid_channel::weir::broad_crested_weir_discharge(2.0_f64, 1.5, 1.0, 4.0)
///     .unwrap();
/// assert_eq!(q, 4.0);
/// ```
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
/// `width` is the crest length `b` and `discharge` is the discharge `Q`. `cd` is the
/// discharge coefficient of the caller and `g` is the gravitational acceleration. Units are
/// one consistent set (for example SI: m, m^3/s, m/s^2). With
/// `u = 3 Q / (2 cd b sqrt(2 g))` and `c = u.cbrt()`, `H^(2/3)` of that ratio is `c * c`.
///
/// The inputs are checked in order: `width` finite and greater than 0, `discharge` finite and
/// at least 0, `cd` finite and greater than 0, `g` finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain; [`Error::NoValue`] when the
/// result is not a finite value of the type.
///
/// # Example
///
/// ```
/// // Q = 1 m^3/s, width = 1.5 m, cd = 1, g = 0.5 m/s^2: the ratio inside the cube root is 1,
/// // so the head is 1 m.
/// let h = ricemath_fluid_channel::weir::rectangular_weir_head(1.5_f64, 1.0, 1.0, 0.5).unwrap();
/// assert_eq!(h, 1.0);
/// ```
pub fn rectangular_weir_head<T: Float>(width: T, discharge: T, cd: T, g: T) -> Result<T, Error> {
    check_positive("width", width)?;
    check_non_negative("discharge", discharge)?;
    check_positive("cd", cd)?;
    check_positive("g", g)?;
    let u = discharge * T::from_f64(3.0) / (cd * T::TWO * width * (g + g).sqrt());
    let c = u.cbrt();
    value(c * c)
}
