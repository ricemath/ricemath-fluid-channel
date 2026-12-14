//! Slice-based weir discharge. Each output lane holds its scalar value or error.
//! Inputs and outputs have equal lengths. Length errors leave all output untouched.
//! Evaluation uses stack chunks of at most 64 lanes and allocates nothing.

use core::fmt;

use crate::{Error, Float};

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
        write!(
            f,
            "{} length is {}, expected {}",
            self.input, self.actual, self.expected
        )
    }
}

impl core::error::Error for BatchError {}

/// The kernel used by the batch functions: `"scalar"`.
/// # Usage
/// Use this to identify the active batch implementation.
/// # Errors
/// This function does not fail.
/// # Examples
/// ```
/// assert_eq!(ricemath_fluid_channel::batch_kernel(), "scalar");
/// ```
/// # See also
/// [`rectangular_weir_discharge_batch`].
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

/// Sharp-crested rectangular weir discharge for each lane.
/// # Usage
/// Pass equally sized width, head, caller coefficient `cd`, gravity `g`, and output slices.
/// Domains and consistent units match [`crate::rectangular_weir_discharge`].
/// Empty slices succeed. Each lane preserves the scalar result bits or error.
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
        crate::rectangular_weir_discharge,
    )
}

/// Broad-crested weir discharge for each lane.
/// # Usage
/// Pass equally sized width, head, caller coefficient `cd`, gravity `g`, and output slices.
/// Domains and consistent units match [`crate::broad_crested_weir_discharge`].
/// Empty slices succeed. Each lane preserves the scalar result bits or error.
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
        crate::broad_crested_weir_discharge,
    )
}
