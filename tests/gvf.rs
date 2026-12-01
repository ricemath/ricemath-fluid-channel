//! Fixture replay and route P properties of gradually varied flow and direct steps.
mod common;

use ricemath_fluid_channel::gvf::{direct_step_length, friction_slope, gvf_slope};
use ricemath_fluid_channel::section::Section;
use ricemath_fluid_channel::{Error, Float};

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let f = common::replay::<T, _>("friction_slope", |v, a| {
        friction_slope(common::section::<T>(v), a[0], a[1], a[2], a[3])
    });
    let g = common::replay::<T, _>("gvf_slope", |v, a| {
        gvf_slope(common::section::<T>(v), a[0], a[1], a[2], a[3], a[4], a[5])
    });
    let d = common::replay::<T, _>("direct_step_length", |v, a| {
        direct_step_length(
            common::section::<T>(v),
            a[0],
            a[1],
            a[2],
            a[3],
            a[4],
            [a[5], a[6]],
            common::steps(v),
        )
    });
    [
        (f.rows, f.error_rows),
        (g.rows, g.error_rows),
        (d.rows, d.error_rows),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(88, 26), (157, 33), (123, 39)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(88, 26), (157, 33), (123, 39)]);
}

#[test]
fn friction_falls_with_depth_and_profile_is_level_at_normal_depth() {
    for s in [
        Section::Rectangular { width: 3.0_f64 },
        Section::Trapezoidal {
            bottom_width: 2.0,
            side_slope: 1.5,
        },
    ] {
        let mut previous = f64::INFINITY;
        for depth in [0.1, 0.5, 1.0, 2.0] {
            let sf = friction_slope(s, depth, 1.0, 0.013, 1.0).unwrap();
            assert!(sf < previous);
            previous = sf;
        }
        let slope = friction_slope(s, 1.0, 1.0, 0.013, 1.0).unwrap();
        let dy_dx = gvf_slope(s, 1.0, 1.0, 0.013, slope, 1.0, 9.81).unwrap();
        assert!(dy_dx.abs() <= 1e-12);
    }
}

#[test]
fn reversing_depths_reverses_length() {
    for variant in ["rect/3", "trap/2/1.5", "tri/0.75", "circ/3"] {
        let s = common::section::<f64>(variant);
        let forward = direct_step_length(s, 1.0, 0.013, 0.001, 1.0, 9.81, [1.0, 2.0], 32).unwrap();
        let reverse = direct_step_length(s, 1.0, 0.013, 0.001, 1.0, 9.81, [2.0, 1.0], 32).unwrap();
        assert!((forward + reverse).abs() <= 1e-12 * forward.abs());
    }
}

#[test]
fn direct_steps_converge_on_a_mild_subcritical_profile() {
    let s = Section::Rectangular { width: 3.0_f64 };
    // Set the normal depth to 1 by choosing the bed slope from its friction slope.
    let yn = 1.0;
    let slope = friction_slope(s, yn, 1.0, 0.013, 1.0).unwrap();
    let depths = [1.05 * yn, 2.0 * yn];
    let coarse = direct_step_length(s, 1.0, 0.013, slope, 1.0, 9.81, depths, 64).unwrap();
    let fine = direct_step_length(s, 1.0, 0.013, slope, 1.0, 9.81, depths, 128).unwrap();
    assert!((coarse - fine).abs() <= 1e-3 * fine.abs());
}

#[test]
fn zero_steps_and_zero_denominator_are_errors() {
    let s = Section::Rectangular { width: 3.0_f64 };
    assert!(matches!(
        direct_step_length(s, 1.0, 0.013, 0.001, 1.0, 9.81, [1.0, 2.0], 0),
        Err(Error::InvalidInput { name: "steps", .. })
    ));
    let slope = friction_slope(s, 1.0, 1.0, 0.013, 1.0).unwrap();
    assert!(matches!(
        direct_step_length(s, 1.0, 0.013, slope, 1.0, 9.81, [1.0, 1.0], 1),
        Err(Error::NoValue { .. })
    ));
    let length = direct_step_length(s, 1.0, 0.013, 0.001, 1.0, 9.81, [1.0, 1.0], 8).unwrap();
    assert!(length.abs() <= f64::EPSILON);
}

#[test]
fn f32_agrees_with_f64_at_the_same_inputs() {
    for variant in ["rect/3", "trap/2/1.5", "tri/0.75", "circ/3"] {
        let s32 = common::section::<f32>(variant);
        let s64 = common::section::<f64>(variant);
        let n = 0.013_f32;
        let slope = 0.01_f32;
        let g = 9.81_f32;
        for depth in [0.5_f32, 1.0, 2.0] {
            let f32 = friction_slope(s32, depth, 1.0, n, 1.0).unwrap();
            let f64 = friction_slope(s64, f64::from(depth), 1.0, f64::from(n), 1.0).unwrap();
            assert_relative(f32, f64);
            let v32 = gvf_slope(s32, depth, 1.0, n, slope, 1.0, g).unwrap();
            let v64 = gvf_slope(
                s64,
                f64::from(depth),
                1.0,
                f64::from(n),
                f64::from(slope),
                1.0,
                f64::from(g),
            )
            .unwrap();
            assert_relative(v32, v64);
        }
        let d32 = direct_step_length(s32, 1.0, n, slope, 1.0, g, [1.0, 2.0], 32).unwrap();
        let d64 = direct_step_length(
            s64,
            1.0,
            f64::from(n),
            f64::from(slope),
            1.0,
            f64::from(g),
            [1.0, 2.0],
            32,
        )
        .unwrap();
        assert_relative(d32, d64);
    }
}

fn assert_relative(single: f32, double: f64) {
    assert!((f64::from(single) - double).abs() <= 256.0 * f64::from(f32::EPSILON) * double.abs());
}
