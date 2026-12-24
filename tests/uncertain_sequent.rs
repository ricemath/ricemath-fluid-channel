//! `sequent_depth_u` and `sequent_depth_propagate`: the bits of the plain value, central
//! differences of the plain function, the reference rows, and the near-critical warning.
use ricemath_fluid_channel::uncertain::Measured;
use ricemath_fluid_channel::uncertain_flow::{sequent_depth_propagate, sequent_depth_u};
use ricemath_fluid_channel::{Section, sequent_depth};

fn m(v: f64) -> Measured<f64> {
    Measured::new(v, 0.001).unwrap()
}

fn plain(w: f64, y: f64, q: f64, g: f64) -> f64 {
    sequent_depth(Section::Rectangular { width: w }, y, q, g).unwrap()
}

#[test]
fn value_bits_equal_plain_and_exact_gives_zero() {
    let u = sequent_depth_u(
        Section::Rectangular { width: m(2.0) },
        m(0.2),
        m(1.5),
        Measured::exact(9.81),
    )
    .unwrap();
    assert_eq!(u.value.to_bits(), plain(2.0, 0.2, 1.5, 9.81).to_bits());
    assert!(u.std_dev > 0.0);
    let e = Measured::exact;
    let z = sequent_depth_u(
        Section::Rectangular { width: e(2.0) },
        e(0.2),
        e(1.5),
        e(9.81),
    )
    .unwrap();
    assert_eq!(z.std_dev, 0.0);
}

#[test]
fn gradient_matches_central_differences_both_sides() {
    // supercritical depth 0.2 and subcritical depth 1.2 (the conjugate depth from each side)
    for y in [0.2, 1.2] {
        let p = sequent_depth_propagate(
            Section::Rectangular { width: 2.0 },
            y,
            1.5,
            9.81,
            [0.001; 5],
            None,
        )
        .unwrap();
        let x = [2.0, 0.0, y, 1.5, 9.81];
        for k in [0usize, 2, 3, 4] {
            let step = 1e-6;
            let f = |d: f64| {
                let mut z = x;
                z[k] += d;
                plain(z[0], z[2], z[3], z[4])
            };
            let fd = (f(step) - f(-step)) / (2.0 * step);
            let g = p.gradient[k];
            assert!(
                (g - fd).abs() <= 1e-6 * fd.abs().max(1.0),
                "slot {k} y {y}: {g} vs {fd}"
            );
        }
        assert_eq!(p.gradient[1], 0.0);
    }
}

#[test]
fn reference_rows_agree_at_1e9() {
    let text = std::fs::read_to_string("tests/data/uncertain_reference.tsv").unwrap();
    let mut n = 0;
    for line in text.lines().filter(|l| l.starts_with("sequent_depth")) {
        let c: Vec<&str> = line.split('\t').collect();
        let v = |i: usize| c[i].parse::<f64>().unwrap();
        // columns: name kind width g depth q d_width d_depth d_q d_g value
        let (w, g, y, q) = (v(2), v(3), v(4), v(5));
        let p = sequent_depth_propagate(
            Section::Rectangular { width: w },
            y,
            q,
            g,
            [0.0; 5],
            None,
        )
        .unwrap();
        let want = [(0, v(6)), (2, v(7)), (3, v(8)), (4, v(9))];
        for (k, d) in want {
            assert!(
                (p.gradient[k] - d).abs() <= 1e-9 * d.abs().max(1e-12),
                "{line} slot {k}: {} vs {d}",
                p.gradient[k]
            );
        }
        assert!((p.output.value - v(10)).abs() <= 1e-9 * v(10).abs());
        n += 1;
    }
    assert_eq!(n, 4);
}

#[test]
fn near_critical_depth_warns_and_far_does_not() {
    let s = Section::Rectangular { width: m(2.0) };
    let yc = (1.5f64 * 1.5 / (4.0 * 9.81)).cbrt();
    let near = sequent_depth_u(
        s,
        Measured::new(yc * 0.99, 0.01).unwrap(),
        m(1.5),
        Measured::exact(9.81),
    );
    if let Ok(u) = near {
        assert!(u.warning.is_some());
        assert!(u.std_dev.is_finite());
    }
    let far = sequent_depth_u(s, m(0.2), m(1.5), Measured::exact(9.81)).unwrap();
    assert!(far.warning.is_none());
}
