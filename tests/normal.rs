//! Tests of the normal depth by Manning and by Chezy: the replay of every fixture row
//! with the routes O, X and P, and properties of uniform flow.

mod common;

use ricemath_fluid_channel::normal::{
    CHEZY_MAX_DISCHARGE_DEPTH_RATIO, MANNING_MAX_DISCHARGE_DEPTH_RATIO, chezy_normal_depth,
    normal_depth,
};
use ricemath_fluid_channel::section::{Section, flow_area, hydraulic_radius};
use ricemath_fluid_channel::{Error, Float};

/// The rows and the error rows of `normal_depth` and `chezy_normal_depth`, the same in both
/// fixture files.
const COUNTS: [(usize, usize); 2] = [(83, 34), (79, 30)];

/// Manning roughness, bed slope and unit factor of the route P round trip.
const N: f64 = 0.013;
const SLOPE: f64 = 1e-3;
const K: f64 = 1.0;
/// Chezy coefficient of the route P round trip.
const C_CHEZY: f64 = 50.0;
/// Diameter of the circular fixture section `circ/1.2`.
const DIAMETER: f64 = 1.2;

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
        Section::Circular { diameter: DIAMETER },
    ]
}

/// Depths `0.05`, `0.5` and `1.0`. For the circle those numbers are also taken times `D`.
fn depths(section: Section<f64>) -> Vec<f64> {
    let mut y = vec![0.05, 0.5, 1.0];
    if let Section::Circular { diameter } = section {
        y.extend([0.05 * diameter, 0.5 * diameter, 1.0 * diameter]);
    }
    y
}

fn manning_discharge(section: Section<f64>, depth: f64) -> f64 {
    let area = flow_area(section, depth).unwrap();
    let radius = hydraulic_radius(section, depth).unwrap();
    (K / N) * area * radius.powf(2.0 / 3.0) * SLOPE.sqrt()
}

fn chezy_discharge(section: Section<f64>, depth: f64) -> f64 {
    let area = flow_area(section, depth).unwrap();
    let radius = hydraulic_radius(section, depth).unwrap();
    C_CHEZY * area * (radius * SLOPE).sqrt()
}

/// `|got - want| <= 1e-11 |want|`.
fn near(got: f64, want: f64) -> bool {
    (got - want).abs() <= 1e-11 * want.abs()
}

/// A depth on the rising branch comes back as itself. Above the depth of the largest
/// discharge the same discharge has a lower root, and that is the value the function gives.
fn assert_round_trip(
    section: Section<f64>,
    depth: f64,
    got: f64,
    ratio: f64,
    discharge: f64,
    back: f64,
) {
    if let Section::Circular { diameter } = section {
        if depth > diameter * ratio {
            assert!(
                got <= diameter * ratio,
                "{section:?} lower root {got} above the peak {}",
                diameter * ratio
            );
            assert!(
                near(back, discharge),
                "{section:?} discharge {discharge} at the lower root {got} gives {back}"
            );
            return;
        }
    }
    assert!(near(got, depth), "{section:?} depth {depth} got {got}");
}

/// Route P: the Manning (and Chezy) discharge at the normal depth is the discharge that
/// was asked for.
#[test]
fn round_trip() {
    for section in sections() {
        for depth in depths(section) {
            let discharge = manning_discharge(section, depth);
            let got = normal_depth(section, discharge, N, SLOPE, K).unwrap();
            assert_round_trip(
                section,
                depth,
                got,
                MANNING_MAX_DISCHARGE_DEPTH_RATIO,
                discharge,
                manning_discharge(section, got),
            );
            let discharge = chezy_discharge(section, depth);
            let got = chezy_normal_depth(section, discharge, C_CHEZY, SLOPE).unwrap();
            assert_round_trip(
                section,
                depth,
                got,
                CHEZY_MAX_DISCHARGE_DEPTH_RATIO,
                discharge,
                chezy_discharge(section, got),
            );
        }
    }
}

/// Route P: the normal depth rises strictly with the discharge and falls strictly with the
/// slope (rectangle of width 3).
#[test]
fn depth_rises_with_discharge_and_falls_with_slope() {
    let section = Section::Rectangular { width: 3.0 };
    let mut previous = 0.0;
    for discharge in [0.2, 1.0, 5.0] {
        let depth = normal_depth(section, discharge, N, SLOPE, K).unwrap();
        assert!(
            depth > previous,
            "Manning Q {discharge}: {depth} then {previous}"
        );
        previous = depth;
    }
    previous = f64::MAX;
    for slope in [1e-4, 1e-3, 1e-2] {
        let depth = normal_depth(section, 1.0, N, slope, K).unwrap();
        assert!(
            depth < previous,
            "Manning S {slope}: {depth} then {previous}"
        );
        previous = depth;
    }
    previous = 0.0;
    for discharge in [0.2, 1.0, 5.0] {
        let depth = chezy_normal_depth(section, discharge, C_CHEZY, SLOPE).unwrap();
        assert!(
            depth > previous,
            "Chezy Q {discharge}: {depth} then {previous}"
        );
        previous = depth;
    }
    previous = f64::MAX;
    for slope in [1e-4, 1e-3, 1e-2] {
        let depth = chezy_normal_depth(section, 1.0, C_CHEZY, slope).unwrap();
        assert!(depth < previous, "Chezy S {slope}: {depth} then {previous}");
        previous = depth;
    }
}

fn conveyance(section: Section<f64>, depth: f64, square: bool) -> f64 {
    let area = flow_area(section, depth).unwrap();
    let radius = hydraulic_radius(section, depth).unwrap();
    if square {
        area * radius.powf(2.0 / 3.0)
    } else {
        area * radius.sqrt()
    }
}

/// Route P: `A R^(2/3)` and `A R^(1/2)` of a circle are largest at the two depth ratios.
#[test]
fn circle_ratios_are_the_peak() {
    let section = Section::Circular { diameter: DIAMETER };
    for (ratio, square) in [
        (MANNING_MAX_DISCHARGE_DEPTH_RATIO, true),
        (CHEZY_MAX_DISCHARGE_DEPTH_RATIO, false),
    ] {
        let peak = conveyance(section, DIAMETER * ratio, square);
        for place in [ratio - 1e-3, ratio + 1e-3] {
            assert!(
                peak > conveyance(section, DIAMETER * place, square),
                "ratio {ratio} at fraction {place}"
            );
            assert!(
                peak > conveyance(section, DIAMETER * ratio + (place - ratio), square),
                "ratio {ratio} at depth offset {}",
                place - ratio
            );
        }
    }
}

/// Route P: a discharge above the largest Manning discharge of a circle has no normal depth.
#[test]
fn discharge_above_the_circle_maximum_has_no_value() {
    let section = Section::Circular { diameter: DIAMETER };
    let depth = DIAMETER * MANNING_MAX_DISCHARGE_DEPTH_RATIO;
    let discharge = 1.01 * manning_discharge(section, depth);
    assert!(matches!(
        normal_depth(section, discharge, N, SLOPE, K),
        Err(Error::NoValue { .. })
    ));
    let depth = DIAMETER * CHEZY_MAX_DISCHARGE_DEPTH_RATIO;
    let discharge = 1.01 * chezy_discharge(section, depth);
    assert!(matches!(
        chezy_normal_depth(section, discharge, C_CHEZY, SLOPE),
        Err(Error::NoValue { .. })
    ));
}

/// Route P: a slope of 0 is rejected, and it is named `slope`.
#[test]
fn zero_slope_is_invalid() {
    let section = Section::Rectangular { width: 3.0 };
    assert!(matches!(
        normal_depth(section, 1.0, N, 0.0, K),
        Err(Error::InvalidInput { name: "slope", .. })
    ));
    assert!(matches!(
        chezy_normal_depth(section, 1.0, C_CHEZY, 0.0),
        Err(Error::InvalidInput { name: "slope", .. })
    ));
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

fn agrees(got: f32, full: f64) {
    let err = (f64::from(got) - full).abs();
    let bound = 64.0 * f64::from(f32::EPSILON) * full.abs();
    assert!(err <= bound, "{got} vs {full}: err {err:e} bound {bound:e}");
}

/// Route P: `f32` agrees with `f64` at the same `f32` inputs.
#[test]
fn f32_agrees_with_f64() {
    let n = 0.013_f32;
    let slope = 1e-3_f32;
    let sections = [
        Section::Rectangular { width: 3.0_f32 },
        Section::Trapezoidal {
            bottom_width: 2.0,
            side_slope: 1.5,
        },
        Section::Triangular { side_slope: 0.75 },
        Section::Circular { diameter: 1.2 },
    ];
    for section in sections {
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
