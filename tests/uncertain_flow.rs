//! The `_u` and `_propagate` forms of the energy, force, critical-depth and culvert functions.

use ricemath_fluid_channel::uncertain::{Measured, Propagated, UncertainError};
use ricemath_fluid_channel::uncertain_flow::{
    alternate_depth_propagate, alternate_depth_u, critical_depth_propagate,
    culvert_full_flow_discharge_propagate, culvert_full_flow_loss_propagate,
    culvert_outlet_control_discharge_propagate, culvert_outlet_control_headwater_propagate,
    energy_discharge_propagate, energy_discharge_u, froude_number_propagate,
    max_discharge_at_energy_propagate, minimum_specific_energy_propagate,
    specific_energy_propagate, specific_energy_u, specific_force_propagate,
};
use ricemath_fluid_channel::{Barrel, Culvert, Error, Section};
use ricemath_fluid_channel::{
    alternate_depth, critical_depth, culvert_full_flow_discharge, culvert_full_flow_loss,
    culvert_outlet_control_discharge, culvert_outlet_control_headwater, energy_discharge,
    froude_number, max_discharge_at_energy, minimum_specific_energy, specific_energy,
    specific_force,
};

fn sec(kind: u8, a: f64, b: f64) -> Section<f64> {
    match kind {
        0 => Section::Rectangular { width: a },
        1 => Section::Trapezoidal {
            bottom_width: a,
            side_slope: b,
        },
        2 => Section::Triangular { side_slope: a },
        _ => Section::Circular { diameter: a },
    }
}

/// Central difference of `f` at `x`, slot `i`.
fn fd<const N: usize>(f: &dyn Fn(&[f64; N]) -> f64, x: &[f64; N], i: usize) -> f64 {
    let h = 1e-6 * x[i].abs().max(1e-3);
    let (mut p, mut m) = (*x, *x);
    p[i] += h;
    m[i] -= h;
    (f(&p) - f(&m)) / (2.0 * h)
}

fn close(a: f64, b: f64, what: &str) {
    assert!(
        (a - b).abs() <= 2e-5 * b.abs().max(a.abs()).max(1e-3),
        "{what}: {a} vs {b}"
    );
}

const SD5: [f64; 5] = [0.01, 0.01, 0.01, 0.05, 0.0];

type P4 = fn(Section<f64>, f64, f64, f64) -> Result<f64, Error>;
type R5 = fn(
    Section<f64>,
    f64,
    f64,
    f64,
    [f64; 5],
    Option<&[[f64; 5]; 5]>,
) -> Result<Propagated<f64, 5>, UncertainError>;

#[test]
fn depth_gradients_match_the_plain_function() {
    let fns: [(&str, P4, R5); 5] = [
        (
            "specific_energy",
            specific_energy,
            specific_energy_propagate,
        ),
        ("specific_force", specific_force, specific_force_propagate),
        ("froude_number", froude_number, froude_number_propagate),
        (
            "energy_discharge",
            energy_discharge,
            energy_discharge_propagate,
        ),
        (
            "alternate_depth",
            alternate_depth,
            alternate_depth_propagate,
        ),
    ];
    for (name, plain, prop) in fns {
        for (kind, a, b, y, q, e) in [
            (0u8, 2.0, 0.0, 1.5, 3.0, 2.5),
            (1, 2.0, 1.5, 0.9, 3.0, 2.0),
            (2, 0.75, 0.0, 1.2, 2.0, 2.5),
            (3, 1.6, 0.0, 0.5, 0.7, 1.0),
        ] {
            let second = if name == "energy_discharge" { e } else { q };
            let x = [a, b, y, second, 9.81];
            let f = |x: &[f64; 5]| plain(sec(kind, x[0], x[1]), x[2], x[3], x[4]).unwrap();
            let p = match prop(sec(kind, a, b), y, second, 9.81, SD5, None) {
                Ok(p) => p,
                Err(UncertainError::Unavailable(_)) => continue,
                Err(e) => panic!("{name} {kind}: {e}"),
            };
            assert_eq!(p.output.value.to_bits(), f(&x).to_bits(), "{name} bits");
            for (i, grad) in p.gradient.iter().enumerate() {
                if i == 1 && kind != 1 {
                    continue;
                }
                close(
                    *grad,
                    fd(&f, &x, i),
                    &format!("{name} kind {kind} slot {i}"),
                );
            }
        }
    }
}

type P3 = fn(Section<f64>, f64, f64) -> Result<f64, Error>;
type R4 = fn(
    Section<f64>,
    f64,
    f64,
    [f64; 4],
    Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<f64, 4>, UncertainError>;

#[test]
fn quantity_gradients_match_the_plain_function() {
    let fns: [(&str, P3, R4, f64); 3] = [
        (
            "critical_depth",
            critical_depth,
            critical_depth_propagate,
            3.0,
        ),
        (
            "minimum_specific_energy",
            minimum_specific_energy,
            minimum_specific_energy_propagate,
            3.0,
        ),
        (
            "max_discharge_at_energy",
            max_discharge_at_energy,
            max_discharge_at_energy_propagate,
            2.5,
        ),
    ];
    for (name, plain, prop, qe) in fns {
        for (kind, a, b) in [
            (0u8, 2.0, 0.0),
            (1, 2.0, 1.5),
            (2, 0.75, 0.0),
            (3, 1.6, 0.0),
        ] {
            let qe = if kind == 3 && name != "max_discharge_at_energy" {
                1.2
            } else {
                qe
            };
            let x = [a, b, qe, 9.81];
            let f = |x: &[f64; 4]| plain(sec(kind, x[0], x[1]), x[2], x[3]).unwrap();
            let sd = [0.01, 0.01, 0.05, 0.0];
            let p = prop(sec(kind, a, b), qe, 9.81, sd, None).unwrap();
            assert_eq!(p.output.value.to_bits(), f(&x).to_bits(), "{name} bits");
            for (i, grad) in p.gradient.iter().enumerate() {
                if i == 1 && kind != 1 {
                    continue;
                }
                close(
                    *grad,
                    fd(&f, &x, i),
                    &format!("{name} kind {kind} slot {i}"),
                );
            }
        }
    }
}

fn cul(circ: bool, x: &[f64]) -> Culvert<f64> {
    Culvert {
        barrel: if circ {
            Barrel::Circular { diameter: x[0] }
        } else {
            Barrel::Box {
                span: x[0],
                rise: x[1],
            }
        },
        length: x[2],
        n: x[3],
        entrance_loss: x[4],
    }
}

#[test]
fn culvert_gradients_match_the_plain_function() {
    for circ in [true, false] {
        let c = [1.2, 0.9, 35.0, 0.013, 0.5];
        let sd8 = [0.01; 8];
        let sd10 = [0.01; 10];
        let skip = |i: usize| circ && i == 1;
        let f =
            |x: &[f64; 8]| culvert_full_flow_loss(cul(circ, &x[..5]), x[5], x[6], x[7]).unwrap();
        let x = [c[0], c[1], c[2], c[3], c[4], 1.4, 1.0, 9.81];
        let p = culvert_full_flow_loss_propagate(cul(circ, &c), 1.4, 1.0, 9.81, sd8, None).unwrap();
        assert_eq!(p.output.value.to_bits(), f(&x).to_bits());
        for i in (0..8).filter(|i| !skip(*i)) {
            close(p.gradient[i], fd(&f, &x, i), "loss");
        }
        let f = |x: &[f64; 8]| {
            culvert_full_flow_discharge(cul(circ, &x[..5]), x[5], x[6], x[7]).unwrap()
        };
        let x = [c[0], c[1], c[2], c[3], c[4], 0.8, 1.0, 9.81];
        let p = culvert_full_flow_discharge_propagate(cul(circ, &c), 0.8, 1.0, 9.81, sd8, None)
            .unwrap();
        assert_eq!(p.output.value.to_bits(), f(&x).to_bits());
        for i in (0..8).filter(|i| !skip(*i)) {
            close(p.gradient[i], fd(&f, &x, i), "full discharge");
        }
        let f = |x: &[f64; 10]| {
            culvert_outlet_control_headwater(cul(circ, &x[..5]), x[5], x[6], x[7], x[8], x[9])
                .unwrap()
        };
        let x = [c[0], c[1], c[2], c[3], c[4], 1.4, 1.0, 9.81, 0.6, 0.01];
        let p = culvert_outlet_control_headwater_propagate(
            cul(circ, &c),
            1.4,
            1.0,
            9.81,
            0.6,
            0.01,
            sd10,
            None,
        )
        .unwrap();
        assert_eq!(p.output.value.to_bits(), f(&x).to_bits());
        for i in (0..10).filter(|i| !skip(*i)) {
            close(p.gradient[i], fd(&f, &x, i), "headwater");
        }
        let f = |x: &[f64; 10]| {
            culvert_outlet_control_discharge(cul(circ, &x[..5]), x[5], x[6], x[7], x[8], x[9])
                .unwrap()
        };
        let x = [c[0], c[1], c[2], c[3], c[4], 2.0, 1.0, 9.81, 0.6, 0.01];
        let p = culvert_outlet_control_discharge_propagate(
            cul(circ, &c),
            2.0,
            1.0,
            9.81,
            0.6,
            0.01,
            sd10,
            None,
        )
        .unwrap();
        assert_eq!(p.output.value.to_bits(), f(&x).to_bits());
        for i in (0..10).filter(|i| !skip(*i)) {
            close(p.gradient[i], fd(&f, &x, i), "outlet discharge");
        }
    }
}

#[test]
fn exact_inputs_give_zero_and_bad_std_dev_is_refused() {
    let s = Section::Rectangular {
        width: Measured::exact(2.0),
    };
    let e = specific_energy_u(
        s,
        Measured::exact(1.0),
        Measured::exact(3.0),
        Measured::exact(9.81),
    )
    .unwrap();
    assert_eq!(e.std_dev, 0.0);
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    let r = specific_energy_propagate(
        Section::Rectangular { width: 2.0 },
        1.0,
        3.0,
        9.81,
        [f64::NAN, 0.0, 0.0, 0.0, 0.0],
        None,
    );
    assert!(matches!(
        r,
        Err(UncertainError::BadStdDev { input: "width" })
    ));
}

#[test]
fn near_limit_and_no_slope_cases() {
    let m = |v: f64, u: f64| Measured::new(v, u).unwrap();
    let s = Section::Rectangular { width: m(2.0, 0.0) };
    let e = specific_energy_u(s, m(0.01, 0.01), m(3.0, 0.0), m(9.81, 0.0)).unwrap();
    assert_eq!(e.warning.map(|w| w.input), Some("depth"));
    // Energy equal to depth: the slope with respect to energy is infinite.
    let r = energy_discharge_u(s, m(1.0, 0.0), m(1.0, 0.01), m(9.81, 0.0));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    let r = energy_discharge_u(s, m(1.0, 0.0), m(1.0, 0.0), m(9.81, 0.0)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    // Alternate depth within 2 standard deviations of the critical depth.
    let yc = critical_depth(Section::Rectangular { width: 2.0 }, 3.0, 9.81).unwrap();
    let r = alternate_depth_u(s, m(yc, 0.01), m(3.0, 0.0), m(9.81, 0.0));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
}

#[test]
fn monte_carlo_agrees_with_a_correlated_input() {
    // Fixed-seed run through the plain function; depth and discharge correlated (r = 0.6).
    let (b, y0, q0, g) = (2.0, 1.5, 3.0, 9.81);
    let (sy, sq) = (0.02, 0.06);
    let r = [
        [1.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.6, 0.0],
        [0.0, 0.0, 0.6, 1.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 1.0],
    ];
    let p = specific_energy_propagate(
        Section::Rectangular { width: b },
        y0,
        q0,
        g,
        [0.0, 0.0, sy, sq, 0.0],
        Some(&r),
    )
    .unwrap();
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        f64::from(u32::try_from(state >> 32).unwrap_or(0)) / 4_294_967_296.0
    };
    let n = 20000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let (u1, u2, u3, u4) = (next().max(1e-300), next(), next().max(1e-300), next());
        let z1 = (-2.0 * u1.ln()).sqrt() * (2.0 * core::f64::consts::PI * u2).cos();
        let z2 = (-2.0 * u3.ln()).sqrt() * (2.0 * core::f64::consts::PI * u4).cos();
        let zq = 0.6 * z1 + 0.8 * z2;
        let e = specific_energy(
            Section::Rectangular { width: b },
            y0 + sy * z1,
            q0 + sq * zq,
            g,
        )
        .unwrap();
        s += e;
        s2 += e * e;
    }
    let mean = s / f64::from(n);
    let sd = (s2 / f64::from(n) - mean * mean).sqrt();
    assert!(
        (p.output.std_dev - sd).abs() < 0.05 * sd,
        "{} vs {sd}",
        p.output.std_dev
    );
}
