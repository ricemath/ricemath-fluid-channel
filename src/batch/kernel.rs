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
    let [width, head, cd, g] = inputs;
    for ((((w, h), c), gravity), chunk) in width
        .chunks(64)
        .zip(head.chunks(64))
        .zip(cd.chunks(64))
        .zip(g.chunks(64))
        .zip(output.chunks_mut(64))
    {
        for (lane, (((&w, &h), &c), &gravity)) in
            lanes.iter_mut().zip(w.iter().zip(h).zip(c).zip(gravity))
        {
            *lane = scalar(w, h, c, gravity);
        }
        for (out, lane) in chunk.iter_mut().zip(lanes) {
            *out = lane;
        }
    }
    Ok(())
}
