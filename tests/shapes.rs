//! Parabola and compound sections against mpmath (100 digits, `tools/oracle/gen_shapes.py`;
//! table `tests/data/shapes.tsv`). The parabola perimeter reference is a quadrature of the
//! arc length, not the closed form. The conveyance rows are the DCM and SCM definitions
//! evaluated in mpmath.
use ricemath_fluid_channel::shapes::{
    Compound, compound_conveyance_dcm, compound_conveyance_scm, compound_flow_area,
    compound_hydraulic_radius, compound_top_width, compound_wetted_perimeter, parabola_area,
    parabola_hydraulic_radius, parabola_top_width, parabola_wetted_perimeter,
};
use ricemath_fluid_channel::{Error, Float};

fn field(s: &str) -> f64 {
    if s == "-" {
        0.0
    } else {
        s.parse().expect("number")
    }
}

fn replay<T: Float>(rel: f64) -> usize {
    let text = std::fs::read_to_string("tests/data/shapes.tsv").expect("table");
    let mut count = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let a = |i: usize| T::from_f64(field(f[i]));
        let o = field(f[10]);
        let c = Compound {
            bottom_width: a(1),
            side_slope: a(2),
            bank_height: a(3),
            left_width: a(4),
            right_width: a(5),
        };
        let got = match f[0] {
            "parabola_area" => parabola_area(a(1), a(2)),
            "parabola_wetted_perimeter" => parabola_wetted_perimeter(a(1), a(2)),
            "parabola_top_width" => parabola_top_width(a(1), a(2)),
            "parabola_hydraulic_radius" => parabola_hydraulic_radius(a(1), a(2)),
            "compound_flow_area" => compound_flow_area(&c, a(6)),
            "compound_wetted_perimeter" => compound_wetted_perimeter(&c, a(6)),
            "compound_top_width" => compound_top_width(&c, a(6)),
            "compound_hydraulic_radius" => compound_hydraulic_radius(&c, a(6)),
            "compound_conveyance_dcm" => compound_conveyance_dcm(&c, a(6), a(7), a(8), a(9)),
            "compound_conveyance_scm" => compound_conveyance_scm(&c, a(6), a(7), a(8), a(9)),
            other => panic!("unknown {other}"),
        }
        .expect("value");
        let y = got.to_f64();
        assert!((y - o).abs() <= rel * o.abs(), "{line}: {y}");
        count += 1;
    }
    count
}

#[test]
fn reference_values_f64() {
    assert_eq!(replay::<f64>(1e-13), 40);
}

#[test]
fn reference_values_f32() {
    assert_eq!(replay::<f32>(2e-5), 40);
}

#[test]
fn methods_differ_on_a_wide_floodplain() {
    let c = Compound {
        bottom_width: 4.0_f64,
        side_slope: 0.0,
        bank_height: 1.0,
        left_width: 10.0,
        right_width: 6.0,
    };
    let dcm = compound_conveyance_dcm(&c, 1.5, 0.03, 0.06, 1.0).unwrap();
    let scm = compound_conveyance_scm(&c, 1.5, 0.03, 0.06, 1.0).unwrap();
    assert!((dcm - scm).abs() > 0.02 * dcm);
}

#[test]
fn bad_inputs_return_errors() {
    let bad = |e: Result<f64, Error>| matches!(e, Err(Error::InvalidInput { .. }));
    for d in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(bad(parabola_area(1.0, d)));
        assert!(bad(parabola_wetted_perimeter(1.0, d)));
        assert!(bad(parabola_top_width(1.0, d)));
        assert!(bad(parabola_hydraulic_radius(1.0, d)));
    }
    assert!(bad(parabola_area(0.0, 1.0)));
    assert!(bad(parabola_hydraulic_radius(1.0, 0.0)));
    let c = Compound {
        bottom_width: 4.0_f64,
        side_slope: 1.0,
        bank_height: 1.0,
        left_width: 3.0,
        right_width: 3.0,
    };
    for d in [-1.0, f64::NAN] {
        assert!(bad(compound_flow_area(&c, d)));
        assert!(bad(compound_wetted_perimeter(&c, d)));
        assert!(bad(compound_top_width(&c, d)));
        assert!(bad(compound_hydraulic_radius(&c, d)));
        assert!(bad(compound_conveyance_dcm(&c, d, 0.03, 0.06, 1.0)));
        assert!(bad(compound_conveyance_scm(&c, d, 0.03, 0.06, 1.0)));
    }
    assert!(bad(compound_conveyance_dcm(&c, 1.5, 0.0, 0.06, 1.0)));
    let wrong = Compound {
        left_width: -1.0,
        ..c
    };
    assert!(bad(compound_flow_area(&wrong, 1.0)));
}

#[test]
fn single_channel_equals_division_for_equal_roughness_without_floodplain() {
    let c = Compound {
        bottom_width: 4.0_f64,
        side_slope: 1.0,
        bank_height: 1.0,
        left_width: 0.0,
        right_width: 0.0,
    };
    let d = compound_conveyance_dcm(&c, 0.8, 0.03, 0.06, 1.0).unwrap();
    let s = compound_conveyance_scm(&c, 0.8, 0.03, 0.06, 1.0).unwrap();
    assert!((d - s).abs() < 1e-12 * d);
}
