//! AVX2 products in scalar order. Square roots still use the Float libm path.
use crate::error::{check_non_negative, check_positive, value};
use crate::{Error, Float};
use core::arch::x86_64::{
    _mm256_loadu_pd, _mm256_loadu_ps, _mm256_mul_pd, _mm256_mul_ps, _mm256_storeu_pd,
    _mm256_storeu_ps,
};

// Float is sealed to f32 and f64. Its mantissa size identifies the memory layout.
macro_rules! products {
    ($name:ident, $load:ident, $mul:ident, $store:ident) => {
        #[target_feature(enable = "avx2")]
        unsafe fn $name<T: Float>(factors: &[[T; 8]], result: &mut [T; 8]) {
            let mut vectors = factors.iter().map(|a| {
                // SAFETY: each array has eight T values; the caller selects T's vector width.
                unsafe { $load(a.as_ptr().cast()) }
            });
            if let Some(mut product) = vectors.next() {
                for factor in vectors {
                    product = $mul(product, factor);
                }
                // SAFETY: result holds eight T values, enough for either selected vector.
                unsafe { $store(result.as_mut_ptr().cast(), product) };
            }
        }
    };
}
products!(products64, _mm256_loadu_pd, _mm256_mul_pd, _mm256_storeu_pd);
products!(products32, _mm256_loadu_ps, _mm256_mul_ps, _mm256_storeu_ps);

#[target_feature(enable = "avx2")]
pub(super) unsafe fn run<T: Float>(
    inputs: [&[T]; 4],
    output: &mut [Result<T, Error>],
    broad: bool,
    scalar: fn(T, T, T, T) -> Result<T, Error>,
) {
    let size = if T::MANTISSA_DIGITS == 24 { 8 } else { 4 };
    let mut chunks = inputs.map(|s| s.chunks_exact(size));
    let mut out_chunks = output.chunks_exact_mut(size);
    for out in &mut out_chunks {
        let [w, h, c, g] = chunks.each_mut().map(|s| s.next().unwrap_or(&[]));
        let mut factors = [[T::ONE; 8]; 5];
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
        let mut results = [T::ZERO; 8];
        if T::MANTISSA_DIGITS == 24 {
            // SAFETY: Float is sealed; 24 mantissa bits selects f32, and AVX2 is enabled.
            unsafe {
                products32(
                    factors.get(..if broad { 4 } else { 5 }).unwrap_or(&[]),
                    &mut results,
                );
            };
        } else {
            // SAFETY: the other sealed type is f64, and AVX2 is enabled.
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
