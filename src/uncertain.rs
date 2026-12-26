//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! A plain call does not use this module. A `_u` function takes one [`Measured`] number
//! (value, standard deviation) for each real input, in the order of the plain function, and
//! gives an [`Uncertain`] result. The variance of an output is the sum over `i` and `j` of
//! `g[i] g[j] u[i] u[j] r[i][j]` (`g` the partial derivatives, `u` the standard deviations,
//! `r` the correlation matrix, the identity when none is given).
//!
//! The types `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are the
//! shared types of the ricemath-core crate, so the ricemath libraries use one measured-value type.

use core::fmt;

use crate::error::Error;
#[cfg(all(not(feature = "std"), not(test)))]
use crate::float::Float;

pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

/// Why an uncertain call gave no result.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN (`input` is empty when unknown).
    BadStdDev {
        /// The name of the input.
        input: &'static str,
    },
    /// The correlation matrix is not symmetric, has a diagonal other than 1, or is not
    /// positive semidefinite.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call refused its inputs.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<num_core::measured::UncertainError> for UncertainError {
    /// Keeps the input name or the reason of the shared error.
    fn from(e: num_core::measured::UncertainError) -> Self {
        use num_core::measured::UncertainError as Shared;
        match e {
            Shared::BadStdDev { input } => Self::BadStdDev { input },
            Shared::BadCorrelation { reason } => Self::BadCorrelation { reason },
            Shared::Unavailable(u) => Self::Unavailable(u),
            // The shared enum is non-exhaustive; a later variant is a bad standard deviation
            // with no input name until this library maps it.
            _ => Self::BadStdDev { input: "" },
        }
    }
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output: the output and the full gradient.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivative with respect to each input, also of an exact input.
    pub gradient: [T; N],
}

/// The entry `(i, j)` of a matrix (NaN outside it).
fn at<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(f64::NAN)
}

/// Sets the entry `(i, j)` of a matrix.
fn put<const N: usize>(m: &mut [[f64; N]; N], i: usize, j: usize, v: f64) {
    if let Some(cell) = m.get_mut(i).and_then(|row| row.get_mut(j)) {
        *cell = v;
    }
}

/// Checks a correlation matrix: finite, symmetric, unit diagonal, positive semidefinite.
pub(crate) fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    const TOL: f64 = 1e-12;
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        for j in 0..N {
            if !at(r, i, j).is_finite() {
                return bad("is not finite");
            }
            if (at(r, i, j) - at(r, j, i)).abs() > TOL {
                return bad("is not symmetric");
            }
        }
        if (at(r, i, i) - 1.0).abs() > TOL {
            return bad("has a diagonal other than 1");
        }
    }
    // Cholesky factor with a zero pivot allowed (semidefinite).
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = at(r, j, j);
        for k in 0..j {
            d -= at(&l, j, k) * at(&l, j, k);
        }
        if d < -1e-9 {
            return bad("is not positive semidefinite");
        }
        let pivot = if d > 1e-9 { d.sqrt() } else { 0.0 };
        put(&mut l, j, j, pivot);
        for i in (j + 1)..N {
            let mut s = at(r, i, j);
            for k in 0..j {
                s -= at(&l, i, k) * at(&l, j, k);
            }
            if pivot == 0.0 {
                if s.abs() > 1e-9 {
                    return bad("is not positive semidefinite");
                }
            } else {
                put(&mut l, i, j, s / pivot);
            }
        }
    }
    Ok(())
}

/// The standard deviation of an output: `sqrt(sum g_i g_j u_i u_j r_ij)`. An input with
/// standard deviation 0 adds nothing (so an infinite derivative of an exact input is unused).
pub(crate) fn std_dev_of<const N: usize>(
    gradient: &[f64; N],
    std_dev: &[f64; N],
    r: Option<&[[f64; N]; N]>,
) -> f64 {
    let mut var = 0.0_f64;
    for (i, (gi, ui)) in gradient.iter().zip(std_dev).enumerate() {
        if *ui == 0.0 {
            continue;
        }
        let a = gi * ui;
        match r {
            None => var += a * a,
            Some(r) => {
                for (j, (gj, uj)) in gradient.iter().zip(std_dev).enumerate() {
                    if *uj != 0.0 {
                        var += a * gj * uj * at(r, i, j);
                    }
                }
            }
        }
    }
    var.max(0.0).sqrt()
}
