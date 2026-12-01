//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! textbook forms that cancel or overflow fail the fixture rows of the hard cases. The accept
//! tests feed the helper the fixture values themselves (no function of the crate), so they
//! prove that the bounds and the properties of the fixtures hold for exact data, for every
//! function of the plan.

mod common;

use std::collections::HashMap;

use common::{Table, opt};
use ricemath_fluid_channel::section::{Section, flow_area, top_width};
use ricemath_fluid_channel::{Error, Float, critical_depth};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("flow_area", |v, a| {
        flow_area(common::section(v), a[0]).map(|x| x * (1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("critical_depth", |v, a| {
        critical_depth(common::section(v), a[0], a[1]).map(|x| x * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "expected InvalidInput:depth")]
fn replay_rejects_a_missing_depth_check() {
    common::replay::<f64, _>("top_width", |v, a| match common::section::<f64>(v) {
        Section::Circular { diameter } if a[0] > diameter => Ok(0.0),
        s => top_width(s, a[0]),
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("flow_area", |v, a| {
        flow_area(common::section(v), a[0]).map_err(|_| Error::InvalidInput {
            name: "diameter",
            reason: "",
        })
    });
}

/// The textbook segment area `D^2 (theta - sin theta) / 8` with `theta = 2 acos(1 - 2 y / D)`
/// cancels at a small depth.
#[test]
#[should_panic(expected = "route O")]
fn replay_rejects_the_textbook_circle_area() {
    common::replay::<f64, _>("flow_area", |v, a| match common::section::<f64>(v) {
        Section::Circular { diameter: d } if a[0] > 0.0 && a[0] <= d => {
            let th = 2.0 * (1.0 - 2.0 * a[0] / d).acos();
            Ok(d * d / 8.0 * (th - th.sin()))
        }
        s => flow_area(s, a[0]),
    });
}

/// The textbook specific energy `y + Q^2 / (2 g A^2)` overflows `Q^2` in f32 where the result
/// is finite.
#[test]
#[should_panic(expected = "expected a value, got the error NoValue")]
fn replay_rejects_the_textbook_specific_energy_in_f32() {
    common::replay::<f32, _>("specific_energy", |v, a| {
        let (y, q, g) = (a[0], a[1], a[2]);
        let ok = y > 0.0 && q >= 0.0 && g > 0.0 && y.is_finite() && q.is_finite() && g.is_finite();
        if !ok {
            return Err(Error::InvalidInput {
                name: "depth",
                reason: "",
            });
        }
        let area = flow_area(common::section(v), y)?;
        let e = y + q * q / (2.0 * g * area * area);
        if e.is_finite() {
            Ok(e)
        } else {
            Err(Error::NoValue { reason: "" })
        }
    });
}

/// The textbook Belanger form `y (sqrt(1 + 8 F^2) - 1) / 2` cancels at a small Froude number.
#[test]
#[should_panic(expected = "route O")]
fn replay_rejects_the_textbook_belanger_form() {
    common::replay::<f64, _>("sequent_depth", |v, a| {
        let (y, q, g) = (a[0], a[1], a[2]);
        match common::section::<f64>(v) {
            Section::Rectangular { width } if y > 0.0 && q > 0.0 && g > 0.0 && width > 0.0 => {
                let vel = q / (width * y);
                let f2 = vel * vel / (g * y);
                Ok(y * ((1.0 + 8.0 * f2).sqrt() - 1.0) / 2.0)
            }
            _ => Err(Error::NoValue { reason: "" }),
        }
    });
}

type Key = (String, String, Vec<u64>);

/// The fixture values of each row, keyed by function, variant and the bits of the arguments
/// as `f64`: the oracle as a function.
struct Oracle {
    rows: HashMap<Key, Result<f64, Error>>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, v, e, o) = (
            t.col("function"),
            t.col("variant"),
            t.col("error"),
            t.col("o"),
        );
        let mut rows = HashMap::new();
        for r in &t.rows {
            let bits = common::args::<T>(&t, r)
                .iter()
                .map(|x| x.to_f64().to_bits())
                .collect();
            let value = match r[e].as_str() {
                "-" => Ok(opt(&r[o]).unwrap()),
                "NoValue" => Err(Error::NoValue { reason: "" }),
                text => {
                    let name: &'static str =
                        String::leak(text.split(':').nth(1).unwrap().to_string());
                    if text.starts_with("OutOfRange:") {
                        Err(Error::OutOfRange { name, reason: "" })
                    } else {
                        Err(Error::InvalidInput { name, reason: "" })
                    }
                }
            };
            rows.insert((r[f].clone(), r[v].clone(), bits), value);
        }
        Self { rows }
    }

    fn get<T: Float>(&self, function: &str, variant: &str, args: &[T]) -> Result<T, Error> {
        let bits = args.iter().map(|x| x.to_f64().to_bits()).collect();
        self.rows[&(function.to_string(), variant.to_string(), bits)].map(T::from_f64)
    }
}

fn helpers_accept_the_oracle<T: Float>() -> usize {
    let oracle = Oracle::new::<T>();
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut names: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    names.sort();
    names.dedup();
    for name in &names {
        let r = common::replay::<T, _>(name, |v, a| oracle.get(name, v, a));
        assert!(r.worst <= 1.0, "{name}: {r:?}");
    }
    names.len()
}

#[test]
fn helpers_accept_the_f64_oracle() {
    assert_eq!(helpers_accept_the_oracle::<f64>(), 27);
}

#[test]
fn helpers_accept_the_f32_oracle() {
    assert_eq!(helpers_accept_the_oracle::<f32>(), 27);
}
