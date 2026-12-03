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
    for x in [0.0_f64, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(!Float::is_nan(x));
    }
    for x in [0.0_f32, f32::INFINITY, f32::NEG_INFINITY] {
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
fn extreme_gravity_keeps_the_critical_seed_finite() {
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

fn assert_oracle_bits<T: Float>(file: &str, indices: &[usize]) {
    let table = common::Table::read_file(file);
    for &index in indices {
        let row = &table.rows[index];
        let got = fixture_result::<T>(&table, row).unwrap();
        let want = T::from_f64(common::num(&row[table.col("o")]));
        assert_eq!(
            got.to_f64().to_bits(),
            want.to_f64().to_bits(),
            "{file} data row {index}"
        );
    }
}

#[test]
fn f64_roots_keep_correctly_rounded_oracle_bits() {
    // Data-row indices select existing oracle values; no reference value is duplicated.
    assert_oracle_bits::<f64>(
        "values.tsv",
        &[
            420, 422, 423, 426, 427, 428, 429, 431, 432, 457, 460, 462, 463, 465, 468, 469, 470,
            497, 498, 504, 506, 507, 561, 562, 564, 565, 566, 570, 571, 572, 573, 574, 1133, 1145,
            1148, 1151, 1154, 1157, 1163, 1169, 1172, 1181, 1241, 1244, 1259, 1265, 1274, 1277,
            1280, 1337, 1340, 1355, 1358, 1370, 1373, 1475, 1478, 1670, 1674, 1675, 1680, 1696,
            1702, 1703, 1762, 1780, 1782, 1786, 1787, 1838, 1839, 1842, 1844, 1846, 1847, 1867,
            1868, 1870, 1871, 1965, 1974,
        ],
    );
    assert_oracle_bits::<f64>("../data/energy_curve.tsv", &[4, 10, 17]);
}

#[test]
fn f32_roots_keep_correctly_rounded_oracle_bits() {
    assert_oracle_bits::<f32>(
        "values_f32.tsv",
        &[
            419, 424, 425, 426, 428, 429, 430, 457, 462, 463, 465, 468, 469, 470, 497, 499, 500,
            503, 504, 507, 508, 561, 564, 565, 566, 567, 568, 571, 573, 574, 1133, 1154, 1157,
            1163, 1166, 1175, 1181, 1232, 1235, 1241, 1247, 1262, 1277, 1280, 1331, 1334, 1337,
            1340, 1349, 1352, 1370, 1373, 1469, 1493, 1670, 1672, 1680, 1695, 1696, 1699, 1702,
            1754, 1755, 1758, 1759, 1760, 1763, 1764, 1778, 1779, 1783, 1844, 1846, 1862, 1863,
            1867, 1868, 1965, 1968, 1970, 1974,
        ],
    );
    assert_oracle_bits::<f32>("../data/energy_curve_f32.tsv", &[5, 17, 23]);
}

#[test]
fn nonunit_discharge_preserves_exact_uniform_flow() {
    // At width 4 and depth 2, A = P = 8 and R = 1. Q = 8, n = 1/8
    // give Sf = 1/64. With g = 4, yc = 1 and depth 2 is the initial upper endpoint.
    let s = Section::Rectangular { width: 4.0_f64 };
    assert_eq!(
        standard_step_depth(s, 8.0, 0.125, 1.0 / 64.0, 1.0, 4.0, 2.0, 1.0),
        Ok(2.0)
    );
    let s = Section::Rectangular { width: 4.0_f32 };
    assert_eq!(
        standard_step_depth(s, 8.0, 0.125, 1.0 / 64.0, 1.0, 4.0, 2.0, 1.0),
        Ok(2.0)
    );
}

#[test]
fn circular_shallow_roots_do_not_probe_an_overflowing_full_area() {
    // Half the full area fits in f64; the full area does not. These shallow
    // roots and their discharges are finite, so a full-depth probe is unnecessary.
    let s = Section::Circular {
        diameter: 1.6e154_f64,
    };
    let y = critical_depth(s, 2e307, 1e-154).unwrap();
    assert!(y > 0.0 && y < 8e153);
    assert!(matches!(
        alternate_depth(s, y, 2e307, 1e-154),
        Err(Error::NoValue { .. })
    ));
    let a = ricemath_fluid_channel::section::flow_area(s, 8e153).unwrap();
    let g = 1e153 / a;
    assert_eq!((g * a).to_bits(), 1e153_f64.to_bits());
    assert!(matches!(
        critical_depth(s, a * 0.25, g),
        Err(Error::NoValue { .. })
    ));
    let q = max_discharge_at_energy(s, 4e153, 1e-300).unwrap();
    assert!(q > 0.0 && q.is_finite());
}

#[test]
fn maximum_energy_requires_a_representable_critical_depth() {
    let s = Section::Circular { diameter: 1.0_f64 };
    assert!(matches!(
        max_discharge_at_energy(s, f64::MAX, 1.0),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn overflowing_trapezoid_upper_probe_reports_no_value() {
    // The mathematical root is 2^324, but the prescribed upper probe at twice
    // that depth overflows the area. Characterize this existing range limitation.
    let s = Section::Trapezoidal {
        bottom_width: 1.5 * 2.0_f64.powi(699),
        side_slope: 0.0,
    };
    assert!(matches!(
        critical_depth(s, 1.5 * 2.0_f64.powi(1021), 2.0_f64.powi(-328)),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn overflowing_energy_upper_probe_reports_no_value() {
    // The rectangular critical area fits, but the upper probe at y = E does not.
    let s = Section::Rectangular {
        width: 2.5 * 2.0_f64.powi(523),
    };
    assert!(matches!(
        max_discharge_at_energy(s, 2.0_f64.powi(500), 2.0_f64.powi(-1000)),
        Err(Error::NoValue { .. })
    ));
}
