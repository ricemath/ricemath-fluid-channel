//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! A plain call does not use this module. A `_u` function takes one [`Measured`] number
//! (value, standard deviation) for each real input, in the order of the plain function, and
//! gives an [`Uncertain`] result. The variance of an output is the sum over `i` and `j` of
//! `g[i] g[j] u[i] u[j] r[i][j]` (`g` the partial derivatives, `u` the standard deviations,
//! `r` the correlation matrix, the identity when none is given).

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// A measured number: a value and its standard deviation (in the unit of the value; for a
/// temperature a difference).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A measured number. The value is not checked here: the function that receives it
    /// checks its range, as the plain call does.
    ///
    /// # Usage
    ///
    /// Give the standard deviation in the unit of the value. Use [`Measured::exact`] for a
    /// number without uncertainty.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_channel::uncertain::Measured;
    /// let depth = Measured::new(1.5_f64, 0.01).unwrap();
    /// assert_eq!((depth.value(), depth.std_dev()), (1.5, 0.01));
    /// assert!(Measured::new(1.5_f64, -1.0).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::exact`] makes a number with standard deviation 0.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md`, section `measurednew`.
    ///
    /// - Source: defined or derived in the method section; no outside source is needed.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number (standard deviation 0).
    ///
    /// # Usage
    ///
    /// Use it for an input that has no uncertainty, such as a fixed dimension.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_channel::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`] checks a standard deviation.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md`, section `measuredexact`.
    ///
    /// - Source: defined or derived in the method section; no outside source is needed.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }
}

impl<T: Copy> Measured<T> {
    /// The value.
    ///
    /// # Usage
    ///
    /// Reads the value that was given to [`Measured::new`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_channel::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::std_dev`] reads the standard deviation.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md`, section `measured-accessors`.
    ///
    /// - Source: defined or derived in the method section; no outside source is needed.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Reads the standard deviation that was given to [`Measured::new`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_channel::uncertain::Measured;
    /// assert_eq!(Measured::new(2.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::value`] reads the value.
    ///
    /// # References
    ///
    /// Method: `docs/methods/uncertain.md`, section `measured-accessors`.
    ///
    /// - Source: defined or derived in the method section; no outside source is needed.
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations leaves the range of an input.
    NearLimit,
}

/// A warning about one input. The result is complete; the warning is never a failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "near_limit: {}", self.input)
    }
}

/// A result with its standard deviation and an optional warning.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value (the same bits as the plain result).
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// The warning, if any.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        match self.warning {
            Some(w) => write!(f, " (warning: {w})"),
            None => Ok(()),
        }
    }
}

/// An output that has no correct standard deviation, with the reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unavailable {
    /// Why.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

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
