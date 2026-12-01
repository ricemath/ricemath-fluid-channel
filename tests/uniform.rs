//! Tests of uniform flow: Manning and Chezy discharge and the critical slope. Replay of every
//! fixture row with the routes O, X and P, and the properties of uniform flow.

mod common;

use ricemath_fluid_channel::critical::critical_depth;
use ricemath_fluid_channel::section::{Section, hydraulic_radius};
use ricemath_fluid_channel::uniform::{chezy_discharge, critical_slope, manning_discharge};
use ricemath_fluid_channel::{Error, Float};

/// The rows and the error rows of `manning_discharge`, `chezy_discharge` and `critical_slope`,
/// the same in both fixture files.
const COUNTS: [(usize, usize); 3] = [(131, 26), (127, 22), (55, 27)];

fn replay_all<T: Float>() -> [(usize, usize); 3] {
    let m = common::replay::<T, _>("manning_discharge", |v, a| {
        manning_discharge(common::section::<T>(v), a[0], a[1], a[2], a[3])
    });
    let c = common::replay::<T, _>("chezy_discharge", |v, a| {
        chezy_discharge(common::section::<T>(v), a[0], a[1], a[2])
    });
    let s = common::replay::<T, _>("critical_slope", |v, a| {
        critical_slope(common::section::<T>(v), a[0], a[1], a[2], a[3])
    });
    [(m.rows, m.error_rows), (c.rows, c.error_rows), (s.rows, s.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

/// Route P: on a rectangle of width 3 and a trapezoid (2, 1.5), the Manning discharge rises
/// strictly with the depth and with the bed slope.
#[test]
fn manning_discharge_rises_with_depth_and_slope() {
    let sections = [
        Section::Rectangular { width: 3.0 },
        Section::Trapezoidal {
            bottom_width: 2.0,
            side_slope: 1.5,
        },
    ];
    let depths = [0.1, 0.5, 1.0, 2.0, 5.0];
    let slopes = [1e-4, 1e-3, 1e-2];
    let (n, k) = (0.013, 1.0);
    for s in sections {
        for &slope in &slopes {
            let mut previous = 0.0;
            for &depth in &depths {
                let q = manning_discharge(s, depth, n, slope, k).unwrap();
                assert!(q > previous, "{s:?} depth {depth} slope {slope}: {q}");
                previous = q;
            }
        }
        for &depth in &depths {
            let mut previous = 0.0;
            for &slope in &slopes {
                let q = manning_discharge(s, depth, n, slope, k).unwrap();
                assert!(q > previous, "{s:?} depth {depth} slope {slope}: {q}");
                previous = q;
            }
        }
    }
}

/// Route P: doubling `k` doubles the Manning discharge and doubling `n` halves it.
#[test]
fn manning_discharge_scales_with_k_and_n() {
    let cases = [
        (Section::Rectangular { width: 3.0 }, 1.0, 0.013, 1e-3, 1.0),
        (
            Section::Trapezoidal {
                bottom_width: 2.0,
                side_slope: 1.5,
            },
            0.5,
            0.02,
            1e-2,
            1.486,
        ),
        (Section::Circular { diameter: 1.2 }, 0.6, 0.015, 4e-4, 32.0),
    ];
    for (s, depth, n, slope, k) in cases {
        let q = manning_discharge(s, depth, n, slope, k).unwrap();
        let twice_k = manning_discharge(s, depth, n, slope, k * 2.0).unwrap();
        let twice_n = manning_discharge(s, depth, n * 2.0, slope, k).unwrap();
        assert!(
            common::close(twice_k, q * 2.0, 4.0),
            "{s:?}: 2k {twice_k} vs {q}"
        );
        assert!(
            common::close(twice_n, q * 0.5, 4.0),
            "{s:?}: 2n {twice_n} vs {q}"
        );
    }
}

/// Route P: Chezy with `c = k R^(1/6) / n` matches Manning on a circle of diameter 1.2.
#[test]
fn chezy_matches_manning_on_a_circle() {
    let s = Section::Circular { diameter: 1.2 };
    let (n, k, slope) = (0.013, 1.0, 1e-3);
    for depth in [0.1, 0.6, 1.1] {
        let r = hydraulic_radius(s, depth).unwrap();
        let c = k * r.cbrt().sqrt() / n;
        let qm = manning_discharge(s, depth, n, slope, k).unwrap();
        let qc = chezy_discharge(s, depth, c, slope).unwrap();
        let rel = (qc - qm).abs() / qm.abs();
        assert!(rel <= 1e-13, "depth {depth}: {qc} vs {qm}, relative {rel}");
    }
}

/// Route P: at the critical slope, the Manning discharge at the critical depth is `Q`.
#[test]
fn manning_at_the_critical_slope_equals_the_discharge() {
    let sections = [
        Section::Rectangular { width: 3.0 },
        Section::Trapezoidal {
            bottom_width: 2.0,
            side_slope: 1.5,
        },
        Section::Triangular { side_slope: 0.75 },
        Section::Circular { diameter: 1.2 },
    ];
    let (n, k, g) = (0.013, 1.0, 9.80665);
    for s in sections {
        for q in [0.1, 2.0] {
            let slope = critical_slope(s, q, n, k, g).unwrap();
            let yc = critical_depth(s, q, g).unwrap();
            let got = manning_discharge(s, yc, n, slope, k).unwrap();
            let rel = (got - q).abs() / q;
            assert!(
                rel <= 1e-12,
                "{s:?} Q {q}: got {got}, slope {slope}, yc {yc}, relative {rel}"
            );
        }
    }
}

/// The section and the depth are checked before the later arguments.
#[test]
fn checks_in_order() {
    assert!(matches!(
        manning_discharge(
            Section::Circular { diameter: 1.2 },
            1.3,
            0.013,
            1e-3,
            1.0
        ),
        Err(Error::InvalidInput {
            name: "depth",
            ..
        })
    ));
    assert!(matches!(
        chezy_discharge(Section::Rectangular { width: 3.0 }, 0.5, 50.0, -1e-3),
        Err(Error::InvalidInput {
            name: "slope",
            ..
        })
    ));
}

/// Route P: `f32` agrees with `f64` at the same `f32` inputs.
#[test]
fn f32_matches_f64() {
    let bound = 64.0 * f64::from(f32::EPSILON) / f64::EPSILON;
    let agree = |narrow: f32, wide: f64| {
        assert!(
            common::close(f64::from(narrow), wide, bound),
            "{narrow:e} vs {wide:e}"
        );
    };

    let depth = 0.6_f32;
    let n = 0.02_f32;
    let slope = 1e-3_f32;
    let k = 1.0_f32;
    let c = 50.0_f32;
    let discharge = 0.4_f32;
    let g = 9.81_f32;
    let pairs = [
        (
            Section::Rectangular { width: 3.0_f32 },
            Section::Rectangular {
                width: f64::from(3.0_f32),
            },
        ),
        (
            Section::Trapezoidal {
                bottom_width: 2.0_f32,
                side_slope: 1.5_f32,
            },
            Section::Trapezoidal {
                bottom_width: f64::from(2.0_f32),
                side_slope: f64::from(1.5_f32),
            },
        ),
        (
            Section::Triangular {
                side_slope: 0.75_f32,
            },
            Section::Triangular {
                side_slope: f64::from(0.75_f32),
            },
        ),
        (
            Section::Circular {
                diameter: 1.2_f32,
            },
            Section::Circular {
                diameter: f64::from(1.2_f32),
            },
        ),
    ];
    for (s32, s64) in pairs {
        agree(
            manning_discharge(s32, depth, n, slope, k).unwrap(),
            manning_discharge(
                s64,
                f64::from(depth),
                f64::from(n),
                f64::from(slope),
                f64::from(k),
            )
            .unwrap(),
        );
        agree(
            chezy_discharge(s32, depth, c, slope).unwrap(),
            chezy_discharge(s64, f64::from(depth), f64::from(c), f64::from(slope)).unwrap(),
        );
        agree(
            critical_slope(s32, discharge, n, k, g).unwrap(),
            critical_slope(
                s64,
                f64::from(discharge),
                f64::from(n),
                f64::from(k),
                f64::from(g),
            )
            .unwrap(),
        );
    }
}
