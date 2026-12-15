//! Optional batch dispatch. A thread-local test hook can force scalar lanes.
use crate::{Error, Float};

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(all(test, feature = "std"))]
std::thread_local! {
    static FORCE_SCALAR: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

pub(crate) fn available() -> bool {
    #[cfg(all(test, feature = "std"))]
    let forced = FORCE_SCALAR.get();
    #[cfg(not(all(test, feature = "std")))]
    let forced = false;
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    let present = std::is_x86_feature_detected!("avx2");
    #[cfg(target_arch = "aarch64")]
    let present = true;
    #[cfg(not(any(target_arch = "aarch64", all(target_arch = "x86_64", feature = "std"))))]
    let present = false;
    present && !forced
}

pub(crate) fn run<T: Float>(
    inputs: [&[T]; 4],
    output: &mut [Result<T, Error>],
    broad: bool,
    scalar: fn(T, T, T, T) -> Result<T, Error>,
) {
    #[cfg(target_arch = "x86_64")]
    if available() {
        // SAFETY: available checked AVX2 support, including operating system support.
        unsafe { x86_64::run(inputs, output, broad, scalar) };
        return;
    }
    #[cfg(target_arch = "aarch64")]
    if available() {
        // SAFETY: NEON is part of every ARM64 target.
        unsafe { aarch64::run(inputs, output, broad, scalar) };
        return;
    }
    for (i, out) in output.iter_mut().enumerate() {
        if let [Some(&w), Some(&h), Some(&c), Some(&g)] = inputs.map(|s| s.get(i)) {
            *out = scalar(w, h, c, g);
        }
    }
    let _ = broad;
}

#[cfg(test)]
#[cfg(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[path = "../../tests/batch.rs"]
mod reference_tests;

#[cfg(test)]
#[cfg(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn forced_scalar() {
    FORCE_SCALAR.set(true);
    assert_eq!(crate::batch_kernel(), "scalar");
    reference_tests::check_functions::<f64>();
    reference_tests::check_functions::<f32>();
    FORCE_SCALAR.set(false);
}
