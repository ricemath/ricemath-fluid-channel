//! Boundary pins for the places listed in `docs/mutants/10-gvf-critical.md` (row 10).
//! The listed mutants are equivalent; these tests pin the visible behaviour at the boundaries.

use ricemath_fluid_channel::section::Section;
use ricemath_fluid_channel::step::Reach;
use ricemath_fluid_channel::{
    critical_depth, froude_number, profile_class, standard_step_depth, standard_step_profile,
};

#[test]
fn profile_class_on_a_zone_boundary_is_an_error() {
    let s = Section::Rectangular { width: 2.0_f64 };
    let yc = critical_depth(s, 3.0, 9.81).unwrap();
    for slope in [0.001, 0.0, -0.001] {
        assert!(profile_class(s, yc, 3.0, 0.013, slope, 1.0, 9.81).is_err());
    }
}

#[test]
fn critical_depth_gives_unit_froude_for_all_sections() {
    let sections = [
        Section::Rectangular { width: 2.0_f64 },
        Section::Triangular { side_slope: 1.5 },
        Section::Trapezoidal {
            bottom_width: 2.0,
            side_slope: 1.5,
        },
        Section::Circular { diameter: 1.2 },
    ];
    for s in sections {
        for q in [0.05_f64, 0.5, 1.0] {
            let yc = critical_depth(s, q, 9.81).unwrap();
            let fr = froude_number(s, yc, q, 9.81).unwrap();
            assert!((fr - 1.0).abs() < 1e-9, "{fr}");
        }
    }
}

#[test]
fn standard_step_depth_rejects_zero_and_wrong_sign_dx() {
    let s = Section::Rectangular { width: 2.0_f64 };
    let yc = critical_depth(s, 3.0, 9.81).unwrap();
    let y = yc * 2.0;
    for dx in [0.0, -0.0, -5.0] {
        assert!(standard_step_depth(s, 3.0, 0.013, 0.001, 1.0, 9.81, y, dx).is_err());
    }
}

#[test]
fn standard_step_profile_rejects_zero_stations() {
    let s = Section::Rectangular { width: 2.0_f64 };
    let yc = critical_depth(s, 3.0, 9.81).unwrap();
    let reach = Reach {
        discharge: 3.0,
        n: 0.013,
        slope: 0.001,
        k: 1.0,
        g: 9.81,
    };
    for st in [[0.0_f64, 5.0], [5.0, 0.0], [-0.0, 5.0], [0.0, -5.0]] {
        let mut out = [0.0_f64; 2];
        assert!(standard_step_profile(s, reach, yc * 2.0, &st, &mut out).is_err());
    }
}
