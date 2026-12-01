//! Standard-step fixture replay and properties of the energy balance and flow branch.

mod common;

use ricemath_fluid_channel::section::{Section, flow_area, hydraulic_radius};
use ricemath_fluid_channel::step::standard_step_depth;
use ricemath_fluid_channel::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("standard_step_depth", |v, a| {
        standard_step_depth(
            common::section::<T>(v),
            a[0],
            a[1],
            a[2],
            a[3],
            a[4],
            a[5],
            a[6],
        )
    });
    assert_eq!((r.rows, r.error_rows), (121, 60));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn sections() -> [Section<f64>; 2] {
    [
        Section::Rectangular { width: 3.0 },
        Section::Trapezoidal {
            bottom_width: 2.0,
            side_slope: 1.5,
        },
    ]
}

fn step(section: Section<f64>, depth: f64, dx: f64) -> f64 {
    standard_step_depth(section, 1.0, 0.013, 1e-3, 1.0, 9.80665, depth, dx).unwrap()
}

fn energy_and_friction(section: Section<f64>, depth: f64) -> (f64, f64) {
    let area = flow_area(section, depth).unwrap();
    let radius = hydraulic_radius(section, depth).unwrap();
    let velocity = 1.0 / area;
    let friction = 0.013 / (area * radius.powf(2.0 / 3.0));
    (
        depth + velocity * velocity / (2.0 * 9.80665),
        friction * friction,
    )
}

fn relative(got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "got {got:e}, want {want:e}"
    );
}

#[test]
fn energy_balance_on_both_branches() {
    for section in sections() {
        for (depth, distances) in [(1.0, [10.0, 100.0]), (0.1, [-1.0, -10.0])] {
            for dx in distances {
                let result = step(section, depth, dx);
                let (e1, sf1) = energy_and_friction(section, depth);
                let (e2, sf2) = energy_and_friction(section, result);
                relative(e2 - dx * sf2 / 2.0, e1 + dx * sf1 / 2.0 - 1e-3 * dx, 1e-10);
                assert_eq!(
                    result
                        > ricemath_fluid_channel::critical::critical_depth(section, 1.0, 9.80665)
                            .unwrap(),
                    dx > 0.0
                );
            }
        }
    }
}

#[test]
fn small_steps_and_half_steps() {
    for section in sections() {
        for (depth, dx) in [(1.0, 10.0_f64), (0.1, -1.0)] {
            relative(step(section, depth, dx.signum() * 1e-6), depth, 1e-6);
            let halfway = step(section, depth, dx / 2.0);
            relative(
                step(section, halfway, dx / 2.0),
                step(section, depth, dx),
                1e-4,
            );
        }
    }
}

#[test]
fn mild_slope_depth_falls_upstream() {
    for section in sections() {
        let (_, sf) = energy_and_friction(section, 1.0);
        assert!(sf < 1e-3);
        assert!(step(section, 1.0, 100.0) < 1.0);
    }
}

#[test]
fn direction_and_zero_distance() {
    for section in sections() {
        assert!(matches!(
            standard_step_depth(section, 1.0, 0.013, 1e-3, 1.0, 9.80665, 1.0, -1.0),
            Err(Error::OutOfRange { name: "dx", .. })
        ));
        assert!(matches!(
            standard_step_depth(section, 1.0, 0.013, 1e-3, 1.0, 9.80665, 1.0, 0.0),
            Err(Error::InvalidInput { name: "dx", .. })
        ));
    }
}

#[test]
fn f32_agrees_with_f64_at_same_inputs() {
    for variant in ["rect/3", "trap/2/1.5", "tri/0.75", "circ/1"] {
        for (depth, dx) in [(0.95_f32, 10.0_f32), (0.1, -1.0)] {
            let small = standard_step_depth(
                common::section::<f32>(variant),
                1.0,
                0.013,
                1e-3,
                1.0,
                9.80665,
                depth,
                dx,
            )
            .unwrap();
            let s = common::section::<f64>(variant);
            let large = standard_step_depth(
                s,
                1.0,
                f64::from(0.013_f32),
                f64::from(1e-3_f32),
                1.0,
                f64::from(9.80665_f32),
                f64::from(depth),
                f64::from(dx),
            )
            .unwrap();
            relative(f64::from(small), large, 64.0 * f64::from(f32::EPSILON));
        }
    }
}
