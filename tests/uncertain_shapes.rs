//! The `_u` and `_propagate` forms of the parabola and compound functions (part 2 of 3).

use ricemath_fluid_channel::shapes::*;
use ricemath_fluid_channel::uncertain::{Measured, UncertainError, WarningKind};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

type Par = fn(f64, f64) -> Result<f64, ricemath_fluid_channel::Error>;
type ParProp = fn(
    f64,
    f64,
    [f64; 2],
    Option<&[[f64; 2]; 2]>,
) -> Result<ricemath_fluid_channel::uncertain::Propagated<f64, 2>, UncertainError>;

fn parabolas() -> [(Par, ParProp); 4] {
    [
        (parabola_area, parabola_area_propagate),
        (parabola_top_width, parabola_top_width_propagate),
        (
            parabola_wetted_perimeter,
            parabola_wetted_perimeter_propagate,
        ),
        (
            parabola_hydraulic_radius,
            parabola_hydraulic_radius_propagate,
        ),
    ]
}

#[test]
fn parabola_gradient_matches_central_difference_and_value_bits() {
    for (plain, prop) in parabolas() {
        let (c, y) = (1.7_f64, 2.3_f64);
        let r = prop(c, y, [0.0, 0.0], None).unwrap();
        assert_eq!(r.output.value.to_bits(), plain(c, y).unwrap().to_bits());
        assert_eq!(r.output.std_dev, 0.0);
        let h = 1e-6;
        let dc = (plain(c + h, y).unwrap() - plain(c - h, y).unwrap()) / (2.0 * h);
        let dy = (plain(c, y + h).unwrap() - plain(c, y - h).unwrap()) / (2.0 * h);
        assert!((r.gradient[0] - dc).abs() <= 1e-7 * dc.abs().max(1.0));
        assert!((r.gradient[1] - dy).abs() <= 1e-7 * dy.abs().max(1.0));
    }
}

#[test]
fn parabola_u_adds_in_quadrature_and_correlation_changes_it() {
    let r = parabola_area_propagate(1.7_f64, 2.3, [0.02, 0.03], None).unwrap();
    let g = r.gradient;
    let q = ((g[0] * 0.02).powi(2) + (g[1] * 0.03).powi(2)).sqrt();
    assert!((r.output.std_dev - q).abs() <= 1e-12 * q);
    let u = parabola_area_u(m(1.7, 0.02), m(2.3, 0.03)).unwrap();
    assert_eq!(u.std_dev.to_bits(), r.output.std_dev.to_bits());
    let rho = [[1.0, 0.9], [0.9, 1.0]];
    let c = parabola_area_propagate(1.7_f64, 2.3, [0.02, 0.03], Some(&rho)).unwrap();
    let want = (q * q + 2.0 * 0.9 * g[0] * g[1] * 0.02 * 0.03).sqrt();
    assert!((c.output.std_dev - want).abs() <= 1e-12 * want);
    let bad = [[1.0, 0.9], [0.5, 1.0]];
    assert!(matches!(
        parabola_area_propagate(1.7_f64, 2.3, [0.02, 0.03], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

#[test]
fn parabola_no_slope_at_dry_depth_and_near_limit() {
    // Infinite slope in depth at 0: exact input is fine, an uncertain depth is unavailable.
    let exact = parabola_top_width_u(m(1.5, 0.01), m(0.0, 0.0)).unwrap();
    assert_eq!(exact.value, 0.0);
    assert!(matches!(
        parabola_top_width_u(m(1.5, 0.01), m(0.0, 0.01)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(parabola_top_width_propagate(1.5, 0.0, [0.0, 0.0], None).is_err());
    // Area has a finite slope at 0.
    assert!(parabola_area_u(m(1.5, 0.01), m(0.0, 0.01)).is_ok());
    // Near the edge, inside the range: normal result with a warning that names the input.
    let r = parabola_perimeter_near();
    assert_eq!(r.warning.unwrap().kind, WarningKind::NearLimit);
    assert_eq!(r.warning.unwrap().input, "depth");
    let r = parabola_area_u(m(0.05, 0.03), m(2.0, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "c");
    assert!(
        parabola_area_u(m(1.5, 0.01), m(2.0, 0.01))
            .unwrap()
            .warning
            .is_none()
    );
    assert!(matches!(
        parabola_area_u(m(1.5, 0.01), m(-1.0, 0.01)),
        Err(UncertainError::Plain(_))
    ));
}

fn parabola_perimeter_near() -> ricemath_fluid_channel::uncertain::Uncertain<f64> {
    parabola_wetted_perimeter_u(m(1.5, 0.01), m(0.05, 0.04)).unwrap()
}

fn cmp(b: f64, z: f64, h: f64, l: f64, r: f64) -> Compound<f64> {
    Compound {
        bottom_width: b,
        side_slope: z,
        bank_height: h,
        left_width: l,
        right_width: r,
    }
}

type Comp = fn(&Compound<f64>, f64) -> Result<f64, ricemath_fluid_channel::Error>;
type CompProp = fn(
    &Compound<f64>,
    f64,
    [f64; 6],
    Option<&[[f64; 6]; 6]>,
)
    -> Result<ricemath_fluid_channel::uncertain::Propagated<f64, 6>, UncertainError>;

fn compounds() -> [(Comp, CompProp); 4] {
    [
        (compound_flow_area, compound_flow_area_propagate),
        (compound_top_width, compound_top_width_propagate),
        (
            compound_wetted_perimeter,
            compound_wetted_perimeter_propagate,
        ),
        (
            compound_hydraulic_radius,
            compound_hydraulic_radius_propagate,
        ),
    ]
}

fn at_slot(c: &Compound<f64>, y: f64, i: usize, d: f64) -> (Compound<f64>, f64) {
    let mut c = *c;
    let mut y = y;
    match i {
        0 => c.bottom_width += d,
        1 => c.side_slope += d,
        2 => c.bank_height += d,
        3 => c.left_width += d,
        4 => c.right_width += d,
        _ => y += d,
    }
    (c, y)
}

#[test]
fn compound_gradient_matches_central_difference_on_both_sides() {
    let c = cmp(4.0, 0.7, 1.0, 10.0, 6.0);
    for y in [0.6, 1.5] {
        for (plain, prop) in compounds() {
            let r = prop(&c, y, [0.0; 6], None).unwrap();
            assert_eq!(r.output.value.to_bits(), plain(&c, y).unwrap().to_bits());
            assert_eq!(r.output.std_dev, 0.0);
            for i in 0..6 {
                let h = 1e-6;
                let (cp, yp) = at_slot(&c, y, i, h);
                let (cm, ym) = at_slot(&c, y, i, -h);
                let d = (plain(&cp, yp).unwrap() - plain(&cm, ym).unwrap()) / (2.0 * h);
                assert!(
                    (r.gradient[i] - d).abs() <= 1e-6 * d.abs().max(1.0),
                    "slot {i} y {y}"
                );
            }
        }
    }
}

#[test]
fn compound_jump_at_the_bank_is_unavailable_for_a_single_output() {
    let c = Compound {
        bottom_width: m(4.0, 0.01),
        side_slope: m(0.5, 0.01),
        bank_height: m(1.0, 0.01),
        left_width: m(10.0, 0.01),
        right_width: m(6.0, 0.01),
    };
    for f in [
        compound_top_width_u,
        compound_wetted_perimeter_u,
        compound_hydraulic_radius_u,
    ] {
        assert!(matches!(
            f(&c, m(1.0, 0.01)),
            Err(UncertainError::Unavailable(_))
        ));
    }
    // Far from the bank all is normal.
    assert!(
        compound_top_width_u(&c, m(1.5, 0.01))
            .unwrap()
            .warning
            .is_none()
    );
}

/// A fixed-seed generator (xorshift) with Box-Muller normals.
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }
    fn normal(&mut self) -> f64 {
        (-2.0 * self.unit().ln()).sqrt() * (std::f64::consts::TAU * self.unit()).cos()
    }
}

fn mc_std(mut f: impl FnMut(&mut Rng) -> f64) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n = 20_000;
    let xs: Vec<f64> = (0..n).map(|_| f(&mut rng)).collect();
    let mean = xs.iter().sum::<f64>() / n as f64;
    (xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt()
}

#[test]
fn compound_area_corner_at_the_bank_matches_monte_carlo() {
    // Area is continuous at the bank: a corner. Correlated depth and bank height.
    let (b, z, h, l, r, y) = (4.0, 0.5, 1.0, 10.0, 6.0, 1.0);
    let (sy, sh) = (0.05, 0.04);
    let rho = 0.6;
    let mut corr = [[0.0; 6]; 6];
    for (i, row) in corr.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    corr[2][5] = rho;
    corr[5][2] = rho;
    let sd = [0.0, 0.0, sh, 0.0, 0.0, sy];
    let got = compound_flow_area_propagate(&cmp(b, z, h, l, r), y, sd, Some(&corr)).unwrap();
    assert_eq!(got.output.warning.unwrap().kind, WarningKind::NearLimit);
    let mc = mc_std(|g| {
        let e1 = g.normal();
        let e2 = g.normal();
        let dh = sh * e1;
        let dy = sy * (rho * e1 + (1.0 - rho * rho).sqrt() * e2);
        compound_flow_area(&cmp(b, z, h + dh, l, r), y + dy).unwrap()
    });
    assert!(
        got.output.std_dev >= 0.99 * mc,
        "{} < {mc}",
        got.output.std_dev
    );
}

#[test]
fn compound_near_limit_names_the_input() {
    let c = cmp(4.0, 0.5, 1.0, 10.0, 6.0);
    let sd = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let mut s = sd;
    s[0] = 2.5;
    let r = compound_flow_area_propagate(&c, 1.5, s, None).unwrap();
    assert_eq!(r.output.warning.unwrap().input, "bottom_width");
    s = sd;
    s[3] = 6.0;
    let r = compound_flow_area_propagate(&c, 1.5, s, None).unwrap();
    assert_eq!(r.output.warning.unwrap().input, "left_width");
    assert!(matches!(
        compound_flow_area_propagate(&c, 1.5, [f64::NAN, 0.0, 0.0, 0.0, 0.0, 0.0], None),
        Err(UncertainError::BadStdDev {
            input: "bottom_width"
        })
    ));
}
