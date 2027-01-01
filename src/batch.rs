//! Slice-based weir discharge. Each output lane holds its scalar value or error.
//! Empty slices succeed; scalar bits and errors are preserved.
//! Equal lengths are checked before writing. Stack chunks hold at most 64 lanes; no allocation.

use core::fmt;

use crate::{Error, Float, broad_crested_weir_discharge, rectangular_weir_discharge};

mod kernel;

/// A slice length differs from the output length. No output has been written.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BatchError {
    /// The first input with a different length, in scalar argument order.
    pub input: &'static str,
    /// The output length required of every input.
    pub expected: usize,
    /// The length of this input.
    pub actual: usize,
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (input, actual, expected) = (self.input, self.actual, self.expected);
        write!(f, "{input} length is {actual}, expected {expected}")
    }
}

impl core::error::Error for BatchError {}

/// The active batch kernel: `"scalar"`, `"avx2"` or `"neon"`.
/// # Usage
/// Identify the active batch implementation.
/// # Errors
/// This function does not fail.
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_fluid_channel::batch_kernel()));
/// ```
/// # See also
/// [`rectangular_weir_discharge_batch`].
///
/// Reading aid: [Batch processing](https://en.wikipedia.org/wiki/Batch_processing).
///
/// # References
///
/// Method: `docs/methods/batch.md`, section `batch_kernel`.
///
/// - Source: defined or derived in the method section; no outside source is needed.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        return if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        };
    }
    "scalar"
}

/// Sharp-crested rectangular weir discharge for each lane.
/// # Usage
/// Use equally sized slices, with domains and units from [`crate::rectangular_weir_discharge`].
/// # Errors
/// Returns [`BatchError`] before writing if any input length differs from output.
/// Scalar input and arithmetic errors are stored in their output lanes; other lanes run.
/// # Examples
/// ```
/// use ricemath_fluid_channel::rectangular_weir_discharge_batch;
/// let mut output = [Ok(0.0_f64); 2];
/// rectangular_weir_discharge_batch(&[2.0, 3.0], &[0.5; 2], &[0.62; 2], &[9.81; 2], &mut output).unwrap();
/// assert!(output.iter().all(Result::is_ok));
/// ```
/// # See also
/// [`crate::rectangular_weir_discharge`], [`broad_crested_weir_discharge_batch`].
///
/// Reading aid: [Weir](https://en.wikipedia.org/wiki/Weir).
///
/// # References
///
/// Same method as [`rectangular_weir_discharge`]; see its record.
pub fn rectangular_weir_discharge_batch<T: Float>(
    width: &[T],
    head: &[T],
    cd: &[T],
    g: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(
        [width, head, cd, g],
        output,
        rectangular_weir_discharge,
        false,
    )
}

/// Broad-crested weir discharge for each lane.
/// # Usage
/// Use equally sized slices, with domains and units from [`crate::broad_crested_weir_discharge`].
/// # Errors
/// Returns [`BatchError`] before writing if any input length differs from output.
/// Scalar input and arithmetic errors are stored in their output lanes; other lanes run.
/// # Examples
/// ```
/// use ricemath_fluid_channel::broad_crested_weir_discharge_batch;
/// let mut output = [Ok(0.0_f32); 1];
/// broad_crested_weir_discharge_batch(&[2.0], &[0.5], &[0.62], &[9.81], &mut output).unwrap();
/// assert!(output[0].is_ok());
/// ```
/// # See also
/// [`crate::broad_crested_weir_discharge`], [`rectangular_weir_discharge_batch`].
///
/// Reading aid: [Weir](https://en.wikipedia.org/wiki/Weir).
///
/// # References
///
/// Same method as [`broad_crested_weir_discharge`]; see its record.
pub fn broad_crested_weir_discharge_batch<T: Float>(
    width: &[T],
    head: &[T],
    cd: &[T],
    g: &[T],
    output: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    kernel::run(
        [width, head, cd, g],
        output,
        broad_crested_weir_discharge,
        true,
    )
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
