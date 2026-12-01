//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its physical domain (for example a
    /// width of 0, a negative discharge, or a depth above the diameter of a circular section).
    InvalidInput {
        /// The name of the argument or of the section dimension (`"depth"`, `"width"`, ...).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The input is valid, but it is outside the range of the method (design point C3 of
    /// `PLAN.md`; for example a standard step against the direction of the flow).
    OutOfRange {
        /// The name of the argument that is outside the range.
        name: &'static str,
        /// The range of the method.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example a
    /// result above the largest value of the type, or a discharge above the largest
    /// discharge of a circular section).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// The bracketing solver of an inverse function did not meet its stop rule within its
    /// step limit.
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::OutOfRange { name, reason } => write!(f, "out of range {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// Checks that `v` is finite (name `name`, reason "must be finite").
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

/// Checks that `v` is finite and at least 0.
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_finite(name, v)?;
    if v >= T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be at least 0",
        })
    }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_non_negative(name, v)?;
    if v > T::ZERO {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be greater than 0",
        })
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (design point C3: a result above
/// the largest value of the type).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, check_non_negative, check_positive, value};

    #[test]
    fn checks() {
        assert_eq!(check_finite("v0", -1e300_f64), Ok(()));
        assert!(matches!(
            check_finite("v0", f32::NEG_INFINITY),
            Err(Error::InvalidInput { name: "v0", .. })
        ));
        assert_eq!(check_non_negative("discharge", 0.0_f64), Ok(()));
        assert_eq!(check_non_negative("discharge", -0.0_f32), Ok(()));
        for bad in [-1e-300, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_non_negative("discharge", bad),
                Err(Error::InvalidInput {
                    name: "discharge",
                    ..
                })
            ));
        }
        assert_eq!(check_positive("width", 1e-30_f32), Ok(()));
        assert!(matches!(
            check_positive("width", 0.0_f64),
            Err(Error::InvalidInput { name: "width", .. })
        ));
    }

    #[test]
    fn value_checks() {
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "depth",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input depth: x");
        assert_eq!(
            Error::OutOfRange {
                name: "dx",
                reason: "r"
            }
            .to_string(),
            "out of range dx: r"
        );
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
