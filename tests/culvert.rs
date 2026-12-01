//! Tests of the full-barrel culvert loss and the outlet-control headwater: fixture replay
//! (routes O, X and P) and the properties of the energy equation.

mod common;

use ricemath_fluid_channel::culvert::{
    Barrel, Culvert, culvert_full_flow_loss, culvert_outlet_control_headwater,
};
use ricemath_fluid_channel::{Error, Float};

/// The rows and the error rows of `culvert_full_flow_loss` and
/// `culvert_outlet_control_headwater`, the same in both fixture files.
const COUNTS: [(usize, usize); 2] = [(48, 24), (78, 30)];

/// `circ/<diameter>` or `box/<span>/<rise>`: each part is parsed as `f64` and converted
/// with `T::from_f64` (the error rows use `nan`, `inf` and negative values).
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

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let loss = common::replay::<T, _>("culvert_full_flow_loss", |v, a| {
        let c = Culvert {
            barrel: barrel::<T>(v),
            length: a[1],
            n: a[2],
            entrance_loss: a[3],
        };
        culvert_full_flow_loss(c, a[0], a[4], a[5])
    });
    let headwater = common::replay::<T, _>("culvert_outlet_control_headwater", |v, a| {
        let c = Culvert {
            barrel: barrel::<T>(v),
            length: a[1],
            n: a[2],
            entrance_loss: a[3],
        };
        culvert_outlet_control_headwater(c, a[0], a[4], a[5], a[6], a[7])
    });
    [
        (loss.rows, loss.error_rows),
        (headwater.rows, headwater.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

fn sample(barrel: Barrel<f64>, length: f64) -> Culvert<f64> {
    Culvert {
        barrel,
        length,
        n: 0.013,
        entrance_loss: 0.5,
    }
}

fn loss_at(barrel: Barrel<f64>, length: f64, discharge: f64) -> f64 {
    culvert_full_flow_loss(sample(barrel, length), discharge, 1.0, 9.80665).unwrap()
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
            let mut previous = 0.0;
            for (i, &discharge) in discharges.iter().enumerate() {
                let loss = loss_at(barrel, length, discharge);
                assert!(
                    i == 0 || loss > previous,
                    "{barrel:?} L={length} Q={discharge}"
                );
                previous = loss;
            }
        }
        for &discharge in &discharges {
            let mut previous = 0.0;
            for (i, &length) in lengths.iter().enumerate() {
                let loss = loss_at(barrel, length, discharge);
                assert!(
                    i == 0 || loss > previous,
                    "{barrel:?} L={length} Q={discharge}"
                );
                previous = loss;
            }
        }
    }
}

/// Route P: a barrel of length 0 loses only the entrance and the exit, `(1 + ke) V^2 / (2 g)`.
#[test]
fn zero_length_is_entrance_and_exit() {
    let ke = 0.5_f64;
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
        let culvert = Culvert {
            barrel,
            length: 0.0,
            n: 0.013,
            entrance_loss: ke,
        };
        let loss = culvert_full_flow_loss(culvert, discharge, 1.0, g).unwrap();
        let velocity = discharge / area;
        let want = (1.0 + ke) * (velocity * velocity) / (2.0 * g);
        let relative = (loss - want).abs() / want.abs();
        assert!(relative <= 1e-14, "{barrel:?} {relative}");
    }
}

/// Route P: raising the barrel slope from 0 to `S` lowers the headwater by `L S`.
#[test]
fn headwater_falls_with_slope() {
    let length = 30.0_f64;
    let slope = 0.01;
    let outlet_depth = 1.0;
    for barrel in [
        Barrel::Circular { diameter: 1.2 },
        Barrel::Box {
            span: 2.0,
            rise: 1.5,
        },
    ] {
        let culvert = sample(barrel, length);
        let flat = culvert_outlet_control_headwater(culvert, 1.0, 1.0, 9.80665, outlet_depth, 0.0)
            .unwrap();
        let sloped =
            culvert_outlet_control_headwater(culvert, 1.0, 1.0, 9.80665, outlet_depth, slope)
                .unwrap();
        assert!(
            (flat - sloped - length * slope).abs() <= 1e-12,
            "{barrel:?}"
        );
    }
}

/// Route P: no discharge gives no loss; a rise of 0 and a negative length are rejected.
#[test]
fn zero_discharge_and_rejected_inputs() {
    let barrel = Barrel::Box {
        span: 2.0_f64,
        rise: 1.5,
    };
    assert_eq!(loss_at(barrel, 30.0, 0.0).to_bits(), 0.0_f64.to_bits());
    let flat = Culvert {
        barrel: Barrel::Box {
            span: 2.0,
            rise: 0.0,
        },
        length: 30.0,
        n: 0.013,
        entrance_loss: 0.5,
    };
    assert!(matches!(
        culvert_full_flow_loss(flat, 1.0, 1.0, 9.80665),
        Err(Error::InvalidInput { name: "rise", .. })
    ));
    let negative = Culvert {
        length: -1.0,
        ..sample(barrel, 30.0)
    };
    assert!(matches!(
        culvert_full_flow_loss(negative, 1.0, 1.0, 9.80665),
        Err(Error::InvalidInput { name: "length", .. })
    ));
}

fn agree(left: f64, right: f64) {
    let diff = (left - right).abs();
    assert!(
        diff <= 16.0 * f64::from(f32::EPSILON) * right.abs(),
        "{left} vs {right}"
    );
}

/// Route P: `f32` and `f64` agree on the same `f32` inputs.
#[test]
fn f32_agrees_with_f64() {
    let diameter: f32 = 1.2;
    let span: f32 = 2.0;
    let rise: f32 = 1.5;
    let pairs = [
        (
            Barrel::Circular { diameter },
            Barrel::Circular {
                diameter: f64::from(diameter),
            },
        ),
        (
            Barrel::Box { span, rise },
            Barrel::Box {
                span: f64::from(span),
                rise: f64::from(rise),
            },
        ),
    ];
    for (narrow, wide) in pairs {
        let length: f32 = 30.0;
        let n: f32 = 0.013;
        let entrance_loss: f32 = 0.5;
        let discharge: f32 = 1.0;
        let k: f32 = 1.0;
        let g: f32 = 9.80665;
        let outlet_depth: f32 = 1.0;
        let slope: f32 = 0.01;
        let culvert_f32 = Culvert {
            barrel: narrow,
            length,
            n,
            entrance_loss,
        };
        let culvert_f64 = Culvert {
            barrel: wide,
            length: f64::from(length),
            n: f64::from(n),
            entrance_loss: f64::from(entrance_loss),
        };
        let loss_f32 = culvert_full_flow_loss(culvert_f32, discharge, k, g).unwrap();
        let loss_f64 = culvert_full_flow_loss(
            culvert_f64,
            f64::from(discharge),
            f64::from(k),
            f64::from(g),
        )
        .unwrap();
        agree(f64::from(loss_f32), loss_f64);
        let head_f32 =
            culvert_outlet_control_headwater(culvert_f32, discharge, k, g, outlet_depth, slope)
                .unwrap();
        let head_f64 = culvert_outlet_control_headwater(
            culvert_f64,
            f64::from(discharge),
            f64::from(k),
            f64::from(g),
            f64::from(outlet_depth),
            f64::from(slope),
        )
        .unwrap();
        agree(f64::from(head_f32), head_f64);
    }
}
