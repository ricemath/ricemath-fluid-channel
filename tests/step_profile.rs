//! Tests of the standard step profile: replay of `tests/data/step_profile.tsv` (routes O and X)
//! and the properties of route P.

mod common;

use ricemath_fluid_channel::step::{Reach, standard_step_depth, standard_step_profile};
use ricemath_fluid_channel::{Error, Float};

/// The stations `h, 2h, .., m h`.
fn stations<T: Float>(h: T, m: T) -> Vec<T> {
    let mut xs = Vec::new();
    let mut i = T::ZERO;
    while i < m {
        i = i + T::ONE;
        xs.push(h * i);
    }
    xs
}

fn profile<T: Float>(variant: &str, a: &[T], m: T) -> Result<Vec<T>, Error> {
    let reach = Reach {
        discharge: a[0],
        n: a[1],
        slope: a[2],
        k: a[3],
        g: a[4],
    };
    let xs = stations(a[6], m);
    let mut depths = vec![T::ZERO; xs.len()];
    standard_step_profile(common::section(variant), reach, a[5], &xs, &mut depths)?;
    Ok(depths)
}

/// Replays one file; returns (value rows, error rows, route X rows).
fn replay<T: Float>(file: &str) -> (usize, usize, usize) {
    let t = common::Table::read_file(file);
    let (cv, ce) = (t.col("variant"), t.col("error"));
    let mut failures = Vec::new();
    let (mut rows, mut errors, mut xs) = (0, 0, 0);
    for r in &t.rows {
        rows += 1;
        let a = common::args::<T>(&t, r);
        let got = profile::<T>(&r[cv], &a, a[7]).map(|d| d.last().copied().unwrap_or(T::ZERO));
        let at = format!("{file} {} {a:?}", r[cv]);
        if r[ce] != "-" {
            errors += 1;
            if !common::is_error(&r[ce], &got) {
                failures.push(format!("{at}: expected {}, got {got:?}", r[ce]));
            }
            continue;
        }
        let Ok(y) = got else {
            failures.push(format!("{at}: expected a value, got {got:?}"));
            continue;
        };
        let y = y.to_f64();
        let o = common::num(&r[t.col("o")]);
        let bound =
            common::num(&r[t.col("k")]) * common::eps::<T>() * common::num(&r[t.col("scale")]);
        if !common::within((y - o).abs(), bound) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {o:e}, bound {bound:e}"
            ));
        }
        if let Some(x) = common::opt(&r[t.col("x")]) {
            xs += 1;
            if !common::within((y - x).abs(), bound + (x - o).abs()) {
                failures.push(format!("{at}: route X: got {y:e}, route X {x:e}"));
            }
        }
    }
    common::finish(file, &failures);
    (rows - errors, errors, xs)
}

#[test]
fn replay_f64() {
    let (values, errors, xs) = replay::<f64>("../data/step_profile.tsv");
    assert!(values == 24 && errors == 4 && xs > 0);
}

#[test]
fn replay_f32() {
    let (values, errors, xs) = replay::<f32>("../data/step_profile_f32.tsv");
    assert!(values == 24 && errors == 4 && xs > 0);
}

fn reach() -> Reach<f64> {
    Reach {
        discharge: 1.0,
        n: 0.013,
        slope: 1e-4,
        k: 1.0,
        g: 9.80665,
    }
}

#[test]
fn profile_is_bit_identical_to_a_loop_of_steps() {
    let s = common::section::<f64>("trap/2/1.5");
    let r = Reach {
        slope: 1e-3,
        ..reach()
    };
    let xs = [10.0, 25.0, 60.0, 100.0];
    let mut depths = [0.0; 4];
    standard_step_profile(s, r, 0.6, &xs, &mut depths).unwrap();
    let (mut y, mut prev) = (0.6, 0.0);
    for (x, d) in xs.iter().zip(depths) {
        y = standard_step_depth(s, r.discharge, r.n, r.slope, r.k, r.g, y, x - prev).unwrap();
        assert_eq!(y.to_bits(), d.to_bits());
        prev = *x;
    }
}

#[test]
fn bad_stations_and_lengths_are_invalid() {
    let s = common::section::<f64>("rect/3");
    let run = |xs: &[f64], n: usize| {
        let mut d = vec![0.0; n];
        standard_step_profile(s, reach(), 0.85, xs, &mut d)
    };
    for xs in [
        &[][..],
        &[0.0],
        &[10.0, 10.0],
        &[10.0, 5.0],
        &[-10.0, -5.0],
        &[10.0, -20.0],
        &[10.0, f64::NAN],
        &[f64::INFINITY],
    ] {
        assert!(
            common::is_error("InvalidInput:stations", &run(xs, xs.len()).map(|()| 0.0)),
            "{xs:?}"
        );
    }
    assert!(common::is_error(
        "InvalidInput:depths",
        &run(&[10.0, 20.0], 1).map(|()| 0.0)
    ));
    assert!(common::is_error(
        "InvalidInput:depths",
        &run(&[10.0], 2).map(|()| 0.0)
    ));
}

#[test]
fn earlier_depths_are_kept_on_a_step_error() {
    // The second station is so far that the profile cannot reach it, or is invalid; use a
    // wrong-direction start instead: the first step fails and the output is not changed.
    let s = common::section::<f64>("rect/3");
    let mut d = [7.0, 7.0];
    let got = standard_step_profile(s, reach(), 0.85, &[-10.0, -20.0], &mut d);
    assert!(common::is_error("OutOfRange:dx", &got.map(|()| 0.0)));
    assert_eq!(d, [7.0, 7.0]);
}

#[test]
fn depths_are_monotone_on_a_mild_slope() {
    let s = common::section::<f64>("rect/3");
    let xs = stations(50.0, 4.0);
    let mut d = [0.0; 4];
    standard_step_profile(s, reach(), 0.85, &xs, &mut d).unwrap();
    assert!(d[0] < 0.85 && d.windows(2).all(|w| w[1] < w[0]));
}
