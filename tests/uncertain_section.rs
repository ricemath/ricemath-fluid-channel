//! The `_u` and `_propagate` forms of the section functions (part 1 of 3).

use ricemath_fluid_channel::section::{
    Section, centroid_depth, centroid_depth_propagate, centroid_depth_u, flow_area,
    flow_area_propagate, flow_area_u, hydraulic_radius, hydraulic_radius_propagate,
    hydraulic_radius_u, top_width, top_width_propagate, top_width_u, wetted_perimeter,
    wetted_perimeter_propagate, wetted_perimeter_u,
};
use ricemath_fluid_channel::uncertain::{Measured, UncertainError, WarningKind};

fn section(kind: &str, p1: f64, p2: f64) -> Section<f64> {
    match kind {
        "rect" => Section::Rectangular { width: p1 },
        "trap" => Section::Trapezoidal {
            bottom_width: p1,
            side_slope: p2,
        },
        "tri" => Section::Triangular { side_slope: p1 },
        _ => Section::Circular { diameter: p1 },
    }
}

type Plain = fn(Section<f64>, f64) -> Result<f64, ricemath_fluid_channel::Error>;
type Prop = fn(
    Section<f64>,
    f64,
    [f64; 3],
    Option<&[[f64; 3]; 3]>,
) -> Result<ricemath_fluid_channel::uncertain::Propagated<f64, 3>, UncertainError>;

fn table() -> [(&'static str, Plain, Prop); 5] {
    [
        ("flow_area", flow_area, flow_area_propagate),
        (
            "wetted_perimeter",
            wetted_perimeter,
            wetted_perimeter_propagate,
        ),
        ("top_width", top_width, top_width_propagate),
        (
            "hydraulic_radius",
            hydraulic_radius,
            hydraulic_radius_propagate,
        ),
        ("centroid_depth", centroid_depth, centroid_depth_propagate),
    ]
}

#[test]
fn reference_table_agrees_at_1e9() {
    let text = std::fs::read_to_string("tests/data/uncertain_reference.tsv").unwrap();
    let mut n = 0;
    // Rows of jump_head_loss and sequent_depth are replayed by tests/uncertain_jump.rs and
    // tests/uncertain_sequent.rs.
    for line in text.lines().filter(|l| {
        !l.starts_with('#') && !l.starts_with("jump_head_loss") && !l.starts_with("sequent_depth")
    })
    {
        let c: Vec<&str> = line.split('\t').collect();
        let num = |i: usize| c[i].parse::<f64>().unwrap();
        let (_, plain, prop) = *table().iter().find(|t| t.0 == c[0]).unwrap();
        let s = section(c[1], num(2), num(3));
        let y = num(4);
        let r = prop(s, y, [0.0; 3], None).unwrap();
        let want = [num(5), num(6), num(7)];
        for k in 0..3 {
            // A zero slope is compared against the largest slope of the row.
            let scale = want.iter().fold(0.0_f64, |m, w| m.max(w.abs()));
            let tol = 1e-9 * want[k].abs().max(1e-6 * scale);
            assert!(
                (r.gradient[k] - want[k]).abs() <= tol,
                "{line} slot {k}: {} vs {}",
                r.gradient[k],
                want[k]
            );
        }
        assert_eq!(r.output.value.to_bits(), plain(s, y).unwrap().to_bits());
        assert_eq!(r.output.std_dev, 0.0);
        n += 1;
    }
    assert_eq!(n, 50);
}

#[test]
fn rectangle_area_std_dev_by_hand() {
    let b = Measured::new(3.0_f64, 0.03).unwrap();
    let y = Measured::new(0.5, 0.01).unwrap();
    let r = flow_area_u(Section::Rectangular { width: b }, y).unwrap();
    let want = ((0.5 * 0.03_f64).powi(2) + (3.0 * 0.01_f64).powi(2)).sqrt();
    assert!((r.std_dev - want).abs() <= 1e-15);
    assert_eq!(r.value.to_bits(), (3.0_f64 * 0.5).to_bits());
    assert!(r.warning.is_none());
    // Fully correlated (r = 1) adds the terms linearly.
    let m = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let mut full = m;
    full[0][2] = 1.0;
    full[2][0] = 1.0;
    let p = flow_area_propagate(
        Section::Rectangular { width: 3.0 },
        0.5,
        [0.03, 0.0, 0.01],
        Some(&full),
    )
    .unwrap();
    assert!((p.output.std_dev - (0.5_f64 * 0.03 + 3.0 * 0.01)).abs() <= 1e-15);
}

#[test]
fn all_exact_gives_zero_and_value_bits_match() {
    let s = Section::Circular {
        diameter: Measured::exact(2.0_f64),
    };
    for y in [0.01, 0.3, 1.0, 1.5, 1.999] {
        let a = flow_area_u(s, Measured::exact(y)).unwrap();
        let plain = flow_area(Section::Circular { diameter: 2.0 }, y).unwrap();
        assert_eq!(a.value.to_bits(), plain.to_bits());
        assert_eq!(a.std_dev, 0.0);
        let r = hydraulic_radius_u(s, Measured::exact(y)).unwrap();
        assert_eq!(
            r.value.to_bits(),
            hydraulic_radius(Section::Circular { diameter: 2.0 }, y)
                .unwrap()
                .to_bits()
        );
    }
}

#[test]
fn f32_value_bits_match_plain() {
    let s = Section::Trapezoidal {
        bottom_width: Measured::new(2.0_f32, 0.01).unwrap(),
        side_slope: Measured::new(1.5, 0.01).unwrap(),
    };
    let y = Measured::new(1.0_f32, 0.01).unwrap();
    let r = centroid_depth_u(s, y).unwrap();
    let plain = centroid_depth(
        Section::Trapezoidal {
            bottom_width: 2.0_f32,
            side_slope: 1.5,
        },
        1.0,
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!(r.std_dev > 0.0);
}

#[test]
fn near_limit_for_each_input_with_a_range() {
    let w = |sd: f64| Measured::new(1.0_f64, sd).unwrap();
    // depth 0.1, std 0.06: 0.1 - 0.12 < 0
    let r = top_width_u(
        Section::Rectangular { width: w(0.0) },
        Measured::new(0.1, 0.06).unwrap(),
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().kind, WarningKind::NearLimit);
    assert_eq!(r.warning.unwrap().input, "depth");
    // width
    let r =
        wetted_perimeter_u(Section::Rectangular { width: w(0.6) }, Measured::exact(0.5)).unwrap();
    assert_eq!(r.warning.unwrap().input, "width");
    // circle: depth near the diameter
    let c = Section::Circular {
        diameter: Measured::exact(2.0_f64),
    };
    let r = flow_area_u(c, Measured::new(1.9, 0.06).unwrap()).unwrap();
    assert_eq!(r.warning.unwrap().input, "depth");
    assert_eq!(format!("{}", r.warning.unwrap()), "near_limit: depth");
    // trapezoid side slope: 0.01 - 0.02 < 0
    let t = Section::Trapezoidal {
        bottom_width: Measured::exact(2.0_f64),
        side_slope: Measured::new(0.01, 0.01).unwrap(),
    };
    let r = flow_area_u(t, Measured::exact(1.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "side_slope");
}

#[test]
fn nominal_outside_range_is_the_plain_error() {
    let e = flow_area_u(
        Section::Rectangular {
            width: Measured::exact(1.0_f64),
        },
        Measured::exact(-1.0),
    )
    .unwrap_err();
    assert_eq!(
        e,
        UncertainError::Plain(flow_area(Section::Rectangular { width: 1.0 }, -1.0).unwrap_err())
    );
}

#[test]
fn bad_std_dev_and_bad_correlation() {
    assert_eq!(
        Measured::new(1.0_f64, f64::NAN).unwrap_err().to_string(),
        "std_dev is negative, infinite or NaN"
    );
    assert!(Measured::new(1.0_f64, f64::INFINITY).is_err());
    let s = Section::Rectangular { width: 1.0_f64 };
    let e = flow_area_propagate(s, 0.5, [0.0, 0.0, -1.0], None).unwrap_err();
    assert_eq!(
        e.to_string(),
        "std_dev of input `depth` is negative, infinite or NaN"
    );
    let mut m = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    m[0][1] = 0.5;
    assert!(matches!(
        flow_area_propagate(s, 0.5, [0.1; 3], Some(&m)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    m[1][0] = 0.5;
    m[2][2] = 2.0;
    assert!(matches!(
        flow_area_propagate(s, 0.5, [0.1; 3], Some(&m)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    // not positive semidefinite
    let bad = [[1.0, 0.9, -0.9], [0.9, 1.0, 0.9], [-0.9, 0.9, 1.0]];
    assert!(matches!(
        flow_area_propagate(s, 0.5, [0.1; 3], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

#[test]
fn full_circle_edge_has_no_slope_for_a_width() {
    let c = Section::Circular { diameter: 2.0_f64 };
    // _propagate promises the full gradient: perimeter slope in depth is infinite at y = D.
    assert!(matches!(
        wetted_perimeter_propagate(c, 2.0, [0.0; 3], None),
        Err(UncertainError::Unavailable(_))
    ));
    // _u with all inputs exact gives the plain value and std_dev 0.
    let cu = Section::Circular {
        diameter: Measured::exact(2.0_f64),
    };
    let r = wetted_perimeter_u(cu, Measured::exact(2.0)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    // An uncertain depth makes it unavailable; the area has a finite slope there.
    assert!(matches!(
        wetted_perimeter_u(cu, Measured::new(2.0, 0.01).unwrap()),
        Err(UncertainError::Unavailable(_))
    ));
    let a = flow_area_u(cu, Measured::new(2.0, 0.01).unwrap()).unwrap();
    assert!(a.std_dev.is_finite() && a.warning.is_some());
}
