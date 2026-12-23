//! The `_u` and `_propagate` forms of the sediment functions.

use ricemath_fluid_channel::sediment::{
    bedload_eb, bedload_mpm, critical_shear_stress, shields_parameter,
};
use ricemath_fluid_channel::uncertain::{Measured, UncertainError};
use ricemath_fluid_channel::uncertain_sediment::{
    bedload_eb_propagate, bedload_eb_u, bedload_mpm_propagate, bedload_mpm_u,
    critical_shear_stress_propagate, critical_shear_stress_u, shields_parameter_propagate,
    shields_parameter_u,
};

/// Central difference of `f` at `x`, slot `i`.
fn fd<const N: usize>(f: &dyn Fn(&[f64; N]) -> f64, x: &[f64; N], i: usize) -> f64 {
    let h = 1e-6 * x[i].abs().max(1e-3);
    let (mut p, mut m) = (*x, *x);
    p[i] += h;
    m[i] -= h;
    (f(&p) - f(&m)) / (2.0 * h)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * a.abs().max(b.abs()).max(1e-12)
}

/// A fixed-seed generator (xorshift) and a normal deviate by Box-Muller.
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.unit(), self.unit());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

fn mc_std(f: &dyn Fn(&[f64; 6]) -> f64, x: &[f64; 6], sd: &[f64; 6]) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n = 200_000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let mut p = *x;
        for (pi, ui) in p.iter_mut().zip(sd) {
            *pi += ui * rng.normal();
        }
        let y = f(&p);
        s += y;
        s2 += y * y;
    }
    let m = s / f64::from(n);
    (s2 / f64::from(n) - m * m).max(0.0).sqrt()
}

#[test]
fn gradients_match_differences() {
    let sdv = [0.1; 5];
    let x = [16.5, 2650.0, 1000.0, 0.01, 10.0];
    let p = shields_parameter_propagate(x[0], x[1], x[2], x[3], x[4], sdv, None).unwrap();
    let f = |v: &[f64; 5]| shields_parameter(v[0], v[1], v[2], v[3], v[4]).unwrap();
    for (i, gi) in p.gradient.iter().enumerate() {
        assert!(close(*gi, fd(&f, &x, i)), "shields slot {i}");
    }
    let x = [0.05, 2650.0, 1000.0, 0.01, 10.0];
    let p = critical_shear_stress_propagate(x[0], x[1], x[2], x[3], x[4], sdv, None).unwrap();
    let f = |v: &[f64; 5]| critical_shear_stress(v[0], v[1], v[2], v[3], v[4]).unwrap();
    for (i, gi) in p.gradient.iter().enumerate() {
        assert!(close(*gi, fd(&f, &x, i)), "critical slot {i}");
    }
    let x = [25.0, 0.047, 2650.0, 1000.0, 0.01, 9.81];
    let p = bedload_mpm_propagate(x[0], x[1], x[2], x[3], x[4], x[5], [0.0; 6], None).unwrap();
    let f = |v: &[f64; 6]| bedload_mpm(v[0], v[1], v[2], v[3], v[4], v[5]).unwrap();
    for (i, gi) in p.gradient.iter().enumerate() {
        assert!(close(*gi, fd(&f, &x, i)), "mpm slot {i}");
    }
    let x = [25.0, 0.01, 2650.0, 1000.0, 0.01, 9.81, 1e-6];
    let p = bedload_eb_propagate(x[0], x[1], x[2], x[3], x[4], x[5], x[6], [0.0; 7], None).unwrap();
    let f = |v: &[f64; 7]| bedload_eb(v[0], v[1], v[2], v[3], v[4], v[5], v[6]).unwrap();
    for (i, gi) in p.gradient.iter().enumerate() {
        assert!(close(*gi, fd(&f, &x, i)), "eb slot {i}");
    }
}

#[test]
fn value_bits_and_exact_inputs() {
    let m = |v: f64| Measured::new(v, 0.3).unwrap();
    let e = Measured::exact;
    let u = bedload_mpm_u(m(25.0), e(0.047), e(2650.0), e(1000.0), e(0.01), e(9.81)).unwrap();
    let plain: f64 = bedload_mpm(25.0, 0.047, 2650.0, 1000.0, 0.01, 9.81).unwrap();
    assert_eq!(u.value.to_bits(), plain.to_bits());
    assert!(u.std_dev > 0.0);
    let z = bedload_mpm_u(e(25.0), e(0.047), e(2650.0), e(1000.0), e(0.01), e(9.81)).unwrap();
    assert_eq!(z.std_dev, 0.0);
    let s = shields_parameter_u(m(16.5), e(2650.0), e(1000.0), e(0.01), e(10.0)).unwrap();
    assert_eq!(
        s.value.to_bits(),
        shields_parameter(16.5_f64, 2650.0, 1000.0, 0.01, 10.0)
            .unwrap()
            .to_bits()
    );
    let c = critical_shear_stress_u(m(0.05), e(2650.0), e(1000.0), e(0.01), e(10.0)).unwrap();
    assert!(c.std_dev > 0.0);
    let bad = Measured::new(1.0, -1.0);
    assert!(bad.is_err());
}

#[test]
fn mpm_corner_not_below_monte_carlo() {
    // theta_c at the nominal shear stress: the corner of the rate.
    let theta = 0.047;
    let tau = theta * (2650.0 - 1000.0) * 9.81 * 0.01;
    let x = [tau, 0.047, 2650.0, 1000.0, 0.01, 9.81];
    let sd = [0.05 * tau, 0.0, 0.0, 0.0, 0.0, 0.0];
    let m = |i: usize| Measured::new(x[i], sd[i]).unwrap();
    let u = bedload_mpm_u(m(0), m(1), m(2), m(3), m(4), m(5)).unwrap();
    assert!(u.warning.is_some());
    let f = |v: &[f64; 6]| bedload_mpm(v[0], v[1], v[2], v[3], v[4], v[5]).unwrap();
    assert!(u.std_dev >= 0.99 * mc_std(&f, &x, &sd));
}

#[test]
fn mpm_corner_linked_inputs() {
    let tau = 0.047 * 1650.0 * 9.81 * 0.01;
    let x = [tau, 0.047, 2650.0, 1000.0, 0.01, 9.81];
    let sdv = [0.05 * tau, 0.0, 0.0, 0.0, 0.0, 0.0];
    let p = bedload_mpm_propagate(x[0], x[1], x[2], x[3], x[4], x[5], sdv, None).unwrap();
    assert!(p.output.std_dev > 0.0);
    assert!(p.output.warning.is_some());
}

#[test]
fn eb_jump_is_unavailable() {
    let e = Measured::exact;
    let tau = 0.047 * 1650.0 * 9.81 * 0.01;
    let near = Measured::new(tau, 0.02 * tau).unwrap();
    let r = bedload_eb_u(
        near,
        e(0.047),
        e(2650.0),
        e(1000.0),
        e(0.01),
        e(9.81),
        e(1e-6),
    );
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    // theta_c = 0 has no step: a corner with the warning.
    let r = bedload_eb_u(
        Measured::new(0.001, 0.01).unwrap(),
        e(0.0),
        e(2650.0),
        e(1000.0),
        e(0.01),
        e(9.81),
        e(1e-6),
    )
    .unwrap();
    assert!(r.warning.is_some());
    // far from the seam: no warning.
    let r = bedload_eb_u(
        Measured::new(25.0, 0.1).unwrap(),
        e(0.047),
        e(2650.0),
        e(1000.0),
        e(0.01),
        e(9.81),
        e(1e-6),
    )
    .unwrap();
    assert!(r.warning.is_none());
}

#[test]
fn near_limit_and_errors() {
    let e = Measured::exact;
    let w = shields_parameter_u(
        Measured::new(0.1, 0.1).unwrap(),
        e(2650.0),
        e(1000.0),
        e(0.01),
        e(10.0),
    )
    .unwrap();
    assert_eq!(w.warning.map(|w| w.input), Some("shear_stress"));
    let w = shields_parameter_u(
        e(1.0),
        Measured::new(1001.0, 1.0).unwrap(),
        e(1000.0),
        e(0.01),
        e(10.0),
    )
    .unwrap();
    assert_eq!(w.warning.map(|w| w.input), Some("sediment_density"));
    assert!(shields_parameter_u(e(-1.0), e(2650.0), e(1000.0), e(0.01), e(10.0)).is_err());
}
