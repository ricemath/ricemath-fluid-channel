//! Exact roots and branch boundaries for the third mutation regression group.
use ricemath_fluid_channel::weir::trapezoidal_weir_head;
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
    assert_eq!(depth.to_bits(), 1.0_f64.to_bits());
}

#[test]
fn circular_jump_rejects_a_partner_above_the_crown() {
    assert!(matches!(
        sequent_depth(Section::Circular { diameter: 1.0_f64 }, 0.01, 1.0, 1.0),
        Err(Error::NoValue { .. })
    ));
}
