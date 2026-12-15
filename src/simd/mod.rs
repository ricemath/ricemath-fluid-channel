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

#[cfg(all(test, feature = "std", target_arch = "aarch64"))]
#[test]
fn forced_scalar() {
    fn check<T: Float>() {
        let mut heads = [T::ONE; 65];
        for (head, value) in heads.iter_mut().zip([
            T::ZERO,
            -T::ZERO,
            T::MIN_POSITIVE * T::EPSILON,
            T::MAX,
            T::from_f64(f64::NAN),
            -T::ONE,
        ]) {
            *head = value;
        }
        let ones = [T::ONE; 65];
        let mut output = [Ok(T::ZERO); 65];
        for broad in [false, true] {
            let scalar = if broad {
                crate::broad_crested_weir_discharge
            } else {
                crate::rectangular_weir_discharge
            };
            if broad {
                crate::broad_crested_weir_discharge_batch(&ones, &heads, &ones, &ones, &mut output)
            } else {
                crate::rectangular_weir_discharge_batch(&ones, &heads, &ones, &ones, &mut output)
            }
            .unwrap();
            for (got, head) in output.iter().zip(heads) {
                match (*got, scalar(T::ONE, head, T::ONE, T::ONE)) {
                    (Ok(got), Ok(want)) => {
                        assert_eq!(got.to_f64().to_bits(), want.to_f64().to_bits());
                    }
                    (got, want) => assert_eq!(got, want),
                }
            }
        }
    }
    // Given ARM64, when scalar dispatch is forced, then bits and errors still match.
    FORCE_SCALAR.set(true);
    assert_eq!(crate::batch_kernel(), "scalar");
    check::<f64>();
    check::<f32>();
    FORCE_SCALAR.set(false);
    assert_eq!(crate::batch_kernel(), "neon");
}
