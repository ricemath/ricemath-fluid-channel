//! Batch dispatch and scalar lanes. Scalar calls preserve the reference operation order.
use super::BatchError;
use crate::{Error, Float};

pub(super) fn run<T: Float>(
    inputs: [&[T]; 4],
    output: &mut [Result<T, Error>],
    scalar: fn(T, T, T, T) -> Result<T, Error>,
    broad: bool,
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
    let _ = broad;
    let mut lanes = [Ok(T::ZERO); 64];
    let mut chunks = inputs.map(|input| input.chunks(64));
    for chunk in output.chunks_mut(64) {
        let [w, h, c, g] = chunks.each_mut().map(|input| input.next().unwrap_or(&[]));
        #[cfg(feature = "simd")]
        if crate::simd::available() {
            crate::simd::run([w, h, c, g], chunk, broad, scalar);
            continue;
        }
        for (lane, (((&w, &h), &c), &g)) in lanes.iter_mut().zip(w.iter().zip(h).zip(c).zip(g)) {
            *lane = scalar(w, h, c, g);
        }
        for (out, lane) in chunk.iter_mut().zip(lanes) {
            *out = lane;
        }
    }
    Ok(())
}
