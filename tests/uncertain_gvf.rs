//! The `_u` and `_propagate` forms of the friction, profile-slope and normal-depth functions.

use ricemath_fluid_channel::uncertain::{Measured, UncertainError};
use ricemath_fluid_channel::uncertain_gvf::{
    chezy_normal_depth_propagate, chezy_normal_depth_u, friction_slope_propagate, friction_slope_u,
    gvf_slope_propagate, gvf_slope_u, normal_depth_propagate, normal_depth_u,
};
use ricemath_fluid_channel::{
    Section, chezy_normal_depth, friction_slope, gvf_slope, normal_depth,
};

fn sec(kind: u8, a: f64, b: f64) -> Section<f64> {
    match kind {
        0 => Section::Rectangular { width: a },
        1 => Section::Trapezoidal {
            bottom_width: a,
            side_slope: b,
        },
        _ => Section::Triangular { side_slope: a },
    }
}

/// Central difference over slot `i` of `f`.
fn fd<const N: usize>(f: &dyn Fn(&[f64; N]) -> f64, x: &[f64; N], i: usize) -> f64 {
    let h = 1e-6 * x[i].abs().max(1e-3);
    let (mut p, mut m) = (*x, *x);
    p[i] += h;
    m[i] -= h;
    (f(&p) - f(&m)) / (2.0 * h)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-5 * a.abs().max(b.abs()).max(1e-9)
}

#[test]
fn friction_gradient() {
    for kind in 0..3 {
        let x = [3.0, 1.5, 1.2, 4.0, 0.013, 1.0];
        let f =
            |v: &[f64; 6]| friction_slope(sec(kind, v[0], v[1]), v[2], v[3], v[4], v[5]).unwrap();
        let p = friction_slope_propagate(
            sec(kind, x[0], x[1]),
            x[2],
            x[3],
            x[4],
            x[5],
            [0.1; 6],
            None,
        )
        .unwrap();
        let used: &[usize] = match kind {
            0 => &[0, 2, 3, 4, 5],
            1 => &[0, 1, 2, 3, 4, 5],
            _ => &[0, 2, 3, 4, 5],
        };
        for &i in used {
            assert!(close(p.gradient[i], fd(&f, &x, i)), "kind {kind} slot {i}");
        }
    }
}

#[test]
fn gvf_gradient() {
    let x = [3.0, 0.0, 1.2, 4.0, 0.013, 0.001, 1.0, 9.81];
    let f =
        |v: &[f64; 8]| gvf_slope(sec(0, v[0], v[1]), v[2], v[3], v[4], v[5], v[6], v[7]).unwrap();
    let p = gvf_slope_propagate(
        sec(0, x[0], x[1]),
        x[2],
        x[3],
        x[4],
        x[5],
        x[6],
        x[7],
        [0.1; 8],
        None,
    )
    .unwrap();
    for i in [0, 2, 3, 4, 5, 6, 7] {
        assert!(close(p.gradient[i], fd(&f, &x, i)), "slot {i}");
    }
}

#[test]
fn normal_depth_gradients() {
    for kind in 0..3 {
        let x = [3.0, 1.5, 4.0, 0.013, 0.001, 1.0];
        let f = |v: &[f64; 6]| normal_depth(sec(kind, v[0], v[1]), v[2], v[3], v[4], v[5]).unwrap();
        let p = normal_depth_propagate(
            sec(kind, x[0], x[1]),
            x[2],
            x[3],
            x[4],
            x[5],
            [0.1; 6],
            None,
        )
        .unwrap();
        let used: &[usize] = if kind == 1 {
            &[0, 1, 2, 3, 4, 5]
        } else {
            &[0, 2, 3, 4, 5]
        };
        for &i in used {
            assert!(
                close(p.gradient[i], fd(&f, &x, i)),
                "manning kind {kind} slot {i}"
            );
        }
        let y = [3.0, 1.5, 4.0, 50.0, 0.001];
        let f = |v: &[f64; 5]| chezy_normal_depth(sec(kind, v[0], v[1]), v[2], v[3], v[4]).unwrap();
        let p =
            chezy_normal_depth_propagate(sec(kind, y[0], y[1]), y[2], y[3], y[4], [0.1; 5], None)
                .unwrap();
        let used: &[usize] = if kind == 1 {
            &[0, 1, 2, 3, 4]
        } else {
            &[0, 2, 3, 4]
        };
        for &i in used {
            assert!(
                close(p.gradient[i], fd(&f, &y, i)),
                "chezy kind {kind} slot {i}"
            );
        }
    }
}

#[test]
fn bits_zero_and_errors() {
    let m = |v: f64| Measured::new(v, 0.01).unwrap();
    let e = Measured::exact;
    let s = Section::Rectangular { width: m(3.0) };
    let u = normal_depth_u(s, m(4.0), e(0.013), e(0.001), e(1.0)).unwrap();
    let plain = normal_depth(sec(0, 3.0, 0.0), 4.0, 0.013, 0.001, 1.0).unwrap();
    assert_eq!(u.value.to_bits(), plain.to_bits());
    let ex = Section::Rectangular { width: e(3.0) };
    assert_eq!(
        normal_depth_u(ex, e(4.0), e(0.013), e(0.001), e(1.0))
            .unwrap()
            .std_dev,
        0.0
    );
    let c = chezy_normal_depth_u(s, m(4.0), e(50.0), e(0.001)).unwrap();
    assert!(c.std_dev > 0.0);
    let f = friction_slope_u(s, m(1.2), m(4.0), e(0.013), e(1.0)).unwrap();
    assert!(f.std_dev > 0.0);
    // Near the lower limit of the discharge: the warning names it.
    let w = normal_depth_u(
        s,
        Measured::new(4.0, 3.0).unwrap(),
        e(0.013),
        e(0.001),
        e(1.0),
    )
    .unwrap();
    assert_eq!(w.warning.map(|w| w.input), Some("discharge"));
}

#[test]
fn gvf_pole_is_unavailable() {
    let e = Measured::exact;
    // Rectangular 3 m wide, Q = 3 * sqrt(9.81 * 1) at y = 1: Fr = 1.
    let q = 3.0 * 9.81_f64.sqrt() * 0.999;
    let s = Section::Rectangular { width: e(3.0) };
    let near = Measured::new(1.0, 0.05).unwrap();
    let r = gvf_slope_u(s, near, e(q), e(0.013), e(0.001), e(1.0), e(9.81));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    let far = Measured::new(0.5, 0.001).unwrap();
    assert!(gvf_slope_u(s, far, e(q), e(0.013), e(0.001), e(1.0), e(9.81)).is_ok());
}
