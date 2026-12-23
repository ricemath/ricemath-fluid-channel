//! The `_propagate` gradients of the uniform-flow functions against central differences of the
//! plain functions (a check of the algebra only; the oracle file is the reference of record).

use ricemath_fluid_channel::Section;
use ricemath_fluid_channel::uncertain::{Measured, UncertainError};
use ricemath_fluid_channel::uniform::*;

const SECTIONS: [Section<f64>; 3] = [
    Section::Trapezoidal {
        bottom_width: 3.0,
        side_slope: 1.5,
    },
    Section::Circular { diameter: 2.5 },
    Section::Triangular { side_slope: 2.0 },
];

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 2e-6 * (a.abs() + b.abs()) + 1e-12
}

/// Central difference of `f` in the slot `i` of `x`.
fn fd(f: &dyn Fn(&[f64; 4]) -> f64, x: [f64; 4], i: usize) -> f64 {
    let h = 1e-6 * x[i].abs();
    let (mut a, mut b) = (x, x);
    a[i] += h;
    b[i] -= h;
    (f(&a) - f(&b)) / (2.0 * h)
}

#[test]
fn manning_chezy_gradients_match_differences() {
    for s in SECTIONS {
        let sd = [0.0; 5];
        let r = chezy_discharge_propagate(s, 1.2, 55.0, 0.002, sd, None).unwrap();
        let f = |x: &[f64; 4]| chezy_discharge(s, x[0], x[1], x[2]).unwrap();
        for (i, k) in [(0, 2), (1, 3), (2, 4)] {
            assert!(close(r.gradient[k], fd(&f, [1.2, 55.0, 0.002, 0.0], i)));
        }
        let sd = [0.0; 6];
        let r = manning_discharge_propagate(s, 1.2, 0.013, 0.002, 1.0, sd, None).unwrap();
        let f = |x: &[f64; 4]| manning_discharge(s, x[0], x[1], x[2], x[3]).unwrap();
        for i in 0..4 {
            assert!(close(
                r.gradient[i + 2],
                fd(&f, [1.2, 0.013, 0.002, 1.0], i)
            ));
        }
        let r = manning_roughness_propagate(s, 1.2, 9.0, 0.002, 1.0, sd, None).unwrap();
        let f = |x: &[f64; 4]| manning_roughness(s, x[0], x[1], x[2], x[3]).unwrap();
        for i in 0..4 {
            assert!(close(r.gradient[i + 2], fd(&f, [1.2, 9.0, 0.002, 1.0], i)));
        }
        let r = chezy_coefficient_propagate(s, 1.2, 9.0, 0.002, [0.0; 5], None).unwrap();
        let f = |x: &[f64; 4]| chezy_coefficient(s, x[0], x[1], x[2]).unwrap();
        for i in 0..3 {
            assert!(close(r.gradient[i + 2], fd(&f, [1.2, 9.0, 0.002, 0.0], i)));
        }
        let r =
            mean_boundary_shear_stress_propagate(s, 1.2, 0.002, 1000.0, 9.81, sd, None).unwrap();
        let f = |x: &[f64; 4]| mean_boundary_shear_stress(s, x[0], x[1], x[2], x[3]).unwrap();
        for i in 0..4 {
            assert!(close(
                r.gradient[i + 2],
                fd(&f, [1.2, 0.002, 1000.0, 9.81], i)
            ));
        }
    }
}

#[test]
fn critical_slope_gradient_uses_the_implicit_depth() {
    for s in SECTIONS {
        let r = critical_slope_propagate(s, 6.0, 0.013, 1.0, 9.81, [0.0; 6], None).unwrap();
        let f = |x: &[f64; 4]| critical_slope(s, x[0], x[1], x[2], x[3]).unwrap();
        for i in 0..4 {
            assert!(
                close(r.gradient[i + 2], fd(&f, [6.0, 0.013, 1.0, 9.81], i)),
                "{s:?} {i}"
            );
        }
    }
}

#[test]
fn value_bits_and_exact_inputs() {
    let s = Section::Rectangular {
        width: Measured::exact(4.0_f64),
    };
    let r = manning_discharge_u(
        s,
        Measured::exact(2.0),
        Measured::exact(0.013),
        Measured::exact(0.001),
        Measured::exact(1.0),
    )
    .unwrap();
    let plain = manning_discharge(
        Section::Rectangular { width: 4.0_f64 },
        2.0,
        0.013,
        0.001,
        1.0,
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert_eq!(r.std_dev, 0.0);
}

#[test]
fn zero_slope_is_unavailable_only_when_uncertain() {
    let s = |sd| Section::Rectangular {
        width: Measured::new(4.0_f64, sd).unwrap(),
    };
    let call = |sd_slope| {
        manning_discharge_u(
            s(0.0),
            Measured::exact(2.0),
            Measured::exact(0.013),
            Measured::new(0.0, sd_slope).unwrap(),
            Measured::exact(1.0),
        )
    };
    assert_eq!(call(0.0).unwrap().std_dev, 0.0);
    assert!(matches!(call(0.001), Err(UncertainError::Unavailable(_))));
}
