//! Tests of the normal depth by Manning and by Chezy: replay of every fixture row
//! (routes O, X and P) and properties of uniform flow.

mod common;

use ricemath_fluid_channel::normal::{
    CHEZY_MAX_DISCHARGE_DEPTH_RATIO, MANNING_MAX_DISCHARGE_DEPTH_RATIO, chezy_normal_depth,
    normal_depth,
};
use ricemath_fluid_channel::section::{Section, flow_area, hydraulic_radius};
use ricemath_fluid_channel::{Error, Float};

/// Rows and error rows of `normal_depth` and `chezy_normal_depth`, both fixture files.
const COUNTS: [(usize, usize); 2] = [(83, 34), (79, 30)];
const N: f64 = 0.013;
const SLOPE: f64 = 1e-3;
const K: f64 = 1.0;
const C: f64 = 50.0;
/// Diameter of the circular fixture section `circ/1.2`.
const D: f64 = 1.2;

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let manning = common::replay::<T, _>("normal_depth", |v, a| {
        normal_depth(common::section::<T>(v), a[0], a[1], a[2], a[3])
    });
    let chezy = common::replay::<T, _>("chezy_normal_depth", |v, a| {
        chezy_normal_depth(common::section::<T>(v), a[0], a[1], a[2])
    });
    [
        (manning.rows, manning.error_rows),
        (chezy.rows, chezy.error_rows),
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

fn sections() -> [Section<f64>; 4] {
    [
        Section::Rectangular { width: 3.0 },
        Section::Trapezoidal {
            bottom_width: 2.0,
            side_slope: 1.5,
        },
        Section::Triangular { side_slope: 0.75 },
        Section::Circular { diameter: D },
    ]
}

/// Depths 0.05, 0.5 and 1.0. For the circle those numbers are fractions of `D`.
fn depths(section: Section<f64>) -> [f64; 3] {
    if let Section::Circular { diameter } = section {
        [0.05 * diameter, 0.5 * diameter, diameter]
    } else {
        [0.05, 0.5, 1.0]
    }
}

fn parts(section: Section<f64>, depth: f64) -> (f64, f64) {
    (
        flow_area(section, depth).unwrap(),
        hydraulic_radius(section, depth).unwrap(),
    )
}

fn manning_q(section: Section<f64>, depth: f64) -> f64 {
    let (area, radius) = parts(section, depth);
    (K / N) * area * radius.powf(2.0 / 3.0) * SLOPE.sqrt()
}

fn chezy_q(section: Section<f64>, depth: f64) -> f64 {
    let (area, radius) = parts(section, depth);
    C * area * (radius * SLOPE).sqrt()
}

fn near(got: f64, want: f64) -> bool {
    (got - want).abs() <= 1e-11 * want.abs()
}

/// Route P: the discharge at the result is the discharge asked for. A full circle is above
/// the depth of the largest discharge, so the result is the lower root of that discharge.
#[test]
fn round_trip() {
    for section in sections() {
        for depth in depths(section) {
            let q = manning_q(section, depth);
            let got = normal_depth(section, q, N, SLOPE, K).unwrap();
            check(
                section,
                depth,
                got,
                MANNING_MAX_DISCHARGE_DEPTH_RATIO,
                q,
                manning_q(section, got),
            );
            let q = chezy_q(section, depth);
            let got = chezy_normal_depth(section, q, C, SLOPE).unwrap();
            check(
                section,
                depth,
                got,
                CHEZY_MAX_DISCHARGE_DEPTH_RATIO,
                q,
                chezy_q(section, got),
            );
        }
    }
}

fn check(section: Section<f64>, depth: f64, got: f64, ratio: f64, q: f64, back: f64) {
    if let Section::Circular { diameter } = section {
        if depth > diameter * ratio {
            assert!(
                got <= diameter * ratio && near(back, q),
                "{section:?} depth {depth} got {got}, discharge {q} back {back}"
            );
            return;
        }
    }
    assert!(near(got, depth), "{section:?} depth {depth} got {got}");
}

fn monotonic(mut at: impl FnMut(f64) -> f64, samples: [f64; 3], rising: bool) {
    let mut previous = if rising { 0.0 } else { f64::MAX };
    for sample in samples {
        let depth = at(sample);
        assert!(
            if rising {
                depth > previous
            } else {
                depth < previous
            },
            "{sample}: {depth} after {previous}"
        );
        previous = depth;
    }
}

/// Route P: normal depth rises strictly with `Q` and falls strictly with the slope.
#[test]
fn depth_follows_discharge_and_slope() {
    let section = Section::Rectangular { width: 3.0 };
    let q = [0.2, 1.0, 5.0];
    let slope = [1e-4, 1e-3, 1e-2];
    monotonic(|q| normal_depth(section, q, N, SLOPE, K).unwrap(), q, true);
    monotonic(
        |s| normal_depth(section, 1.0, N, s, K).unwrap(),
        slope,
        false,
    );
    monotonic(
        |q| chezy_normal_depth(section, q, C, SLOPE).unwrap(),
        q,
        true,
    );
    monotonic(
        |s| chezy_normal_depth(section, 1.0, C, s).unwrap(),
        slope,
        false,
    );
}

/// Route P: `A R^(2/3)` and `A sqrt(R)` peak at the two circle depth ratios.
#[test]
fn circle_ratios_are_the_peak() {
    let section = Section::Circular { diameter: D };
    for (ratio, power) in [
        (MANNING_MAX_DISCHARGE_DEPTH_RATIO, 2.0 / 3.0),
        (CHEZY_MAX_DISCHARGE_DEPTH_RATIO, 0.5),
    ] {
        let conv = |fraction: f64| {
            let (area, radius) = parts(section, D * fraction);
            area * radius.powf(power)
        };
        let peak = conv(ratio);
        assert!(
            peak > conv(ratio - 1e-3) && peak > conv(ratio + 1e-3),
            "{ratio}"
        );
    }
}

/// Route P: 1.01 times the largest circle discharge is `NoValue`, and slope 0 is invalid.
#[test]
fn no_value_and_zero_slope() {
    let circle = Section::Circular { diameter: D };
    let q = 1.01 * manning_q(circle, D * MANNING_MAX_DISCHARGE_DEPTH_RATIO);
    assert!(matches!(
        normal_depth(circle, q, N, SLOPE, K),
        Err(Error::NoValue { .. })
    ));
    let q = 1.01 * chezy_q(circle, D * CHEZY_MAX_DISCHARGE_DEPTH_RATIO);
    assert!(matches!(
        chezy_normal_depth(circle, q, C, SLOPE),
        Err(Error::NoValue { .. })
    ));
    let rect = Section::Rectangular { width: 3.0 };
    assert!(matches!(
        normal_depth(rect, 1.0, N, 0.0, K),
        Err(Error::InvalidInput { name: "slope", .. })
    ));
    assert!(matches!(
        chezy_normal_depth(rect, 1.0, C, 0.0),
        Err(Error::InvalidInput { name: "slope", .. })
    ));
}

fn agrees(got: f32, full: f64) {
    let err = (f64::from(got) - full).abs();
    assert!(
        err <= 64.0 * f64::from(f32::EPSILON) * full.abs(),
        "{got} vs {full}: {err:e}"
    );
}

fn widen(section: Section<f32>) -> Section<f64> {
    match section {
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
        _ => panic!("section variant"),
    }
}

/// Route P: `f32` agrees with `f64` at the same `f32` inputs.
#[test]
fn f32_agrees_with_f64() {
    let n = 0.013_f32;
    let slope = 1e-3_f32;
    let samples = [
        Section::Rectangular { width: 3.0_f32 },
        Section::Trapezoidal {
            bottom_width: 2.0,
            side_slope: 1.5,
        },
        Section::Triangular { side_slope: 0.75 },
        Section::Circular { diameter: 1.2 },
    ];
    for section in samples {
        let wide = widen(section);
        for discharge in [0.05_f32, 0.2] {
            agrees(
                normal_depth(section, discharge, n, slope, 1.0).unwrap(),
                normal_depth(
                    wide,
                    f64::from(discharge),
                    f64::from(n),
                    f64::from(slope),
                    1.0,
                )
                .unwrap(),
            );
            agrees(
                chezy_normal_depth(section, discharge, 50.0, slope).unwrap(),
                chezy_normal_depth(wide, f64::from(discharge), 50.0, f64::from(slope)).unwrap(),
            );
        }
    }
}
