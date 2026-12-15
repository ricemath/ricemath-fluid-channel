//! NEON products in scalar order, with separate multiplies and no fused operations.
//! Square roots use the Float libm path. Vectors hold two f64 or four f32 lanes.
use crate::error::{check_non_negative, check_positive, value};
use crate::{Error, Float};
use core::arch::aarch64::{vld1q_f32, vld1q_f64, vmulq_f32, vmulq_f64, vst1q_f32, vst1q_f64};

// Float is sealed to f32 and f64. Its mantissa size identifies the memory layout.
macro_rules! products {
    ($name:ident, $load:ident, $mul:ident, $store:ident) => {
        #[target_feature(enable = "neon")]
        unsafe fn $name<T: Float>(factors: &[[T; 4]], result: &mut [T; 4]) {
            let mut vectors = factors.iter().map(|a| {
                // SAFETY: four T values fit a vector; the caller selects T's layout.
                unsafe { $load(a.as_ptr().cast()) }
            });
            if let Some(mut product) = vectors.next() {
                for factor in vectors {
                    product = $mul(product, factor);
                }
                // SAFETY: result holds four T values, at least one vector.
                unsafe { $store(result.as_mut_ptr().cast(), product) };
            }
        }
    };
}
products!(products64, vld1q_f64, vmulq_f64, vst1q_f64);
products!(products32, vld1q_f32, vmulq_f32, vst1q_f32);

#[target_feature(enable = "neon")]
pub(super) unsafe fn run<T: Float>(
    inputs: [&[T]; 4],
    output: &mut [Result<T, Error>],
    broad: bool,
    scalar: fn(T, T, T, T) -> Result<T, Error>,
) {
    let size = if T::MANTISSA_DIGITS == 24 { 4 } else { 2 };
    let mut chunks = inputs.map(|s| s.chunks_exact(size));
    let mut out_chunks = output.chunks_exact_mut(size);
    for out in &mut out_chunks {
        let [w, h, c, g] = chunks.each_mut().map(|s| s.next().unwrap_or(&[]));
        let mut factors = [[T::ONE; 4]; 5];
        for (i, (((&w, &h), &c), &g)) in w.iter().zip(h).zip(c).zip(g).enumerate() {
            let terms = if broad {
                let depth = h * T::TWO / T::from_f64(3.0);
                [c, w, g.sqrt(), depth * depth.sqrt(), T::ONE]
            } else {
                [
                    T::TWO / T::from_f64(3.0),
                    c,
                    w,
                    (g + g).sqrt(),
                    h * h.sqrt(),
                ]
            };
            for (factor, term) in factors.iter_mut().zip(terms) {
                if let Some(lane) = factor.get_mut(i) {
                    *lane = term;
                }
            }
        }
        let mut results = [T::ZERO; 4];
        if T::MANTISSA_DIGITS == 24 {
            // SAFETY: Float is sealed; 24 mantissa bits selects f32, and NEON is enabled.
            unsafe {
                products32(
                    factors.get(..if broad { 4 } else { 5 }).unwrap_or(&[]),
                    &mut results,
                );
            };
        } else {
            // SAFETY: the other sealed type is f64, and NEON is enabled.
            unsafe {
                products64(
                    factors.get(..if broad { 4 } else { 5 }).unwrap_or(&[]),
                    &mut results,
                );
            };
        }
        for (i, lane) in out.iter_mut().enumerate() {
            if let [Some(&w), Some(&h), Some(&c), Some(&g), Some(&result)] =
                [w.get(i), h.get(i), c.get(i), g.get(i), results.get(i)]
            {
                *lane = check_positive("width", w)
                    .and_then(|()| check_non_negative("head", h))
                    .and_then(|()| check_positive("cd", c))
                    .and_then(|()| check_positive("g", g))
                    .and_then(|()| value(result));
            }
        }
    }
    let [w, h, c, g] = chunks.map(|chunk| chunk.remainder());
    for (lane, (((&w, &h), &c), &g)) in out_chunks
        .into_remainder()
        .iter_mut()
        .zip(w.iter().zip(h).zip(c).zip(g))
    {
        *lane = scalar(w, h, c, g);
    }
}
