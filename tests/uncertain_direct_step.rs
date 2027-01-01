//! Uncertainty of the discrete direct-step sum.
use ricemath_fluid_channel::Section;
use ricemath_fluid_channel::gvf::direct_step_length;
use ricemath_fluid_channel::uncertain::{Measured, UncertainError};
use ricemath_fluid_channel::uncertain_gvf::direct_step_length_u;

#[test]
fn nominal_bits_and_one_step_slope_derivative() {
    let e = Measured::exact;
    let section = Section::Rectangular { width: 3.0_f64 };
    let measured = Section::Rectangular { width: e(3.0) };
    let depths = [1.0, 1.1];
    let sf0 = ricemath_fluid_channel::friction_slope(section, depths[0], 1.0, 0.013, 1.0).unwrap();
    let sf1 = ricemath_fluid_channel::friction_slope(section, depths[1], 1.0, 0.013, 1.0).unwrap();
    let plain = direct_step_length(section, 1.0, 0.013, 0.001, 1.0, 9.81, depths, 1).unwrap();
    let out = direct_step_length_u(
        measured,
        e(1.0),
        e(0.013),
        Measured::new(0.001, 1e-7).unwrap(),
        e(1.0),
        e(9.81),
        depths.map(e),
        1,
    )
    .unwrap();
    assert_eq!(out.value.to_bits(), plain.to_bits());
    let expected = (plain / (0.001 - sf0.midpoint(sf1))).abs() * 1e-7;
    assert!((out.std_dev / expected - 1.0).abs() <= 1e-6);
}

#[test]
fn exact_inputs_and_invalid_plain_call() {
    let e = Measured::exact;
    let s = Section::Rectangular { width: e(3.0_f32) };
    let out = direct_step_length_u(
        s,
        e(1.0),
        e(0.013),
        e(0.001),
        e(1.0),
        e(9.81),
        [e(1.0), e(1.1)],
        8,
    )
    .unwrap();
    let plain = direct_step_length(
        Section::Rectangular { width: 3.0_f32 },
        1.0,
        0.013,
        0.001,
        1.0,
        9.81,
        [1.0, 1.1],
        8,
    )
    .unwrap();
    assert_eq!(out.value.to_bits(), plain.to_bits());
    assert_eq!(out.std_dev, 0.0);
    assert!(matches!(
        direct_step_length_u(
            s,
            e(1.0),
            e(0.013),
            e(0.001),
            e(1.0),
            e(9.81),
            [e(1.0), e(1.1)],
            0
        ),
        Err(UncertainError::Plain(_))
    ));
}

#[test]
fn measured_dimensions_and_endpoints_for_every_section() {
    // Given measured section fields and endpoint depths, changing each field contributes
    // its own first-order variance, including the second trapezoid dimension.
    let m = |v| Measured::new(v, 1e-6).unwrap();
    let e = Measured::exact;
    let sections = [
        Section::Rectangular { width: m(3.0_f64) },
        Section::Trapezoidal {
            bottom_width: m(3.0),
            side_slope: m(1.5),
        },
        Section::Triangular { side_slope: m(1.5) },
        Section::Circular { diameter: m(3.0) },
    ];
    for section in sections {
        let out = direct_step_length_u(
            section,
            m(1.0),
            m(0.013),
            m(0.001),
            m(1.0),
            m(9.81),
            [m(1.0), m(1.1)],
            4,
        )
        .unwrap();
        assert!(out.value.is_finite() && out.std_dev > 0.0);
        assert_eq!(out.warning, None);
    }
    let warning = direct_step_length_u(
        Section::Trapezoidal {
            bottom_width: e(3.0),
            side_slope: Measured::new(0.0, 0.1).unwrap(),
        },
        e(1.0),
        e(0.013),
        e(0.001),
        e(1.0),
        e(9.81),
        [e(1.0), e(1.1)],
        4,
    )
    .unwrap()
    .warning
    .unwrap();
    assert_eq!(warning.input, "side_slope");
}
