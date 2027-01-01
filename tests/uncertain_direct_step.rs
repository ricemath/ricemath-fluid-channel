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

#[test]
fn all_rectangular_inputs_match_the_analytic_one_step_gradient() {
    // Given one rectangular step, differentiating L = (E1-E0)/(S0-mean(Sf))
    // gives each independent contribution without numerical differences.
    let [w, q, n, bed, k, g, first, last] = [3.0_f64, 1.0, 0.013, 0.001, 1.0, 9.81, 1.0, 1.1];
    let point = |y: f64, slot: usize| {
        let area = w * y;
        let perimeter = w + 2.0 * y;
        let sf = (n * q / k).powi(2) * perimeter.powf(4.0 / 3.0) / area.powf(10.0 / 3.0);
        let kinetic = (q / area).powi(2) / (2.0 * g);
        let mut energy = [0.0; 8];
        energy[0] = -2.0 * kinetic / w;
        energy[1] = 2.0 * kinetic / q;
        energy[5] = -kinetic / g;
        energy[slot] = 1.0 - 2.0 * kinetic / y;
        let mut friction = [0.0; 8];
        friction[0] = sf * (4.0 / (3.0 * perimeter) - 10.0 / (3.0 * w));
        friction[1] = 2.0 * sf / q;
        friction[2] = 2.0 * sf / n;
        friction[4] = -2.0 * sf / k;
        friction[slot] = sf * (8.0 / (3.0 * perimeter) - 10.0 / (3.0 * y));
        (y + kinetic, sf, energy, friction)
    };
    let (e0, sf0, de0, df0) = point(first, 6);
    let (e1, sf1, de1, df1) = point(last, 7);
    let den = bed - sf0.midpoint(sf1);
    let length = (e1 - e0) / den;
    let x = [w, q, n, bed, k, g, first, last];
    for slot in 0..8 {
        let inputs: [Measured<f64>; 8] = core::array::from_fn(|i| {
            Measured::new(x[i], if i == slot { x[i] * 1e-6 } else { 0.0 }).unwrap()
        });
        let [w, q, n, bed, k, g, first, last] = inputs;
        let out = direct_step_length_u(
            Section::Rectangular { width: w },
            q,
            n,
            bed,
            k,
            g,
            [first, last],
            1,
        )
        .unwrap();
        let denominator_slope = f64::from(slot == 3) - df0[slot].midpoint(df1[slot]);
        let derivative = (de1[slot] - de0[slot] - length * denominator_slope) / den;
        let expected = derivative.abs() * x[slot] * 1e-6;
        assert!(
            (out.std_dev / expected - 1.0).abs() <= 1e-6,
            "slot {slot}: {} {expected}",
            out.std_dev
        );
    }
}
