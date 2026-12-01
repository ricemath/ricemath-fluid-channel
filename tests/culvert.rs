//! Tests of the full-barrel culvert loss and the outlet-control headwater.

mod common;

use ricemath_fluid_channel::culvert::{
    Barrel, Culvert, culvert_full_flow_loss, culvert_outlet_control_headwater,
};
use ricemath_fluid_channel::{Error, Float};

/// Rows and error rows of the loss, then of the headwater, in both fixture files.
const COUNTS: [(usize, usize); 2] = [(48, 24), (78, 30)];

/// `circ/<diameter>` or `box/<span>/<rise>`, each part parsed as `f64` then `T::from_f64`.
fn barrel<T: Float>(v: &str) -> Barrel<T> {
    let mut parts = v.split('/');
    let kind = parts.next().unwrap_or("");
    let d: Vec<T> = parts.map(|p| T::from_f64(common::num(p))).collect();
    match (kind, d.as_slice()) {
        ("circ", &[diameter]) => Barrel::Circular { diameter },
        ("box", &[span, rise]) => Barrel::Box { span, rise },
        _ => panic!("not a barrel: {v}"),
    }
}

fn pipe<T: Float>(barrel: Barrel<T>, length: T, n: T, entrance_loss: T) -> Culvert<T> {
    Culvert {
        barrel,
        length,
        n,
        entrance_loss,
    }
}

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let loss = common::replay::<T, _>("culvert_full_flow_loss", |v, a| {
        let c = pipe(barrel(v), a[1], a[2], a[3]);
        culvert_full_flow_loss(c, a[0], a[4], a[5])
    });
    let head = common::replay::<T, _>("culvert_outlet_control_headwater", |v, a| {
        let c = pipe(barrel(v), a[1], a[2], a[3]);
        culvert_outlet_control_headwater(c, a[0], a[4], a[5], a[6], a[7])
    });
    [(loss.rows, loss.error_rows), (head.rows, head.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

fn loss_at(barrel: Barrel<f64>, length: f64, discharge: f64) -> f64 {
    culvert_full_flow_loss(pipe(barrel, length, 0.013, 0.5), discharge, 1.0, 9.80665).unwrap()
}

fn rises(values: &[f64]) {
    for pair in values.windows(2) {
        assert!(pair[0] < pair[1], "{values:?}");
    }
}

/// Route P: the loss rises strictly with the discharge and with the length.
#[test]
fn loss_rises_with_discharge_and_length() {
    let barrels = [
        Barrel::Circular { diameter: 1.2 },
        Barrel::Box {
            span: 2.0,
            rise: 1.5,
        },
    ];
    let discharges = [0.5, 1.0, 5.0];
    let lengths = [0.0, 30.0, 100.0];
    for barrel in barrels {
        for &length in &lengths {
            rises(&discharges.map(|q| loss_at(barrel, length, q)));
        }
        for &discharge in &discharges {
            rises(&lengths.map(|length| loss_at(barrel, length, discharge)));
        }
    }
}

/// Route P: length 0 is `(1 + ke) V^2 / (2 g)` within `1e-14` relative.
#[test]
fn zero_length_is_entrance_and_exit() {
    let ke = 0.5;
    let g = 9.80665;
    let discharge = 1.0;
    let diameter = 1.2;
    let span = 2.0;
    let rise = 1.5;
    let cases = [
        (
            Barrel::Circular { diameter },
            core::f64::consts::PI * 0.25 * (diameter * diameter),
        ),
        (Barrel::Box { span, rise }, span * rise),
    ];
    for (barrel, area) in cases {
        let loss = culvert_full_flow_loss(pipe(barrel, 0.0, 0.013, ke), discharge, 1.0, g).unwrap();
        let velocity = discharge / area;
        let want = (1.0 + ke) * (velocity * velocity) / (2.0 * g);
        assert!((loss - want).abs() <= 1e-14 * want.abs(), "{barrel:?}");
    }
}

/// Route P: the headwater falls by `L S` when the slope changes from 0 to `S`.
#[test]
fn headwater_falls_with_slope() {
    let length = 30.0;
    let slope = 0.01;
    for barrel in [
        Barrel::Circular { diameter: 1.2 },
        Barrel::Box {
            span: 2.0,
            rise: 1.5,
        },
    ] {
        let culvert = pipe(barrel, length, 0.013, 0.5);
        let flat = culvert_outlet_control_headwater(culvert, 1.0, 1.0, 9.80665, 1.0, 0.0).unwrap();
        let sloped =
            culvert_outlet_control_headwater(culvert, 1.0, 1.0, 9.80665, 1.0, slope).unwrap();
        assert!(
            (flat - sloped - length * slope).abs() <= 1e-12,
            "{barrel:?}"
        );
    }
}

/// Route P: a discharge of 0 loses nothing; a rise of 0 and a negative length are rejected.
#[test]
fn zero_discharge_and_rejected_inputs() {
    let barrel = Barrel::Box {
        span: 2.0,
        rise: 1.5,
    };
    assert_eq!(loss_at(barrel, 30.0, 0.0).to_bits(), 0.0_f64.to_bits());
    let flat = pipe(
        Barrel::Box {
            span: 2.0,
            rise: 0.0,
        },
        30.0,
        0.013,
        0.5,
    );
    assert!(matches!(
        culvert_full_flow_loss(flat, 1.0, 1.0, 9.80665),
        Err(Error::InvalidInput { name: "rise", .. })
    ));
    let negative = Culvert {
        length: -1.0,
        ..pipe(barrel, 30.0, 0.013, 0.5)
    };
    assert!(matches!(
        culvert_full_flow_loss(negative, 1.0, 1.0, 9.80665),
        Err(Error::InvalidInput { name: "length", .. })
    ));
}

fn widen(barrel: Barrel<f32>) -> Barrel<f64> {
    match barrel {
        Barrel::Circular { diameter } => Barrel::Circular {
            diameter: f64::from(diameter),
        },
        Barrel::Box { span, rise } => Barrel::Box {
            span: f64::from(span),
            rise: f64::from(rise),
        },
        _ => panic!("barrel"),
    }
}

fn near(got: f32, oracle: f64) {
    let diff = (f64::from(got) - oracle).abs();
    assert!(
        diff <= 16.0 * f64::from(f32::EPSILON) * oracle.abs(),
        "{got} {oracle}"
    );
}

/// Route P: `f32` agrees with `f64` on the same `f32` inputs, within `16` ulps of `f32`.
#[test]
fn f32_agrees_with_f64() {
    let diameter: f32 = 1.2;
    let span: f32 = 2.0;
    let rise: f32 = 1.5;
    for narrow in [Barrel::Circular { diameter }, Barrel::Box { span, rise }] {
        let (length, n, ke) = (30.0_f32, 0.013_f32, 0.5_f32);
        let (q, k, g, ho, slope) = (1.0_f32, 1.0_f32, 9.80665_f32, 1.0_f32, 0.01_f32);
        let c32 = pipe(narrow, length, n, ke);
        let c64 = pipe(
            widen(narrow),
            f64::from(length),
            f64::from(n),
            f64::from(ke),
        );
        near(
            culvert_full_flow_loss(c32, q, k, g).unwrap(),
            culvert_full_flow_loss(c64, f64::from(q), f64::from(k), f64::from(g)).unwrap(),
        );
        near(
            culvert_outlet_control_headwater(c32, q, k, g, ho, slope).unwrap(),
            culvert_outlet_control_headwater(
                c64,
                f64::from(q),
                f64::from(k),
                f64::from(g),
                f64::from(ho),
                f64::from(slope),
            )
            .unwrap(),
        );
    }
}
