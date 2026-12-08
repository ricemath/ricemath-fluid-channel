//! Growth-length tests for the mutation run of `critical` and `solve` (row 8).
//!
//! The 17 mutants that the earlier tests did not catch are equivalent mutants (see
//! `docs/mutants/8-gvf-critical.md`). Three of them (`*` to `/` in the start brackets of
//! `critical_depth`) start from a wrong bracket and need two more growth steps than the real code
//! before they reach the same bracket. They stay equivalent only because the growth limit of the
//! solver is larger than the number of halvings that the floating-point range allows. This file
//! pins that fact: a trapezoid whose bottom-width estimate `y0` is far above the true critical
//! depth must still give a depth with a Froude number of 1. Reference values come from exact
//! mathematics (Fr = 1 at the critical depth).

use ricemath_fluid_channel::section::Section;
use ricemath_fluid_channel::{critical_depth, froude_number};

#[test]
fn trapezoid_with_a_far_start_still_reaches_unit_froude_f64() {
    // A bed width of 2^-e and side slope 1: y0 = (q / b)^(2/3) = 2^(2e/3), but the true critical
    // depth is near that of the triangle (about 1), so the bracket halves about 2e/3 times.
    for e in [10_i32, 300, 600, 1000] {
        let s = Section::Trapezoidal {
            bottom_width: 2.0_f64.powi(-e),
            side_slope: 1.0,
        };
        let yc = critical_depth(s, 1.0, 1.0).unwrap();
        assert!(yc > 0.5 && yc < 2.0, "e {e}: {yc}");
        let fr = froude_number(s, yc, 1.0, 1.0).unwrap();
        assert!((fr - 1.0).abs() < 1e-12, "e {e}: {fr}");
    }
}

#[test]
fn trapezoid_with_a_far_start_still_reaches_unit_froude_f32() {
    for e in [10_i32, 80, 120] {
        let s = Section::Trapezoidal {
            bottom_width: 2.0_f32.powi(-e),
            side_slope: 1.0,
        };
        let yc = critical_depth(s, 1.0, 1.0).unwrap();
        assert!(yc > 0.5 && yc < 2.0, "e {e}: {yc}");
        let fr = froude_number(s, yc, 1.0, 1.0).unwrap();
        assert!((fr - 1.0).abs() < 1e-5, "e {e}: {fr}");
    }
}

