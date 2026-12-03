//! Exact and boundary regression tests for critical flow, energy, steps, and Float.

mod common;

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
    for x in [
        0.0_f64,
        -0.0,
        1.0,
        f64::MIN_POSITIVE,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert!(!Float::is_nan(x));
    }
    for x in [
        0.0_f32,
        -0.0,
        1.0,
        f32::MIN_POSITIVE,
        f32::INFINITY,
        f32::NEG_INFINITY,
    ] {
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
    let result = critical_depth(
        Section::Rectangular { width: 1.0_f64 },
        f64::from_bits(1),
        f64::MAX,
    );
    assert!(matches!(result, Err(Error::NoValue { .. })));
    let result = critical_depth(
        Section::Rectangular { width: 1.0_f32 },
        f32::from_bits(1),
        f32::MAX,
    );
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
        let section = Section::Trapezoidal {
            bottom_width: width,
            side_slope: 0.0,
        };
        let got = critical_depth(section, q, g).unwrap();
        assert!(
            (got - 1.0).abs() <= 4.0 * f64::EPSILON,
            "{width:e} {g:e}: {got}"
        );
    }
}

#[test]
fn circular_alternate_depth_can_end_at_the_diameter() {
    // A half-full circle has half the full area. Equality of the two energies
    // requires V_half^2 = 4/3 for D = g = 1.
    let s = Section::Circular { diameter: 1.0_f64 };
    let q = core::f64::consts::PI / 8.0 * (4.0_f64 / 3.0).sqrt();
    let mut found = false;
    for bits in q.to_bits() - 8..=q.to_bits() + 8 {
        let discharge = f64::from_bits(bits);
        let half = ricemath_fluid_channel::specific_energy(s, 0.5, discharge, 1.0).unwrap();
        let full = ricemath_fluid_channel::specific_energy(s, 1.0, discharge, 1.0).unwrap();
        if half.to_bits() == full.to_bits() {
            found = true;
            assert_eq!(alternate_depth(s, 0.5, discharge, 1.0), Ok(1.0));
        }
    }
    assert!(found, "the equal-energy endpoint must be exercised");
}

#[test]
fn circular_standard_step_accepts_the_full_depth_endpoint() {
    let s = Section::Circular { diameter: 1.0_f64 };
    assert_eq!(
        standard_step_depth(s, 0.01, f64::MIN_POSITIVE, 0.0, 1.0, 1.0, 1.0, 1.0),
        Ok(1.0)
    );
    let s = Section::Circular { diameter: 1.0_f32 };
    assert_eq!(
        standard_step_depth(s, 0.01, f32::MIN_POSITIVE, 0.0, 1.0, 1.0, 1.0, 1.0),
        Ok(1.0)
    );
}

#[test]
fn exact_square_critical_depths_do_not_depend_on_bracket_growth() {
    for c in [1.0_f64, 3.0, 5.0, 7.0, 9.0, 11.0, 16.0, 32.0] {
        let s = Section::Trapezoidal {
            bottom_width: 1.0,
            side_slope: 0.0,
        };
        // Q = c^3, g = width = 1 gives yc = c^2 exactly.
        let y = critical_depth(s, c * c * c, 1.0).unwrap();
        assert_eq!(y.to_bits(), (c * c).to_bits(), "c = {c}");
    }
    let s = Section::Trapezoidal {
        bottom_width: 1.0_f64,
        side_slope: 0.0,
    };
    assert_eq!(
        critical_depth(s, 2.0_f64.powi(530), 2.0_f64.powi(1000)),
        Ok(2.0_f64.powi(20))
    );
}

#[test]
fn stationary_steps_keep_exact_initial_upper_endpoints() {
    for c in [1.0_f64, 3.0, 5.0, 7.0, 9.0, 11.0, 16.0, 32.0] {
        let s = Section::Rectangular { width: 1.0 };
        let depth = 2.0 * c * c;
        let y = standard_step_depth(s, c * c * c, f64::MIN_POSITIVE, 0.0, 1.0, 1.0, depth, 1.0)
            .unwrap();
        assert_eq!(y.to_bits(), depth.to_bits(), "c = {c}");
    }
}

#[test]
fn alternate_depth_keeps_exact_integer_energy_partners() {
    let s = Section::Rectangular { width: 1.0_f64 };
    // With Q = ab and g = (a+b)/2, E(a) = E(b) = (a^2+ab+b^2)/(a+b).
    // These pairs give binary-exact energies and integer depths.
    assert_eq!(alternate_depth(s, 1.0, 3.0, 2.0), Ok(3.0));
    assert_eq!(alternate_depth(s, 3.0, 3.0, 2.0), Ok(1.0));
}

#[test]
fn small_circular_energy_maximum_has_a_valid_bracket() {
    let s = Section::Circular {
        diameter: 0.125_f64,
    };
    let q = max_discharge_at_energy(s, 0.01, 1.0).unwrap();
    assert!(q.is_finite() && q > 0.0);
}

fn fixture_result<T: Float>(table: &common::Table, row: &[String]) -> Option<T> {
    if !matches!(
        row[table.col("function")].as_str(),
        "critical_depth" | "alternate_depth" | "standard_step_depth" | "max_discharge_at_energy"
    ) {
        return None;
    }
    let a = common::args::<T>(table, row);
    let s = common::section::<T>(&row[table.col("variant")]);
    match row[table.col("function")].as_str() {
        "critical_depth" => critical_depth(s, a[0], a[1]).ok(),
        "alternate_depth" => alternate_depth(s, a[0], a[1], a[2]).ok(),
        "standard_step_depth" => {
            standard_step_depth(s, a[0], a[1], a[2], a[3], a[4], a[5], a[6]).ok()
        }
        "max_discharge_at_energy" => max_discharge_at_energy(s, a[0], a[1]).ok(),
        _ => None,
    }
}

fn probe_oracle_bits<T: Float>(file: &str) {
    let table = common::Table::read_file(file);
    let mut indices = Vec::new();
    for (index, row) in table.rows.iter().enumerate() {
        if row[table.col("error")] != "-" {
            continue;
        }
        let Some(got) = fixture_result::<T>(&table, row) else {
            continue;
        };
        let want = T::from_f64(common::num(&row[table.col("o")]));
        if got.to_f64().to_bits() == want.to_f64().to_bits() {
            indices.push(index);
        }
    }
    println!("{file}: {indices:?}");
}

#[test]
fn probe_fixture_bits() {
    probe_oracle_bits::<f64>("values.tsv");
    probe_oracle_bits::<f32>("values_f32.tsv");
    probe_oracle_bits::<f64>("../data/energy_curve.tsv");
    probe_oracle_bits::<f32>("../data/energy_curve_f32.tsv");
}
