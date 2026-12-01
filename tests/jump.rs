//! Fixture replay and independent hydraulic-jump properties.
mod common;

use ricemath_fluid_channel::critical::{critical_depth, froude_number};
use ricemath_fluid_channel::jump::{jump_head_loss, sequent_depth, specific_force};
use ricemath_fluid_channel::section::{Section, flow_area};
use ricemath_fluid_channel::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("specific_force", |v, a| {
        specific_force(common::section::<T>(v), a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows), (127, 22));
    let r = common::replay::<T, _>("sequent_depth", |v, a| {
        sequent_depth(common::section::<T>(v), a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows), (92, 27));
    let r = common::replay::<T, _>("jump_head_loss", |v, a| {
        jump_head_loss(common::section::<T>(v), a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows), (92, 27));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn relative(a: f64, b: f64, tolerance: f64) {
    assert!(
        (a - b).abs() <= tolerance * a.abs().max(b.abs()),
        "{a} != {b}"
    );
}

#[test]
fn force_minimum_conjugacy_and_energy_balance() {
    let g = 9.80665;
    for variant in ["rect/3", "trap/2/1.5", "tri/0.75", "circ/1.2"] {
        let s = common::section::<f64>(variant);
        for q in [0.1, 2.0] {
            let yc = critical_depth(s, q, g).unwrap();
            let mc = specific_force(s, yc, q, g).unwrap();
            assert!(mc < specific_force(s, 0.99 * yc, q, g).unwrap());
            assert!(mc < specific_force(s, 1.01 * yc, q, g).unwrap());
            let upper = match s {
                Section::Circular { diameter } => (2.0 * yc).min(0.95 * diameter),
                _ => 2.0 * yc,
            };
            for y in [0.5 * yc, upper] {
                let result = sequent_depth(s, y, q, g);
                if matches!(result, Err(Error::NoValue { .. })) {
                    assert!(matches!(s, Section::Circular { .. }));
                    continue;
                }
                let y2 = result.unwrap();
                assert!((y - yc) * (y2 - yc) < 0.0);
                relative(
                    specific_force(s, y, q, g).unwrap(),
                    specific_force(s, y2, q, g).unwrap(),
                    1e-12,
                );
                relative(sequent_depth(s, y2, q, g).unwrap(), y, 1e-10);
                let energy = |depth| {
                    let v = q / flow_area(s, depth).unwrap();
                    depth + v * v / (2.0 * g)
                };
                let loss = jump_head_loss(s, y, q, g).unwrap();
                assert!(loss >= 0.0);
                relative(loss, (energy(y) - energy(y2)).abs(), 1e-9);
            }
        }
    }
}

#[test]
fn rectangular_belanger_and_loss_order() {
    let s = Section::Rectangular { width: 3.0 };
    let g = 9.80665;
    let y = 0.2;
    for f2 in [0.5_f64, 2.0, 10.0] {
        let q = 3.0 * y * (f2 * g * y).sqrt();
        relative(
            sequent_depth(s, y, q, g).unwrap(),
            y * ((1.0 + 8.0 * f2).sqrt() - 1.0) / 2.0,
            1e-12,
        );
    }
    let mut previous = (f64::INFINITY, f64::INFINITY);
    for depth in [0.05, 0.1, 0.2] {
        let fr = froude_number(s, depth, 2.0, g).unwrap();
        let loss = jump_head_loss(s, depth, 2.0, g).unwrap();
        assert!(fr > 1.0 && fr < previous.0);
        assert!(loss >= 0.0 && loss < previous.1);
        previous = (fr, loss);
    }
}

#[test]
fn zero_discharge_is_invalid_for_sequent_depth() {
    assert!(matches!(
        sequent_depth(Section::Rectangular { width: 3.0 }, 0.2, 0.0, 9.80665),
        Err(Error::InvalidInput {
            name: "discharge",
            ..
        })
    ));
}

#[test]
fn f32_agrees_with_f64_at_identical_inputs() {
    for variant in ["rect/3", "trap/2/1.5", "tri/0.75", "circ/1.2"] {
        let s32 = common::section::<f32>(variant);
        let s64 = match s32 {
            Section::Rectangular { width } => Section::Rectangular {
                width: f64::from(width),
            },
            Section::Trapezoidal {
                bottom_width,
                side_slope,
            } => Section::Trapezoidal {
                bottom_width: f64::from(bottom_width),
                side_slope: f64::from(side_slope),
            },
            Section::Triangular { side_slope } => Section::Triangular {
                side_slope: f64::from(side_slope),
            },
            Section::Circular { diameter } => Section::Circular {
                diameter: f64::from(diameter),
            },
            _ => panic!("unsupported fixture section"),
        };
        for depth in [0.2_f32, 0.4, 0.8] {
            let q = 0.1_f32;
            let g = 9.80665_f32;
            let inputs = (f64::from(depth), f64::from(q), f64::from(g));
            for (a, b) in [
                (
                    specific_force(s32, depth, q, g),
                    specific_force(s64, inputs.0, inputs.1, inputs.2),
                ),
                (
                    sequent_depth(s32, depth, q, g),
                    sequent_depth(s64, inputs.0, inputs.1, inputs.2),
                ),
                (
                    jump_head_loss(s32, depth, q, g),
                    jump_head_loss(s64, inputs.0, inputs.1, inputs.2),
                ),
            ] {
                relative(
                    f64::from(a.unwrap()),
                    b.unwrap(),
                    64.0 * f64::from(f32::EPSILON),
                );
            }
        }
    }
}
