//! Tests of the weir discharge and the rectangular weir head: the replay of every fixture row
//! with the routes O, X and P, and properties of the weir relations.

mod common;

use ricemath_fluid_channel::weir::{
    broad_crested_weir_discharge, rectangular_weir_discharge, rectangular_weir_head,
    v_notch_weir_discharge,
};
use ricemath_fluid_channel::{Error, Float};

/// The rows and the error rows of each function, the same in both fixture files.
/// Order: rectangular discharge, V-notch, broad-crested, rectangular head.
const COUNTS: [(usize, usize); 4] = [(25, 15), (32, 16), (25, 15), (23, 15)];

fn replay_all<T: Float>() -> [(usize, usize); 4] {
    let rectangular = common::replay::<T, _>("rectangular_weir_discharge", |_, a| {
        rectangular_weir_discharge(a[0], a[1], a[2], a[3])
    });
    let notch = common::replay::<T, _>("v_notch_weir_discharge", |_, a| {
        v_notch_weir_discharge(a[0], a[1], a[2], a[3])
    });
    let broad = common::replay::<T, _>("broad_crested_weir_discharge", |_, a| {
        broad_crested_weir_discharge(a[0], a[1], a[2], a[3])
    });
    let head = common::replay::<T, _>("rectangular_weir_head", |_, a| {
        rectangular_weir_head(a[0], a[1], a[2], a[3])
    });
    [
        (rectangular.rows, rectangular.error_rows),
        (notch.rows, notch.error_rows),
        (broad.rows, broad.error_rows),
        (head.rows, head.error_rows),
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

/// Route P: each discharge rises strictly with the head.
#[test]
fn discharge_rises_with_head() {
    let (width, cd, g) = (2.0_f64, 0.62, 9.80665);
    let angle = core::f64::consts::FRAC_PI_3;
    let mut previous: Option<[f64; 3]> = None;
    for head in [0.01, 0.1, 1.0, 3.0] {
        let now = [
            rectangular_weir_discharge(width, head, cd, g).unwrap(),
            v_notch_weir_discharge(angle, head, cd, g).unwrap(),
            broad_crested_weir_discharge(width, head, cd, g).unwrap(),
        ];
        if let Some(before) = previous {
            assert!(
                now[0] > before[0] && now[1] > before[1] && now[2] > before[2],
                "{head}"
            );
        }
        previous = Some(now);
    }
}

/// Route P: the head of a rectangular discharge is the head that produced it.
#[test]
fn rectangular_head_round_trip() {
    let (width, cd, g) = (1.25_f64, 0.62, 9.80665);
    for head in [0.01, 0.3, 2.0] {
        let discharge = rectangular_weir_discharge(width, head, cd, g).unwrap();
        let back = rectangular_weir_head(width, discharge, cd, g).unwrap();
        let relative = (back - head).abs() / head;
        assert!(relative <= 1e-14, "{head} -> {back} ({relative:e})");
    }
}

/// Route P: doubling `cd` or the crest width doubles the discharge.
#[test]
fn discharge_scales_with_cd_and_width() {
    let (width, head, cd, g) = (1.5_f64, 0.25, 0.625, 8.0);
    let angle = 1.2_f64;
    let rectangular = rectangular_weir_discharge(width, head, cd, g).unwrap();
    let notch = v_notch_weir_discharge(angle, head, cd, g).unwrap();
    let broad = broad_crested_weir_discharge(width, head, cd, g).unwrap();
    assert!(common::close(
        rectangular_weir_discharge(width, head, cd * 2.0, g).unwrap(),
        rectangular * 2.0,
        4.0
    ));
    assert!(common::close(
        v_notch_weir_discharge(angle, head, cd * 2.0, g).unwrap(),
        notch * 2.0,
        4.0
    ));
    assert!(common::close(
        broad_crested_weir_discharge(width, head, cd * 2.0, g).unwrap(),
        broad * 2.0,
        4.0
    ));
    assert!(common::close(
        rectangular_weir_discharge(width * 2.0, head, cd, g).unwrap(),
        rectangular * 2.0,
        4.0
    ));
    assert!(common::close(
        broad_crested_weir_discharge(width * 2.0, head, cd, g).unwrap(),
        broad * 2.0,
        4.0
    ));
}

/// Route P: a right-angled V-notch has `tan(angle / 2) = 1`.
#[test]
fn v_notch_at_a_right_angle() {
    let (head, cd, g) = (0.8_f64, 0.58, 9.80665);
    let discharge = v_notch_weir_discharge(core::f64::consts::PI / 2.0, head, cd, g).unwrap();
    let expect = cd * (8.0 / 15.0) * (2.0 * g).sqrt() * (head * head * head.sqrt());
    let relative = (discharge - expect).abs() / expect;
    assert!(relative <= 1e-14, "{discharge} vs {expect} ({relative:e})");
}

/// Route P: a head of 0 gives 0, and invalid angles are rejected.
#[test]
fn zero_head_and_invalid_angles() {
    let g = 9.80665_f64;
    for discharge in [
        rectangular_weir_discharge(1.0, 0.0, 0.62, g).unwrap(),
        v_notch_weir_discharge(1.0, 0.0, 0.62, g).unwrap(),
        broad_crested_weir_discharge(1.0, 0.0, 0.62, g).unwrap(),
    ] {
        assert!(common::within(discharge.abs(), 0.0));
    }
    assert!(matches!(
        v_notch_weir_discharge(core::f64::consts::PI, 0.3, 0.62, g),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    assert!(matches!(
        v_notch_weir_discharge(0.0, 0.3, 0.62, g),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
}

/// Route P: every function rejects a zero discharge coefficient.
#[test]
fn zero_coefficient_is_invalid() {
    let g = 9.80665_f64;
    assert!(matches!(
        rectangular_weir_discharge(2.0, 0.3, 0.0, g),
        Err(Error::InvalidInput { name: "cd", .. })
    ));
    assert!(matches!(
        v_notch_weir_discharge(1.0, 0.3, 0.0, g),
        Err(Error::InvalidInput { name: "cd", .. })
    ));
    assert!(matches!(
        broad_crested_weir_discharge(2.0, 0.3, 0.0, g),
        Err(Error::InvalidInput { name: "cd", .. })
    ));
    assert!(matches!(
        rectangular_weir_head(2.0, 1.0, 0.0, g),
        Err(Error::InvalidInput { name: "cd", .. })
    ));
}

/// Route P: the first invalid argument is reported.
#[test]
fn invalid_input_order_is_preserved() {
    let g = 9.80665_f64;
    assert!(matches!(
        rectangular_weir_discharge(0.0, -1.0, 0.0, 0.0),
        Err(Error::InvalidInput { name: "width", .. })
    ));
    assert!(matches!(
        v_notch_weir_discharge(0.0, -1.0, 0.0, 0.0),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    assert!(matches!(
        rectangular_weir_head(2.0, -1.0, 0.0, 0.0),
        Err(Error::InvalidInput {
            name: "discharge",
            ..
        })
    ));
}

/// Route P: `f32` agrees with `f64` at the same `f32` inputs.
#[test]
fn f32_agrees_with_f64() {
    let width = 1.5_f32;
    let cd = 0.625_f32;
    let g = 9.80665_f32;
    let angle = core::f32::consts::FRAC_PI_2;
    let bound = 16.0 * f64::from(f32::EPSILON);
    for head in [0.01_f32, 0.25, 1.0, 2.5] {
        let pairs = [
            (
                rectangular_weir_discharge(width, head, cd, g).unwrap(),
                rectangular_weir_discharge(
                    f64::from(width),
                    f64::from(head),
                    f64::from(cd),
                    f64::from(g),
                )
                .unwrap(),
            ),
            (
                v_notch_weir_discharge(angle, head, cd, g).unwrap(),
                v_notch_weir_discharge(
                    f64::from(angle),
                    f64::from(head),
                    f64::from(cd),
                    f64::from(g),
                )
                .unwrap(),
            ),
            (
                broad_crested_weir_discharge(width, head, cd, g).unwrap(),
                broad_crested_weir_discharge(
                    f64::from(width),
                    f64::from(head),
                    f64::from(cd),
                    f64::from(g),
                )
                .unwrap(),
            ),
            (
                rectangular_weir_head(width, head, cd, g).unwrap(),
                rectangular_weir_head(
                    f64::from(width),
                    f64::from(head),
                    f64::from(cd),
                    f64::from(g),
                )
                .unwrap(),
            ),
        ];
        for (got, full) in pairs {
            let relative = (f64::from(got) - full).abs() / full.abs();
            assert!(relative <= bound, "{got} vs {full} ({relative:e})");
        }
    }
}
