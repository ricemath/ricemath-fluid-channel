//! Batch lanes preserve scalar results and reject lengths before writing.
mod common;

use ricemath_fluid_channel::{
    BatchError, Error, Float, batch_kernel, broad_crested_weir_discharge,
    broad_crested_weir_discharge_batch, rectangular_weir_discharge,
    rectangular_weir_discharge_batch,
};

type Scalar<T> = fn(T, T, T, T) -> Result<T, Error>;
type Batch<T> = fn(&[T], &[T], &[T], &[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

pub(crate) trait Bits: Float {
    fn bits(self) -> u64;
}
impl Bits for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}
impl Bits for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}

fn same<T: Bits>(got: Result<T, Error>, want: Result<T, Error>) {
    match (got, want) {
        (Ok(a), Ok(b)) => assert_eq!(a.bits(), b.bits()),
        (a, b) => assert_eq!(a, b),
    }
}

fn check<T: Bits>(name: &str, scalar: Scalar<T>, batch: Batch<T>) {
    // Given oracle rows, when batches run, then routes O, X and P still hold.
    common::replay::<T, _>(name, |_, a| {
        let mut output = [Ok(T::ZERO)];
        batch(&a[0..1], &a[1..2], &a[2..3], &a[3..4], &mut output).unwrap();
        same(output[0], scalar(a[0], a[1], a[2], a[3]));
        output[0]
    });
    let table = common::Table::read::<T>();
    let rows: Vec<_> = table.rows.iter().filter(|r| r[0] == name).collect();
    for count in [0, 1, 2, 3, 4, 5, 7, 8, 9, 63, 64, 65, 200] {
        let inputs: [Vec<T>; 4] = core::array::from_fn(|column| {
            (0..count)
                .map(|i| common::args::<T>(&table, rows[i % rows.len()])[column])
                .collect()
        });
        let mut output = vec![Ok(T::ZERO); count];
        batch(&inputs[0], &inputs[1], &inputs[2], &inputs[3], &mut output).unwrap();
        for (i, got) in output.iter().enumerate() {
            same(
                *got,
                scalar(inputs[0][i], inputs[1][i], inputs[2][i], inputs[3][i]),
            );
        }
    }
    // Given one bad lane, when evaluated, then its neighbours still succeed.
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let mut input = [T::ONE; 65];
        input[32] = T::from_f64(bad);
        let mut output = [Ok(T::ZERO); 65];
        let ones = [T::ONE; 65];
        batch(&input, &ones, &ones, &ones, &mut output).unwrap();
        for (i, got) in output.iter().enumerate() {
            same(*got, scalar(input[i], T::ONE, T::ONE, T::ONE));
            assert_eq!(got.is_err(), i == 32);
        }
    }
    check_extremes(scalar, batch);
    // Given any wrong length, when called, then all output remains untouched.
    for field in 0..5 {
        for length in [0, 1, 3] {
            let mut inputs = core::array::from_fn::<_, 4, _>(|_| vec![T::ONE; 2]);
            let mut output = vec![Ok(T::from_f64(-7.0)); 2];
            if field == 4 {
                output.resize(length, Ok(T::from_f64(-7.0)));
            } else {
                inputs[field].resize(length, T::ONE);
            }
            let before = output.clone();
            let err =
                batch(&inputs[0], &inputs[1], &inputs[2], &inputs[3], &mut output).unwrap_err();
            assert_eq!(err.input, ["width", "head", "cd", "g", "width"][field]);
            assert_eq!(err.expected, output.len());
            assert_eq!(err.actual, inputs[if field == 4 { 0 } else { field }].len());
            assert_eq!(output, before);
            assert!(err.to_string().contains(err.input));
        }
    }
}

fn check_extremes<T: Bits>(scalar: Scalar<T>, batch: Batch<T>) {
    // Given extreme and mixed inputs, when vector chunks run, then scalar bits and errors hold.
    let edge = [
        0.0,
        -0.0,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        f64::from(f32::from_bits(1)),
        f64::from(f32::MIN_POSITIVE),
        f64::from(f32::MAX),
        f64::MAX,
        f64::NEG_INFINITY,
        f64::NAN,
        1.0,
        -1.0,
    ];
    for field in 0..4 {
        let mut inputs: [Vec<T>; 4] = core::array::from_fn(|_| vec![T::ONE; edge.len()]);
        inputs[field] = edge.map(T::from_f64).to_vec();
        let mut output = vec![Ok(T::ZERO); edge.len()];
        batch(&inputs[0], &inputs[1], &inputs[2], &inputs[3], &mut output).unwrap();
        for (i, got) in output.iter().enumerate() {
            same(
                *got,
                scalar(inputs[0][i], inputs[1][i], inputs[2][i], inputs[3][i]),
            );
        }
    }
    let mut state = 1_u64;
    let inputs: [Vec<T>; 4] = core::array::from_fn(|_| {
        (0..4097)
            .map(|i| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                T::from_f64(if i < edge.len() {
                    edge[i]
                } else {
                    f64::from_bits(state)
                })
            })
            .collect()
    });
    let mut output = vec![Ok(T::ZERO); inputs[0].len()];
    batch(&inputs[0], &inputs[1], &inputs[2], &inputs[3], &mut output).unwrap();
    for (i, got) in output.iter().enumerate() {
        same(
            *got,
            scalar(inputs[0][i], inputs[1][i], inputs[2][i], inputs[3][i]),
        );
    }
}

pub(crate) fn check_functions<T: Bits>() {
    check::<T>(
        "rectangular_weir_discharge",
        rectangular_weir_discharge,
        rectangular_weir_discharge_batch,
    );
    check::<T>(
        "broad_crested_weir_discharge",
        broad_crested_weir_discharge,
        broad_crested_weir_discharge_batch,
    );
}

#[test]
fn fixture_bits_errors_and_lengths() {
    let expected = if cfg!(all(feature = "simd", target_arch = "aarch64")) {
        "neon"
    } else {
        "scalar"
    };
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    let mut expected = expected;
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") {
        expected = "avx2";
    }
    assert_eq!(batch_kernel(), expected);
    check_functions::<f64>();
    check_functions::<f32>();
}
