//! Tests of the Froude number and the critical depth (seed): the replay of every fixture row
//! with the routes O, X and P, and properties of critical flow.

mod common;

use ricemath_fluid_channel::critical::{critical_depth, froude_number};
use ricemath_fluid_channel::section::{Section, flow_area, top_width};
use ricemath_fluid_channel::{Error, Float};

/// The rows and the error rows of `froude_number` and `critical_depth`, the same in both
/// fixture files.
const COUNTS: [(usize, usize); 2] = [(146, 22), (75, 19)];

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let f = common::replay::<T, _>("froude_number", |v, a| {
        froude_number(common::section(v), a[0], a[1], a[2])
    });
    let c = common::replay::<T, _>("critical_depth", |v, a| {
        critical_depth(common::section(v), a[0], a[1])
    });
    [(f.rows, f.error_rows), (c.rows, c.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

/// Route P: at the critical depth `Q^2 T = g A^3`, and the Froude number is above 1 below it
/// and below 1 above it.
#[test]
fn critical_flow_balance() {
    let g = 9.80665_f64;
    for s in [
        Section::Rectangular { width: 3.0 },
        Section::Trapezoidal {
            bottom_width: 2.0,
            side_slope: 1.5,
        },
        Section::Triangular { side_slope: 0.75 },
        Section::Circular { diameter: 1.2 },
    ] {
        for q in [1e-3, 0.4, 2.0] {
            let yc = critical_depth(s, q, g).unwrap();
            let (a, t) = (flow_area(s, yc).unwrap(), top_width(s, yc).unwrap());
            assert!(common::close(q * q * t, g * a * a * a, 1024.0), "{s:?} {q}");
            assert!(froude_number(s, 0.9 * yc, q, g).unwrap() > 1.0);
            assert!(froude_number(s, 1.1 * yc, q, g).unwrap() < 1.0);
        }
    }
}

/// Route P: the critical depth rises with the discharge, and a lower gravity gives a deeper
/// critical depth.
#[test]
fn critical_depth_order() {
    let s = Section::Circular { diameter: 0.6_f32 };
    let low = critical_depth(s, 0.01, 9.81).unwrap();
    let high = critical_depth(s, 0.1, 9.81).unwrap();
    let moon = critical_depth(s, 0.01, 1.62).unwrap();
    assert!(low < high && low < moon);
}

/// The input checks come first, in the order of the arguments: the section first.
#[test]
fn checks_in_order() {
    assert!(matches!(
        critical_depth(
            Section::Triangular {
                side_slope: f64::NAN
            },
            -1.0,
            0.0
        ),
        Err(Error::InvalidInput {
            name: "side_slope",
            ..
        })
    ));
    assert!(matches!(
        froude_number(Section::Circular { diameter: 1.0_f32 }, 1.0, -1.0, 9.81),
        Err(Error::InvalidInput {
            name: "discharge",
            ..
        })
    ));
}
