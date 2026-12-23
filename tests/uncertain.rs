//! The `_u` and `_propagate` forms of the weir functions (part 3 of 3).
//!
//! The reference file `tests/data/uncertain_reference.tsv` is replayed by the section tests;
//! the weir gradients here are checked against central differences of the plain functions.

use ricemath_fluid_channel::uncertain::{Measured, Propagated, UncertainError, WarningKind};
use ricemath_fluid_channel::weir::*;

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

type Plain4 = fn(f64, f64, f64, f64) -> Result<f64, ricemath_fluid_channel::Error>;
/// Four-input functions as (plain, point, propagate through a shim).
fn four() -> Vec<(&'static str, Plain4, [f64; 4])> {
    vec![
        ("rect", rectangular_weir_discharge, [2.0, 0.3, 0.62, 9.81]),
        ("vnotch", v_notch_weir_discharge, [1.5, 0.3, 0.58, 9.81]),
        (
            "broad",
            broad_crested_weir_discharge,
            [2.0, 0.3, 0.85, 9.81],
        ),
        ("rect_head", rectangular_weir_head, [2.0, 0.4, 0.62, 9.81]),
        ("vnotch_head", v_notch_weir_head, [1.5, 0.4, 0.58, 9.81]),
    ]
}

fn prop_of(name: &str, p: [f64; 4], sd: [f64; 4]) -> Propagated<f64, 4> {
    let [a, b, c, d] = p;
    match name {
        "rect" => rectangular_weir_discharge_propagate(a, b, c, d, sd, None),
        "vnotch" => v_notch_weir_discharge_propagate(a, b, c, d, sd, None),
        "broad" => broad_crested_weir_discharge_propagate(a, b, c, d, sd, None),
        "rect_head" => rectangular_weir_head_propagate(a, b, c, d, sd, None),
        _ => v_notch_weir_head_propagate(a, b, c, d, sd, None),
    }
    .unwrap()
}

#[test]
fn four_input_gradient_matches_central_difference_and_value_bits() {
    for (name, plain, p) in four() {
        let r = prop_of(name, p, [0.0; 4]);
        assert_eq!(
            r.output.value.to_bits(),
            plain(p[0], p[1], p[2], p[3]).unwrap().to_bits()
        );
        assert_eq!(r.output.std_dev, 0.0, "{name}");
        for i in 0..4 {
            let h = 1e-6 * p[i];
            let (mut a, mut b) = (p, p);
            a[i] += h;
            b[i] -= h;
            let fd = (plain(a[0], a[1], a[2], a[3]).unwrap()
                - plain(b[0], b[1], b[2], b[3]).unwrap())
                / (2.0 * h);
            let g = r.gradient[i];
            assert!(
                (g - fd).abs() <= 1e-6 * fd.abs().max(1e-3),
                "{name} {i}: {g} vs {fd}"
            );
        }
    }
}

#[test]
fn trapezoidal_gradients_match_central_difference() {
    let p = [2.0_f64, 0.25, 0.3, 0.62, 9.81];
    let q = trapezoidal_weir_discharge(p[0], p[1], p[2], p[3], p[4]).unwrap();
    let r =
        trapezoidal_weir_discharge_propagate(p[0], p[1], p[2], p[3], p[4], [0.0; 5], None).unwrap();
    assert_eq!(r.output.value.to_bits(), q.to_bits());
    for i in 0..5 {
        let h = 1e-6 * p[i];
        let (mut a, mut b) = (p, p);
        a[i] += h;
        b[i] -= h;
        let f = |x: [f64; 5]| trapezoidal_weir_discharge(x[0], x[1], x[2], x[3], x[4]).unwrap();
        let fd = (f(a) - f(b)) / (2.0 * h);
        assert!((r.gradient[i] - fd).abs() <= 1e-6 * fd.abs(), "{i}");
    }
    // The head is the inverse: the implicit derivative.
    let pq = [2.0_f64, 0.25, q, 0.62, 9.81];
    let rh =
        trapezoidal_weir_head_propagate(pq[0], pq[1], pq[2], pq[3], pq[4], [0.0; 5], None).unwrap();
    assert_eq!(
        rh.output.value.to_bits(),
        trapezoidal_weir_head(pq[0], pq[1], pq[2], pq[3], pq[4])
            .unwrap()
            .to_bits()
    );
    for i in 0..5 {
        let h = 1e-6 * pq[i];
        let (mut a, mut b) = (pq, pq);
        a[i] += h;
        b[i] -= h;
        let f = |x: [f64; 5]| trapezoidal_weir_head(x[0], x[1], x[2], x[3], x[4]).unwrap();
        let fd = (f(a) - f(b)) / (2.0 * h);
        assert!(
            (rh.gradient[i] - fd).abs() <= 1e-5 * fd.abs().max(1e-3),
            "head {i}: {} {fd}",
            rh.gradient[i]
        );
    }
}

#[test]
fn u_form_has_the_plain_bits_and_a_positive_std_dev() {
    let r = rectangular_weir_discharge_u(m(2.0, 0.01), m(0.3, 0.003), m(0.62, 0.02), m(9.81, 0.0))
        .unwrap();
    assert_eq!(
        r.value.to_bits(),
        rectangular_weir_discharge(2.0_f64, 0.3, 0.62, 9.81)
            .unwrap()
            .to_bits()
    );
    assert!(r.std_dev > 0.0 && r.warning.is_none());
    let e =
        rectangular_weir_discharge_u(m(2.0, 0.0), m(0.3, 0.0), m(0.62, 0.0), m(9.81, 0.0)).unwrap();
    assert_eq!(e.std_dev, 0.0);
}

#[test]
fn near_limit_names_the_input() {
    let r =
        rectangular_weir_discharge_u(m(2.0, 1.1), m(0.3, 0.0), m(0.62, 0.0), m(9.81, 0.0)).unwrap();
    let w = r.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "width"));
    let r =
        rectangular_weir_discharge_u(m(2.0, 0.0), m(0.3, 0.2), m(0.62, 0.0), m(9.81, 0.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "head");
    let r = v_notch_weir_discharge_u(m(3.0, 0.1), m(0.3, 0.0), m(0.58, 0.0), m(9.81, 0.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "angle");
}

#[test]
fn no_slope_at_zero_discharge() {
    // Exact inputs: plain value with std_dev 0.
    let r = rectangular_weir_head_u(m(2.0, 0.0), m(0.0, 0.0), m(0.62, 0.0), m(9.81, 0.0)).unwrap();
    assert_eq!((r.value, r.std_dev), (0.0, 0.0));
    // An uncertain discharge of 0 has no slope: the only output is unavailable.
    let e =
        rectangular_weir_head_u(m(2.0, 0.0), m(0.0, 0.01), m(0.62, 0.0), m(9.81, 0.0)).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    let e = trapezoidal_weir_head_u(
        m(2.0, 0.0),
        m(0.2, 0.0),
        m(0.0, 0.01),
        m(0.62, 0.0),
        m(9.81, 0.0),
    )
    .unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    // The propagate form promises the full gradient: unavailable also for an exact input.
    let e = v_notch_weir_head_propagate(1.5, 0.0, 0.58, 9.81, [0.0; 4], None).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    // At head 0 the forward slopes are finite.
    let r = rectangular_weir_discharge_u(m(2.0, 0.1), m(0.0, 0.01), m(0.62, 0.0), m(9.81, 0.0))
        .unwrap();
    assert!(r.std_dev.is_finite() && r.warning.is_some());
}

#[test]
fn bad_inputs_are_refused() {
    let e =
        rectangular_weir_discharge_propagate(2.0, 0.3, 0.62, 9.81, [f64::NAN, 0.0, 0.0, 0.0], None)
            .unwrap_err();
    assert!(matches!(e, UncertainError::BadStdDev { input: "width" }));
    let skew = [
        [1.0, 0.5, 0.0, 0.0],
        [0.4, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let e = rectangular_weir_discharge_propagate(2.0, 0.3, 0.62, 9.81, [0.1; 4], Some(&skew))
        .unwrap_err();
    assert!(matches!(e, UncertainError::BadCorrelation { .. }));
    let e = rectangular_weir_discharge_u(m(-2.0, 0.1), m(0.3, 0.0), m(0.62, 0.0), m(9.81, 0.0))
        .unwrap_err();
    assert!(matches!(e, UncertainError::Plain(_)));
}

/// Fixed-seed Monte Carlo (a linear congruential stream with Box-Muller) for a correlated pair.
#[test]
fn monte_carlo_agrees_with_linear_propagation_for_correlated_inputs() {
    let (w0, h0, sw, sh, rho) = (2.0_f64, 0.3_f64, 0.01_f64, 0.003_f64, 0.6_f64);
    let corr = [
        [1.0, rho, 0.0, 0.0],
        [rho, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let r =
        rectangular_weir_discharge_propagate(w0, h0, 0.62, 9.81, [sw, sh, 0.0, 0.0], Some(&corr))
            .unwrap();
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(state >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    };
    let n = 20000_u32;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let (u1, u2) = (next(), next());
        let rad = (-2.0 * u1.ln()).sqrt();
        let (z1, z2) = (
            rad * (core::f64::consts::TAU * u2).cos(),
            rad * (core::f64::consts::TAU * u2).sin(),
        );
        let w = w0 + sw * z1;
        let h = h0 + sh * (rho * z1 + (1.0 - rho * rho).sqrt() * z2);
        let q = rectangular_weir_discharge(w, h, 0.62, 9.81).unwrap();
        s += q;
        s2 += q * q;
    }
    let mean = s / f64::from(n);
    let sd = (s2 / f64::from(n) - mean * mean).sqrt();
    assert!(
        (sd / r.output.std_dev - 1.0).abs() < 0.03,
        "{sd} {}",
        r.output.std_dev
    );
}
