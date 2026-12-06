//! Exact roots and branch boundaries for the third mutation regression group.
use ricemath_fluid_channel::weir::trapezoidal_weir_head;
mod common;

use ricemath_fluid_channel::{Error, Float, Section, critical_depth, sequent_depth};

#[test]
fn zero_side_slope_critical_root_is_exact() {
    // A trapezoid with vertical sides is a rectangle: Q=b=g=1 gives yc=1.
    let section = Section::Trapezoidal {
        bottom_width: 1.0_f64,
        side_slope: 0.0,
    };
    assert_eq!(
        critical_depth(section, 1.0, 1.0).unwrap().to_bits(),
        1.0_f64.to_bits()
    );
}

#[test]
fn critical_jump_returns_the_same_depth() {
    // The triangular critical relation gives yc=1 for Q=z=1 and g=2.
    let section = Section::Triangular {
        side_slope: 1.0_f64,
    };
    assert_eq!(
        sequent_depth(section, 1.0, 1.0, 2.0).unwrap().to_bits(),
        1.0_f64.to_bits()
    );
}

#[test]
fn triangular_jump_has_exact_momentum_pair() {
    // For z=g=1, depths 1 and 2 have equal momentum when Q²=28/9.
    let section = Section::Triangular {
        side_slope: 1.0_f64,
    };
    let q = Float::sqrt(28.0 / 9.0);
    let depth = sequent_depth(section, 1.0, q, 1.0).unwrap();
    assert!((depth - 2.0).abs() <= 4.0 * f64::EPSILON);
}

#[test]
fn rectangular_crest_inverse_at_exact_unit_head() {
    // With z=0, b=3, cd=1/2, g=1/2 the discharge at head 1 is exactly 1.
    let depth = trapezoidal_weir_head(3.0_f64, 0.0, 1.0, 0.5, 0.5).unwrap();
    assert!((depth - 1.0).abs() <= f64::EPSILON);
}

#[test]
fn circular_jump_rejects_a_partner_above_the_crown() {
    assert!(matches!(
        sequent_depth(Section::Circular { diameter: 1.0_f64 }, 0.01, 1.0, 1.0),
        Err(Error::NoValue {
            reason: "the sequent depth exceeds the circular diameter"
        })
    ));
}

#[test]
fn high_order_circle_coefficients_keep_their_negative_signs() {
    // Both series alternate signs at these terms, including terms below result precision.
    assert!(ricemath_fluid_channel::section::G_SERIES[core::hint::black_box(11)] < 0.0);
    assert!(ricemath_fluid_channel::section::F_SERIES[core::hint::black_box(11)] < 0.0);
}

#[test]
fn circular_jump_can_end_exactly_at_the_crown() {
    // At D=g=1, equal momenta at y=1/2 and y=1 require Q²=(pi/8 - 1/12) pi/4.
    let section = Section::Circular { diameter: 1.0_f64 };
    let mut exercised = false;
    for g in [1.0_f64, 2.0, 3.0, 5.0, 7.0, 10.0] {
        let q =
            ((core::f64::consts::PI / 8.0 - 1.0 / 12.0) * core::f64::consts::PI / 4.0 * g).sqrt();
        for bits in q.to_bits() - 8..=q.to_bits() + 8 {
            let discharge = f64::from_bits(bits);
            let half = ricemath_fluid_channel::specific_force(section, 0.5, discharge, g).unwrap();
            let full = ricemath_fluid_channel::specific_force(section, 1.0, discharge, g).unwrap();
            if half.to_bits() == full.to_bits() {
                exercised = true;
                assert_eq!(sequent_depth(section, 0.5, discharge, g), Ok(1.0));
            }
        }
    }
    assert!(exercised);
}

#[test]
fn roots_keep_correctly_rounded_oracle_bits() {
    assert_oracle_bits::<f64>(
        "values.tsv",
        &[
            1134, 1137, 1143, 1152, 1170, 1176, 1230, 1251, 1266, 1278, 1338, 1344, 1350, 1359,
            1362, 1374, 1377, 1467, 1470, 1485, 1488, 1494,
        ],
    );
    assert_oracle_bits::<f32>(
        "values_f32.tsv",
        &[
            1140, 1155, 1161, 1164, 1185, 1242, 1245, 1248, 1251, 1260, 1266, 1272, 1326, 1329,
            1338, 1341, 1344, 1347, 1350, 1356, 1362, 1377, 1488, 1507,
        ],
    );
    assert_oracle_bits::<f64>("../data/weir_heads.tsv", &[11, 12, 13, 15, 17, 18]);
    assert_oracle_bits::<f32>("../data/weir_heads_f32.tsv", &[11, 13, 14, 16, 17, 18]);
}
fn assert_oracle_bits<T: Float>(file: &str, indices: &[usize]) {
    let table = common::Table::read_file(file);
    for &index in indices {
        let row = &table.rows[index];
        if row[table.col("error")] != "-" {
            continue;
        }
        let a = common::args::<T>(&table, row);
        let got = match row[table.col("function")].as_str() {
            "sequent_depth" => sequent_depth(
                common::section::<T>(&row[table.col("variant")]),
                a[0],
                a[1],
                a[2],
            ),
            "trapezoidal_weir_head" => trapezoidal_weir_head(a[0], a[1], a[2], a[3], a[4]),
            _ => continue,
        }
        .unwrap();
        let want = T::from_f64(common::num(&row[table.col("o")]));
        assert_eq!(
            got.to_f64().to_bits(),
            want.to_f64().to_bits(),
            "{file} row {index}"
        );
    }
}

#[test]
fn critical_triangular_jump_does_not_probe_an_overflowing_lower_depth() {
    // Q=2^511, g=2^1023, z=1 give yc=1 exactly; halving y overflows Q²/A.
    let section = Section::Triangular {
        side_slope: 1.0_f64,
    };
    assert_eq!(
        sequent_depth(section, 1.0, 2.0_f64.powi(511), 2.0_f64.powi(1023)),
        Ok(1.0)
    );
}

#[test]
fn weir_oracle_bits_are_preserved_under_power_of_two_scaling() {
    scaled_weir::<f64>("../data/weir_heads.tsv", &[11, 12, 13, 15, 17, 18]);
    scaled_weir::<f32>("../data/weir_heads_f32.tsv", &[11, 13, 14, 16, 17, 18]);
}
fn scaled_weir<T: Float>(file: &str, indices: &[usize]) {
    let table = common::Table::read_file(file);
    for &index in indices {
        let row = &table.rows[index];
        let a = common::args::<T>(&table, row);
        let oracle = T::from_f64(common::num(&row[table.col("o")]));
        for exponent in [-16, -8, 0, 8, 16] {
            let length = T::from_f64(2.0_f64.powi(exponent));
            let flow = T::from_f64(2.0_f64.powi(5 * exponent / 2));
            let got = trapezoidal_weir_head(a[0] * length, a[1], a[2] * flow, a[3], a[4]).unwrap();
            assert_eq!(
                got.to_f64().to_bits(),
                (oracle * length).to_f64().to_bits(),
                "{file} row {index} exponent {exponent}"
            );
        }
    }
}

#[test]
fn rectangular_limit_brackets_nearby_discharges() {
    for bits in 1.0_f64.to_bits() - 128..=1.0_f64.to_bits() + 128 {
        let q = f64::from_bits(bits);
        let head = trapezoidal_weir_head(3.0, 0.0, q, 0.5, 0.5).unwrap();
        let back =
            ricemath_fluid_channel::weir::rectangular_weir_discharge(3.0, head, 0.5, 0.5).unwrap();
        assert!((back - q).abs() <= 8.0 * f64::EPSILON * q);
    }
}

#[test]
fn circle_series_boundary_matches_independent_strip_quadrature() {
    let diameter = 7.0_f32;
    let section = Section::Circular { diameter };
    let seed = diameter * 0.5 * (1.0 - libm::cosf(1.0));
    for bits in seed.to_bits() - 8..=seed.to_bits() + 8 {
        let depth = f32::from_bits(bits);
        let phi = ricemath_fluid_channel::wetted_perimeter(section, depth).unwrap() / diameter;
        if phi.to_bits() == 1.0_f32.to_bits() {
            let got = ricemath_fluid_channel::flow_area(section, depth).unwrap();
            let reference =
                <f32 as Float>::from_f64(strip_area(f64::from(diameter), f64::from(depth)));
            assert_eq!(got.to_bits(), reference.to_bits());
            return;
        }
    }
    panic!("the exact half-angle boundary must be exercised");
}
fn strip_area(diameter: f64, depth: f64) -> f64 {
    // Integrate horizontal strips after t=sqrt(y), using composite Simpson quadrature.
    let integrand = |u: f64| 4.0 * u * u * (diameter - depth * u * u).sqrt();
    let mut sum = integrand(0.0) + integrand(1.0);
    for index in 1..256 {
        let weight = if index % 2 == 0 { 2.0 } else { 4.0 };
        sum += weight * integrand(f64::from(index) / 256.0);
    }
    depth * depth.sqrt() * sum / 768.0
}

#[test]
fn find_circle_boundary_reference() {
    for integer in 1..256 {
        let diameter = <f32 as Float>::from_f64(f64::from(integer));
        let seed = diameter * 0.5 * (1.0 - libm::cosf(1.0));
        for bits in seed.to_bits() - 4..=seed.to_bits() + 4 {
            let depth = f32::from_bits(bits);
            let phi = 2.0 * libm::asinf(libm::sqrtf(depth / diameter));
            if phi.to_bits() != 1.0_f32.to_bits() {
                continue;
            }
            let got =
                ricemath_fluid_channel::flow_area(Section::Circular { diameter }, depth).unwrap();
            let reference =
                <f32 as Float>::from_f64(strip_area(f64::from(diameter), f64::from(depth)));
            let coefficient = ricemath_fluid_channel::section::G_SERIES
                .iter()
                .rev()
                .fold(0.0_f32, |acc, &c| acc + <f32 as Float>::from_f64(c));
            let alternate = (diameter * 0.5) * (diameter * 0.5) * coefficient;
            if got.to_bits() == reference.to_bits() && got.to_bits() != alternate.to_bits() {
                println!(
                    "candidate d={diameter} delta={} ybits={bits}",
                    i64::from(bits) - i64::from(seed.to_bits())
                );
            }
        }
    }
}
