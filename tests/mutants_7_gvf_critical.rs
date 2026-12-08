//! Overflow and end-value tests for the mutation run of `critical`, `energy` and `solve`.
//!
//! The 17 mutants that the earlier tests did not catch are equivalent mutants (see
//! `docs/mutants/7-gvf-critical.md`). Rows 5 and 6 pin the equality guards. This file pins
//! the facts that keep the equivalences true at the edge of the floating-point range: the
//! Froude number of a full circular pipe is exactly zero (so a bracket that starts at the
//! diameter grows back to the real bracket), and an exact lower-bound root of the energy curve
//! is kept even when the upper bound overflows the flow area. Reference values come from exact
//! mathematics with powers of two.

use ricemath_fluid_channel::energy::max_discharge_at_energy;
use ricemath_fluid_channel::section::Section;
use ricemath_fluid_channel::{critical_depth, froude_number};

#[test]
fn full_circular_pipe_has_a_froude_number_of_exactly_zero() {
    // The top width of a full pipe is 0, so Fr = V * sqrt(T / (g A)) = 0 for any discharge.
    for d in [1.0_f64, 0.5, 2.0_f64.powi(500)] {
        let s = Section::Circular { diameter: d };
        let fr = froude_number(s, d, 1.0, 9.0).unwrap();
        assert_eq!(fr.to_bits(), 0.0_f64.to_bits(), "diameter {d}");
    }
    let s32 = Section::Circular { diameter: 1.0_f32 };
    assert_eq!(froude_number(s32, 1.0, 1.0, 9.0).unwrap().to_bits(), 0);
}

#[test]
fn circular_critical_depth_is_inside_the_pipe_with_unit_froude() {
    // Small and large flows: the result is inside the pipe, on either side of d/2.
    for q in [0.0625_f64, 1.0, 4.0] {
        let s = Section::Circular { diameter: 1.0 };
        let yc = critical_depth(s, q, 1.0).unwrap();
        assert!(yc > 0.0 && yc < 1.0, "q {q}: {yc}");
        // At y_c the Froude number is 1 to the tolerance of the solver.
        let fr = froude_number(s, yc, q, 1.0).unwrap();
        assert!((fr - 1.0).abs() < 1e-12, "q {q}: {fr}");
    }
}

#[test]
fn energy_maximum_keeps_an_exact_lower_bound_when_the_upper_bound_overflows() {
    // Rectangle of width b = 2^1022 and E = 4.5: the lower bound is y = 2E/3 = 3 and
    // f(3) = 3 + A / (2 T) = 3 + 1.5 = E exactly. At y = E the area 4.5 * 2^1022 overflows
    // to infinity, so f(E) is infinite. The result must still be y_c = 3, and
    // Q = A sqrt(g A / T) = 3 b * sqrt(0.1875 * 3) = 3 b * 0.75 = 2.25 * 2^1022.
    let b = 2.0_f64.powi(1022);
    let s = Section::Rectangular { width: b };
    let q = max_discharge_at_energy(s, 4.5, 0.1875).unwrap();
    assert_eq!(q.to_bits(), (2.25 * b).to_bits());

    // The same case in f32: b = 2^126, so 4.5 * b overflows and 3 * b does not.
    let b32 = 2.0_f32.powi(126);
    let s32 = Section::Rectangular { width: b32 };
    let q32 = max_discharge_at_energy(s32, 4.5, 0.1875).unwrap();
    assert_eq!(q32.to_bits(), (2.25 * b32).to_bits());
}
