//! Validation of trapezoidal discharge and inverse weir heads.
mod common;
use ricemath_fluid_channel::weir::{
    trapezoidal_weir_discharge, trapezoidal_weir_head, v_notch_weir_head,
};
#[test]
fn zero_flow() {
    assert_eq!(
        trapezoidal_weir_discharge(2.0_f64, 1.0, 0.0, 0.62, 9.81).unwrap(),
        0.0
    );
    assert_eq!(
        trapezoidal_weir_head(2.0_f64, 1.0, 0.0, 0.62, 9.81).unwrap(),
        0.0
    );
    assert_eq!(v_notch_weir_head(1.0_f64, 0.0, 0.62, 9.81).unwrap(), 0.0);
}

use ricemath_fluid_channel::weir::{rectangular_weir_discharge, v_notch_weir_discharge};
use ricemath_fluid_channel::{Error, Float};

fn call<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "trapezoidal_weir_discharge" => trapezoidal_weir_discharge(a[0], a[1], a[2], a[3], a[4]),
        "trapezoidal_weir_head" => trapezoidal_weir_head(a[0], a[1], a[2], a[3], a[4]),
        "v_notch_weir_head" => v_notch_weir_head(a[0], a[1], a[2], a[3]),
        _ => panic!("unknown function"),
    }
}

fn replay<T: Float>(file: &str) {
    let t = common::Table::read_file(file);
    let mut counts = [(0, 0, 0); 3];
    for row in &t.rows {
        let name = &row[t.col("function")];
        let i = [
            "trapezoidal_weir_discharge",
            "trapezoidal_weir_head",
            "v_notch_weir_head",
        ]
        .iter()
        .position(|n| n == name)
        .unwrap();
        let got = call(name, &common::args::<T>(&t, row));
        let error = &row[t.col("error")];
        if error != "-" {
            assert!(common::is_error(error, &got), "{row:?}: {got:?}");
            counts[i].1 += 1;
            continue;
        }
        let y = got.unwrap().to_f64();
        let o = common::num(&row[t.col("o")]);
        let x = common::num(&row[t.col("x")]);
        let bound =
            common::num(&row[t.col("k")]) * common::eps::<T>() * common::num(&row[t.col("scale")]);
        assert!(common::within((y - o).abs(), bound), "O {row:?}: {y}");
        assert!(
            common::within((y - x).abs(), bound + (x - o).abs()),
            "X {row:?}: {y}"
        );
        counts[i].0 += 1;
        counts[i].2 += 1;
    }
    assert_eq!(counts, [(8, 3, 8); 3]);
}

#[test]
fn replay_f64() {
    replay::<f64>("../data/weir_heads.tsv");
}
#[test]
fn replay_f32() {
    replay::<f32>("../data/weir_heads_f32.tsv");
}

fn properties<T: Float>() {
    let (b, cd, g) = (T::from_f64(2.0), T::from_f64(0.62), T::from_f64(9.80665));
    let mut prev = T::ZERO;
    for h in [0.001, 0.01, 0.1, 0.3, 1.0, 3.0].map(T::from_f64) {
        let mut prev_z = T::ZERO;
        for z in [0.0, 0.25, 1.0, 100.0].map(T::from_f64) {
            let q = trapezoidal_weir_discharge(b, z, h, cd, g).unwrap();
            assert!(q > prev_z);
            prev_z = q;
            if z == T::ZERO {
                let rect = rectangular_weir_discharge(b, h, cd, g).unwrap();
                assert!(common::within(
                    (q - rect).abs().to_f64(),
                    16.0 * common::eps::<T>() * q.to_f64()
                ));
            }
            let back = trapezoidal_weir_head(b, z, q, cd, g).unwrap();
            assert!(common::within(
                (back - h).abs().to_f64(),
                64.0 * common::eps::<T>() * h.to_f64()
            ));
        }
        assert!(prev_z > prev);
        prev = prev_z;
        for angle in [T::PI / T::from_f64(3.0), T::PI * T::HALF] {
            let q = v_notch_weir_discharge(angle, h, cd, g).unwrap();
            let back = v_notch_weir_head(angle, q, cd, g).unwrap();
            assert!(common::within(
                (back - h).abs().to_f64(),
                32.0 * common::eps::<T>() * h.to_f64()
            ));
        }
    }
}
#[test]
fn route_p() {
    properties::<f64>();
    properties::<f32>();
}
