//! Exact and boundary regression tests for critical flow, energy, steps, and Float.

use ricemath_fluid_channel::energy::{energy_discharge, max_discharge_at_energy};
use ricemath_fluid_channel::{
    Error, Float, Section, alternate_depth, critical_depth, standard_step_depth,
};

#[test]
fn float_equal_arguments_keep_the_second_zero_sign() {
    for (a, b) in [(0.0_f64, -0.0_f64), (-0.0, 0.0)] {
        assert_eq!(Float::min(a, b).to_bits(), b.to_bits());
        assert_eq!(Float::max(a, b).to_bits(), b.to_bits());
    }
    for (a, b) in [(0.0_f32, -0.0_f32), (-0.0, 0.0)] {
        assert_eq!(Float::min(a, b).to_bits(), b.to_bits());
        assert_eq!(Float::max(a, b).to_bits(), b.to_bits());
    }
}

#[test]
fn nan_classification_rejects_finite_values_and_infinities() {
    for x in [0.0_f64, -0.0, 1.0, f64::MIN_POSITIVE, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(!Float::is_nan(x));
    }
    for x in [0.0_f32, -0.0, 1.0, f32::MIN_POSITIVE, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(!Float::is_nan(x));
    }
}

fn energy_boundaries<T: Float>() {
    let s = Section::Rectangular { width: T::ONE };
    // At yc = 1, E = 3/2 for Q = g = 1: both branches share the same root.
    assert_eq!(alternate_depth(s, T::ONE, T::ONE, T::ONE), Ok(T::ONE));
    assert_eq!(energy_discharge(s, T::ONE, T::ONE, T::ONE), Ok(T::ZERO));
    assert_eq!(
        max_discharge_at_energy(s, T::from_f64(1.5), T::ONE),
        Ok(T::ONE)
    );
}

#[test]
fn energy_endpoints_are_inclusive() {
    energy_boundaries::<f32>();
    energy_boundaries::<f64>();
}

fn critical_and_step_boundaries<T: Float>() {
    let s = Section::Rectangular { width: T::ONE };
    assert_eq!(critical_depth(s, T::ONE, T::ONE), Ok(T::ONE));
    // At critical depth the chosen branch is supercritical, so positive dx is rejected.
    assert!(matches!(
        standard_step_depth(s, T::ONE, T::ONE, T::ZERO, T::ONE, T::ONE, T::ONE, T::ONE),
        Err(Error::OutOfRange { name: "dx", .. })
    ));
    // A width-one, depth-one section has R = 1/3. k = 3 makes Sf = cbrt(1/3)^-4 / 9.
    // Tiny roughness makes its square underflow: the energy balance is exactly unchanged.
    let tiny = T::MIN_POSITIVE;
    assert_eq!(
        standard_step_depth(s, T::ONE, tiny, T::ZERO, T::ONE, T::ONE, T::ONE, -T::ONE),
        Ok(T::ONE)
    );
}

#[test]
fn critical_step_accepts_an_exact_root_on_its_branch() {
    critical_and_step_boundaries::<f32>();
    critical_and_step_boundaries::<f64>();
}

#[test]
fn underflowed_critical_depth_is_not_zero_success() {
    let result = critical_depth(Section::Rectangular { width: 1.0_f64 }, f64::from_bits(1), f64::MAX);
    assert!(matches!(result, Err(Error::NoValue { .. })));
    let result = critical_depth(Section::Rectangular { width: 1.0_f32 }, f32::from_bits(1), f32::MAX);
    assert!(matches!(result, Err(Error::NoValue { .. })));
}

#[test]
fn vertical_trapezoid_has_the_rectangular_critical_depth_at_extreme_scales() {
    // Q = width * sqrt(g), hence the exact critical depth is one.
    for (width, g, q) in [
        (2.0_f64.powi(600), 1.0, 2.0_f64.powi(600)),
        (2.0_f64.powi(-600), 1.0, 2.0_f64.powi(-600)),
        (1.0, 2.0_f64.powi(1000), 2.0_f64.powi(500)),
        (1.0, 2.0_f64.powi(-1000), 2.0_f64.powi(-500)),
    ] {
        let section = Section::Trapezoidal { bottom_width: width, side_slope: 0.0 };
        let got = critical_depth(section, q, g).unwrap();
        assert!((got - 1.0).abs() <= 4.0 * f64::EPSILON, "{width:e} {g:e}: {got}");
    }
}

#[test]
fn circular_alternate_depth_can_end_at_the_diameter() {
    // Tiny Q rounds all kinetic heads to zero, so E(y) = y exactly.
    // The critical root is still positive, and E(D) is strictly above E(yc).
    let s = Section::Circular { diameter: 1.0_f64 };
    let y = alternate_depth(s, 1.0, 1e-80, 1.0).unwrap();
    assert!(y > 0.0 && y < 1.0);
}
