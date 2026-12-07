//! Guard tests for the fifth mutation group (gvf, critical, step, solve, energy).
//!
//! The mutants of this group change a strict comparison to a non-strict one (or change the
//! first bracket of a solver). `docs/mutants/5-gvf-critical.md` shows that each is equivalent,
//! because an earlier guard removes the equal case. These tests pin those guards at the exact
//! boundary, so that a change to a guard makes the mutant visible again.

use ricemath_fluid_channel::energy::max_discharge_at_energy;
use ricemath_fluid_channel::gvf::{Profile, profile_class};
use ricemath_fluid_channel::normal_depth;
use ricemath_fluid_channel::step::{Reach, standard_step_depth, standard_step_profile};
use ricemath_fluid_channel::{Error, Section};

const BOUNDARY: &str = "depth is on a profile zone boundary";

fn up(x: f64) -> f64 {
    f64::from_bits(x.to_bits() + 1)
}

fn down(x: f64) -> f64 {
    f64::from_bits(x.to_bits() - 1)
}

fn unit_rectangle() -> Section<f64> {
    Section::Rectangular { width: 1.0 }
}

#[test]
fn profile_class_rejects_the_exact_critical_depth_on_every_slope() {
    // Q = b = g = 1 gives y_c = (Q^2 / (b^2 g))^(1/3) = 1 exactly.
    let s = unit_rectangle();
    for slope in [0.0, -1e-3, 1e-3, 0.5] {
        assert_eq!(
            profile_class(s, 1.0, 1.0, 0.013, slope, 1.0, 1.0),
            Err(Error::NoValue { reason: BOUNDARY }),
            "slope {slope}"
        );
    }
}

#[test]
fn profile_class_neighbours_of_the_critical_depth_take_their_zones() {
    let s = unit_rectangle();
    let class = |depth: f64, slope: f64| profile_class(s, depth, 1.0, 0.013, slope, 1.0, 1.0);
    assert_eq!(class(up(1.0), 0.0), Ok(Profile::H2));
    assert_eq!(class(down(1.0), 0.0), Ok(Profile::H3));
    assert_eq!(class(up(1.0), -1e-3), Ok(Profile::A2));
    assert_eq!(class(down(1.0), -1e-3), Ok(Profile::A3));
}

#[test]
fn profile_class_rejects_the_exact_normal_depth_and_splits_its_neighbours() {
    // Mild (S = 1e-3) and steep (S = 0.05) slopes of a 1 m rectangle with Q = 1, g = 9.81.
    let s = unit_rectangle();
    let (q, n, k, g) = (1.0, 0.013, 1.0, 9.81);
    for (slope, above, below) in [
        (1e-3, Profile::M1, Profile::M2),
        (0.05, Profile::S2, Profile::S3),
    ] {
        let yn = normal_depth(s, q, n, slope, k).unwrap();
        assert_eq!(
            profile_class(s, yn, q, n, slope, k, g),
            Err(Error::NoValue { reason: BOUNDARY }),
            "slope {slope}"
        );
        assert_eq!(profile_class(s, up(yn), q, n, slope, k, g), Ok(above));
        assert_eq!(profile_class(s, down(yn), q, n, slope, k, g), Ok(below));
    }
}

#[test]
fn standard_step_rejects_both_signed_zero_lengths() {
    let s = unit_rectangle();
    for dx in [0.0, -0.0] {
        assert!(matches!(
            standard_step_depth(s, 1.0, 0.013, 1e-3, 1.0, 1.0, 2.0, dx),
            Err(Error::InvalidInput { name: "dx", .. })
        ));
    }
    // A subcritical depth (2 > y_c = 1) with a downstream step is out of range.
    assert!(matches!(
        standard_step_depth(s, 1.0, 0.013, 1e-3, 1.0, 1.0, 2.0, -1.0),
        Err(Error::OutOfRange { name: "dx", .. })
    ));
}

#[test]
fn standard_step_profile_rejects_signed_zero_stations() {
    let s = unit_rectangle();
    let reach = Reach {
        discharge: 1.0,
        n: 0.013,
        slope: 1e-3,
        k: 1.0,
        g: 1.0,
    };
    let cases: [&[f64]; 6] = [
        &[0.0],
        &[-0.0],
        &[0.0, 1.0],
        &[-0.0, -1.0],
        &[1.0, -0.0],
        &[1.0, -2.0],
    ];
    for stations in cases {
        let mut depths = [7.0; 2];
        let depths = &mut depths[..stations.len()];
        assert!(
            matches!(
                standard_step_profile(s, reach, 2.0, stations, depths),
                Err(Error::InvalidInput {
                    name: "stations",
                    ..
                })
            ),
            "stations {stations:?}"
        );
        assert!(depths.iter().all(|&d| d.to_bits() == 7.0_f64.to_bits()));
    }
}

#[test]
fn energy_maximum_at_the_exact_lower_bound_keeps_its_bits() {
    // b = 2, E = 3, g = 2: the lower bound 2E/3 = 2 is the critical depth, because
    // 2 + A / (2 T) = 2 + 4 / 4 = 3 = E. Then Q = A sqrt(g A / T) = 4 sqrt(4) = 8.
    let s = Section::Rectangular { width: 2.0_f64 };
    let q = max_discharge_at_energy(s, 3.0, 2.0).unwrap();
    assert_eq!(q.to_bits(), 8.0_f64.to_bits());
}
