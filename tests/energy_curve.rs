//! Fixture replays and properties of the energy discharge curve functions.

mod common;

use ricemath_fluid_channel::critical::critical_depth;
use ricemath_fluid_channel::energy::{
    energy_discharge, max_discharge_at_energy, minimum_specific_energy,
};
use ricemath_fluid_channel::{Error, Float};

const VARIANTS: [&str; 4] = ["rect/3", "trap/2/1.5", "tri/0.75", "circ/1.2"];

/// Replays one function of a data file: values within `k eps scale` of route O, route X
/// within its bound, and the error rows. Returns (rows, error rows, route X rows).
fn replay_file<T: Float, F: Fn(&str, &[T]) -> Result<T, Error>>(
    file: &str,
    function: &str,
    f: F,
) -> (usize, usize, usize) {
    let t = common::Table::read_file(file);
    let (cf, cv, ce) = (t.col("function"), t.col("variant"), t.col("error"));
    let mut failures = Vec::new();
    let (mut rows, mut errors, mut xs) = (0, 0, 0);
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        rows += 1;
        let a = common::args::<T>(&t, r);
        let got = f(&r[cv], &a);
        let at = format!("{file} {function} {} {a:?}", r[cv]);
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
    assert!(rows > 0, "{file}: no rows of {function}");
    common::finish(file, &failures);
    (rows, errors, xs)
}

fn replay_all<T: Float>(file: &str) -> [(usize, usize, usize); 3] {
    [
        replay_file::<T, _>(file, "minimum_specific_energy", |v, a| {
            minimum_specific_energy(common::section::<T>(v), a[0], a[1])
        }),
        replay_file::<T, _>(file, "energy_discharge", |v, a| {
            energy_discharge(common::section::<T>(v), a[0], a[1], a[2])
        }),
        replay_file::<T, _>(file, "max_discharge_at_energy", |v, a| {
            max_discharge_at_energy(common::section::<T>(v), a[0], a[1])
        }),
    ]
}

#[test]
fn replay_f64() {
    for (rows, errors, xs) in replay_all::<f64>("../data/energy_curve.tsv") {
        assert!(rows > errors && errors > 0 && xs > 0);
    }
}

#[test]
fn replay_f32() {
    for (rows, errors, xs) in replay_all::<f32>("../data/energy_curve_f32.tsv") {
        assert!(rows > errors && errors > 0 && xs > 0);
    }
}

#[test]
fn rectangle_maximum_has_closed_form() {
    let (g, b) = (9.80665_f64, 3.0_f64);
    let s = common::section::<f64>("rect/3");
    for e in [0.1, 1.0, 7.5] {
        let q = max_discharge_at_energy(s, e, g).unwrap();
        let want = b * g.sqrt() * (2.0 * e / 3.0).powf(1.5);
        assert!(common::close(q, want, 64.0), "{q} != {want}");
    }
}

#[test]
fn minimum_energy_inverts_maximum_discharge() {
    let g = 9.80665_f64;
    for v in VARIANTS {
        let s = common::section::<f64>(v);
        for e in [0.3, 1.0] {
            let q = max_discharge_at_energy(s, e, g).unwrap();
            let back = minimum_specific_energy(s, q, g).unwrap();
            assert!(common::close(back, e, 256.0), "{v}: {back} != {e}");
        }
    }
}

#[test]
fn discharge_at_the_root_is_the_maximum_and_less_off_it() {
    let g = 9.80665_f64;
    let e = 0.8;
    for v in VARIANTS {
        let s = common::section::<f64>(v);
        let qmax = max_discharge_at_energy(s, e, g).unwrap();
        let yc = critical_depth(s, qmax, g).unwrap();
        let at_root = energy_discharge(s, yc, e, g).unwrap();
        assert!(
            common::close(at_root, qmax, 256.0),
            "{v}: {at_root} != {qmax}"
        );
        for m in [0.99, 1.01] {
            let off = energy_discharge(s, yc * m, e, g).unwrap();
            assert!(off < qmax, "{v}: {off} not below {qmax}");
        }
    }
}

#[test]
fn energy_below_depth_is_invalid() {
    let s = common::section::<f64>("rect/3");
    assert!(common::is_error(
        "InvalidInput:energy",
        &energy_discharge(s, 1.0, 0.5, 9.80665)
    ));
}
