//! Optional batch dispatch. The environment switch is a scalar test hook.
use crate::{Error, Float};

#[cfg(all(target_arch = "x86_64", feature = "std"))]
mod x86_64;

pub(crate) fn available() -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        std::is_x86_feature_detected!("avx2")
            && std::env::var_os("RICEMATH_FLUID_CHANNEL_FORCE_SCALAR").is_none()
    }
    #[cfg(not(all(target_arch = "x86_64", feature = "std")))]
    false
}

pub(crate) fn run<T: Float>(
    inputs: [&[T]; 4],
    output: &mut [Result<T, Error>],
    broad: bool,
    scalar: fn(T, T, T, T) -> Result<T, Error>,
) {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    if available() {
        // SAFETY: available checked AVX2 support, including operating system support.
        unsafe { x86_64::run(inputs, output, broad, scalar) };
        return;
    }
    for (i, out) in output.iter_mut().enumerate() {
        if let [Some(&w), Some(&h), Some(&c), Some(&g)] = inputs.map(|s| s.get(i)) {
            *out = scalar(w, h, c, g);
        }
    }
    let _ = broad;
}
