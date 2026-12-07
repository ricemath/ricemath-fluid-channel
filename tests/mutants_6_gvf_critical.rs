//! Boundary tests for the mutation run of `gvf`, `critical`, `step`, `solve` and `energy`.
//!
//! The 17 mutants that the earlier tests did not catch are equivalent mutants (see
//! `docs/mutants/6-gvf-critical.md`). Each equivalence rests on an equality guard or an
//! exact-end rule that runs before the mutated comparison. These tests pin those guards and
//! rules, so that a later change that removes one makes the mutants visible again.
//! Reference values come from exact mathematics with small powers of two.

use ricemath_fluid_channel::critical_depth;
use ricemath_fluid_channel::energy::max_discharge_at_energy;
use ricemath_fluid_channel::gvf::{profile_class, Profile};
use ricemath_fluid_channel::normal::normal_depth;
use ricemath_fluid_channel::section::Section;
use ricemath_fluid_channel::step::{standard_step_depth, standard_step_profile, Reach};
use ricemath_fluid_channel::Error;

/// A rectangular section of width 2 with Q = 2 and g = 1 has q = 1, so `y_c = 1` exactly.
const RECT: Section<f64> = Section::Rectangular { width: 2.0 };

#[test]
fn profile_class_at_critical_depth_is_a_zone_boundary() {
    let yc = critical_depth(RECT, 2.0, 1.0).unwrap();
    assert_eq!(yc.to_bits(), 1.0_f64.to_bits());
    // Horizontal, adverse and mild slopes: the guard `depth == yc` runs before every
    // `depth > yc` comparison of the classification.
    for slope in [0.0, -0.01, 1.0e-6] {
        let r = profile_class(RECT, yc, 2.0, 0.013, slope, 1.0, 1.0);
        assert!(matches!(r, Err(Error::NoValue { .. })), "slope {slope}: {r:?}");
    }
    // One ulp above and below the boundary give the two zones.
    let up = f64::from_bits(yc.to_bits() + 1);
    let down = f64::from_bits(yc.to_bits() - 1);
    assert_eq!(profile_class(RECT, up, 2.0, 0.013, 0.0, 1.0, 1.0).unwrap(), Profile::H2);
    assert_eq!(profile_class(RECT, down, 2.0, 0.013, 0.0, 1.0, 1.0).unwrap(), Profile::H3);
    assert_eq!(profile_class(RECT, up, 2.0, 0.013, -0.01, 1.0, 1.0).unwrap(), Profile::A2);
    assert_eq!(profile_class(RECT, down, 2.0, 0.013, -0.01, 1.0, 1.0).unwrap(), Profile::A3);
}

#[test]
fn profile_class_at_normal_depth_is_a_zone_boundary() {
    // Mild slope (yn > yc) and steep slope (yn < yc).
    for slope in [1.0e-6, 0.5] {
        let yn = normal_depth(RECT, 2.0, 0.013, slope, 1.0).unwrap();
        let r = profile_class(RECT, yn, 2.0, 0.013, slope, 1.0, 1.0);
        assert!(matches!(r, Err(Error::NoValue { .. })), "slope {slope}: {r:?}");
        let up = f64::from_bits(yn.to_bits() + 1);
        let down = f64::from_bits(yn.to_bits() - 1);
        let (above, below) = if slope < 0.1 {
            (Profile::M1, Profile::M2)
        } else {
            (Profile::S2, Profile::S3)
        };
        assert_eq!(profile_class(RECT, up, 2.0, 0.013, slope, 1.0, 1.0).unwrap(), above);
        assert_eq!(profile_class(RECT, down, 2.0, 0.013, slope, 1.0, 1.0).unwrap(), below);
    }
}

#[test]
fn standard_step_depth_rejects_zero_dx_before_the_sign_test() {
    let r = standard_step_depth(RECT, 2.0, 0.013, 0.001, 1.0, 1.0, 1.5, 0.0);
    assert!(matches!(r, Err(Error::InvalidInput { name: "dx", .. })), "{r:?}");
    let r = standard_step_depth(RECT, 2.0, 0.013, 0.001, 1.0, 1.0, 1.5, -0.0);
    assert!(matches!(r, Err(Error::InvalidInput { name: "dx", .. })), "{r:?}");
}

#[test]
fn standard_step_profile_rejects_a_zero_station_before_the_sign_test() {
    let reach = Reach {
        discharge: 2.0,
        n: 0.013,
        slope: 0.001,
        k: 1.0,
        g: 1.0,
    };
    let mut depths = [0.0_f64; 2];
    for stations in [[0.0, 1.0], [-0.0, 1.0], [1.0, 0.0], [1.0, -0.0]] {
        let r = standard_step_profile(RECT, reach, 1.5, &stations, &mut depths);
        assert!(
            matches!(
                r,
                Err(Error::InvalidInput {
                    name: "stations",
                    ..
                })
            ),
            "{stations:?}: {r:?}"
        );
    }
}

#[test]
fn trapezoid_with_exact_unit_froude_at_the_rectangular_guess_returns_it() {
    // side slope 2^-1000: area (1 + 2^-1000) * 1 rounds to 1 and top width rounds to 1, so
    // Fr^2 at the rectangular guess y0 = 1 is exactly 1 (Q = b = g = 1). The solver returns
    // the end of the bracket whose value equals the target.
    let s = Section::Trapezoidal {
        bottom_width: 1.0,
        side_slope: f64::from_bits(0x0170_0000_0000_0000),
    };
    let yc = critical_depth(s, 1.0, 1.0).unwrap();
    assert_eq!(yc.to_bits(), 1.0_f64.to_bits());
}

#[test]
fn max_discharge_at_energy_with_the_bound_exactly_on_target() {
    // Rectangle b = 1, E = 3: lo = 2E/3 = 2 and y + A/(2T) = 3 exactly at lo.
    // Q = b * sqrt(g) * (2E/3)^1.5 = sqrt(2) * 2^1.5 = 4 exactly for g = 2.
    let s = Section::Rectangular { width: 1.0_f64 };
    let q = max_discharge_at_energy(s, 3.0, 2.0).unwrap();
    assert_eq!(q.to_bits(), 4.0_f64.to_bits());
}
