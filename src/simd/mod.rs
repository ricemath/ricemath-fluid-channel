//! Optional batch dispatch. A thread-local test hook can force scalar lanes.
use crate::{Error, Float};

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(all(test, feature = "std"))]
std::thread_local! {
    static FORCE_SCALAR: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

pub(crate) fn available() -> bool {
    #[cfg(all(test, feature = "std"))]
    if FORCE_SCALAR.get() {
        return false;
    }
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        std::is_x86_feature_detected!("avx2")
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
    #[cfg(target_arch = "x86_64")]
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

#[cfg(test)]
#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[path = "../../tests/batch.rs"]
mod reference_tests;

#[cfg(test)]
#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[test]
fn forced_scalar() {
    FORCE_SCALAR.set(true);
    assert_eq!(crate::batch_kernel(), "scalar");
    reference_tests::check_functions::<f64>();
    reference_tests::check_functions::<f32>();
    FORCE_SCALAR.set(false);
}
