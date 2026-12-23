//! `jump_head_loss_u` against central differences of the plain function and the rules of the row.
use ricemath_fluid_channel::uncertain::Measured;
use ricemath_fluid_channel::uncertain_flow::{jump_head_loss_propagate, jump_head_loss_u};
use ricemath_fluid_channel::{Section, jump_head_loss};

fn m(v: f64) -> Measured<f64> {
    Measured::new(v, 0.001).unwrap()
}

fn plain(w: f64, y: f64, q: f64, g: f64) -> f64 {
    jump_head_loss(Section::Rectangular { width: w }, y, q, g).unwrap()
}

#[test]
fn value_bits_equal_plain_and_exact_gives_zero() {
    let u = jump_head_loss_u(
        Section::Rectangular { width: m(2.0) },
        m(0.4),
        m(1.5),
        Measured::exact(9.81),
    )
    .unwrap();
    assert_eq!(u.value.to_bits(), plain(2.0, 0.4, 1.5, 9.81).to_bits());
    assert!(u.std_dev > 0.0);
    let e = Measured::exact;
    let z = jump_head_loss_u(
        Section::Rectangular { width: e(2.0) },
        e(0.4),
        e(1.5),
        e(9.81),
    )
    .unwrap();
    assert_eq!(z.std_dev, 0.0);
}

#[test]
fn gradient_matches_central_differences_both_sides() {
    // supercritical depth 0.4 and subcritical depth 1.2 (the same jump from the other side)
    for y in [0.4, 1.2] {
        let p = jump_head_loss_propagate(
            Section::Rectangular { width: 2.0 },
            y,
            1.5,
            9.81,
            [0.001; 5],
            None,
        )
        .unwrap();
        let x = [2.0, 0.0, y, 1.5, 9.81];
        for (i, k) in [0usize, 2, 3, 4].into_iter().enumerate() {
            let _ = i;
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
fn near_critical_depth_warns_and_far_does_not() {
    let s = Section::Rectangular { width: m(2.0) };
    let yc = (1.5f64 * 1.5 / (4.0 * 9.81)).cbrt();
    let near = jump_head_loss_u(
        s,
        Measured::new(yc * 0.99, 0.01).unwrap(),
        m(1.5),
        Measured::exact(9.81),
    );
    if let Ok(u) = near {
        assert!(u.warning.is_some());
        assert!(u.std_dev.is_finite());
    }
    let far = jump_head_loss_u(s, m(0.4), m(1.5), Measured::exact(9.81)).unwrap();
    assert!(far.warning.is_none());
}

#[test]
fn reference_rows_agree_at_1e9() {
    let text = std::fs::read_to_string("tests/data/uncertain_reference.tsv").unwrap();
    let mut n = 0;
    for line in text.lines().filter(|l| l.starts_with("jump_head_loss")) {
        let c: Vec<&str> = line.split('\t').collect();
        let v = |i: usize| c[i].parse::<f64>().unwrap();
        // columns: name kind width g depth q d_width d_depth d_q d_g value
        let (w, g, y, q) = (v(2), v(3), v(4), v(5));
        let p =
            jump_head_loss_propagate(Section::Rectangular { width: w }, y, q, g, [0.0; 5], None)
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
