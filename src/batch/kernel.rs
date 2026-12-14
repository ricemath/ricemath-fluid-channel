//! Scalar lane kernel. Calling the scalar definition preserves operation order.
use super::BatchError;
use crate::{Error, Float};

pub(super) fn run<T: Float>(
    inputs: [&[T]; 4],
    output: &mut [Result<T, Error>],
    scalar: fn(T, T, T, T) -> Result<T, Error>,
) -> Result<(), BatchError> {
    for (input, name) in inputs.iter().zip(["width", "head", "cd", "g"]) {
        if input.len() != output.len() {
            return Err(BatchError {
                input: name,
                expected: output.len(),
                actual: input.len(),
            });
        }
    }
    let mut lanes = [Ok(T::ZERO); 64];
    for (chunk_index, chunk) in output.chunks_mut(64).enumerate() {
        for (i, lane) in lanes[..chunk.len()].iter_mut().enumerate() {
            let at = chunk_index * 64 + i;
            *lane = scalar(inputs[0][at], inputs[1][at], inputs[2][at], inputs[3][at]);
        }
        chunk.copy_from_slice(&lanes[..chunk.len()]);
    }
    Ok(())
}
