//! Fixture replays and properties of specific energy and alternate depth.

mod common;

use ricemath_fluid_channel::critical::critical_depth;
use ricemath_fluid_channel::energy::{alternate_depth, specific_energy};
use ricemath_fluid_channel::section::Section;
use ricemath_fluid_channel::{Error, Float};

const VARIANTS: [&str; 4] = ["rect/3", "trap/2/1.5", "tri/0.75", "circ/1.2"];

fn replay_all<T: Float>() -> [(usize, usize); 2] {
    let r = common::replay::<T, _>("specific_energy", |v, a| {
        specific_energy(common::section::<T>(v), a[0], a[1], a[2])
    });
    let a = common::replay::<T, _>("alternate_depth", |v, a| {
        alternate_depth(common::section::<T>(v), a[0], a[1], a[2])
    });
    [(r.rows, r.error_rows), (a.rows, a.error_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(129, 22), (91, 29)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(129, 23), (91, 29)]);
}

fn relative(got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{got} != {want}"
    );
}

#[test]
fn energy_is_least_at_critical_depth() {
    let g = 9.80665;
    for variant in VARIANTS {
        let s = common::section::<f64>(variant);
        for q in [0.1, 2.0] {
            let yc = critical_depth(s, q, g).unwrap();
            let e = specific_energy(s, yc, q, g).unwrap();
            assert!(e < specific_energy(s, 0.99 * yc, q, g).unwrap());
            assert!(e < specific_energy(s, 1.01 * yc, q, g).unwrap());
        }
    }
}

#[test]
fn alternate_depth_preserves_energy_and_round_trips() {
    let g = 9.80665;
    for variant in VARIANTS {
        let s = common::section::<f64>(variant);
        for q in [0.1, 2.0] {
            let yc = critical_depth(s, q, g).unwrap();
            let upper = if let Section::Circular { diameter } = s {
                (2.0 * yc).min(0.95 * diameter)
            } else {
                2.0 * yc
            };
            for y in [0.5 * yc, upper] {
                let result = alternate_depth(s, y, q, g);
                if matches!(result, Err(Error::NoValue { .. })) {
                    assert!(matches!(s, Section::Circular { .. }));
                    continue;
                }
                let y2 = result.unwrap();
                assert!((y - yc) * (y2 - yc) < 0.0);
                relative(
                    specific_energy(s, y2, q, g).unwrap(),
                    specific_energy(s, y, q, g).unwrap(),
                    1e-12,
                );
                relative(alternate_depth(s, y2, q, g).unwrap(), y, 1e-10);
            }
        }
    }
}

#[test]
fn zero_discharge_energy_is_depth_and_has_no_alternate() {
    for variant in VARIANTS {
        let s = common::section::<f64>(variant);
        for depth in [0.1, 0.5, 1.0] {
            assert_eq!(specific_energy(s, depth, 0.0, 9.80665), Ok(depth));
            assert!(matches!(
                alternate_depth(s, depth, 0.0, 9.80665),
                Err(Error::InvalidInput {
                    name: "discharge",
                    ..
                })
            ));
        }
    }
}

#[test]
fn circle_has_no_alternate_above_full_depth_energy() {
    let s = Section::Circular { diameter: 1.2_f64 };
    assert!(
        specific_energy(s, 1.2, 0.1, 9.80665).unwrap()
            < specific_energy(s, 0.01, 0.1, 9.80665).unwrap()
    );
    assert!(matches!(
        alternate_depth(s, 0.01, 0.1, 9.80665),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn velocity_form_avoids_discharge_squared_overflow() {
    let s = Section::Rectangular { width: 3.0_f32 };
    assert!(specific_energy(s, 1.0, 5e19, 9.80665).unwrap().is_finite());
    assert!(matches!(
        specific_energy(s, 1e-4, 5e19, 9.80665),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn f32_agrees_with_f64_at_same_inputs() {
    let g = 9.80665_f32;
    for variant in VARIANTS {
        let small = common::section::<f32>(variant);
        // These section dimensions are exactly representable in f32 except the circle.
        let large = match small {
            Section::Circular { diameter } => Section::Circular {
                diameter: f64::from(diameter),
            },
            _ => common::section::<f64>(variant),
        };
        for q in [0.1_f32, 2.0] {
            let yc = critical_depth(small, q, g).unwrap();
            for depth in [0.8 * yc, 1.1 * yc] {
                relative(
                    f64::from(specific_energy(small, depth, q, g).unwrap()),
                    specific_energy(large, f64::from(depth), f64::from(q), f64::from(g)).unwrap(),
                    64.0 * f64::from(f32::EPSILON),
                );
                relative(
                    f64::from(alternate_depth(small, depth, q, g).unwrap()),
                    alternate_depth(large, f64::from(depth), f64::from(q), f64::from(g)).unwrap(),
                    64.0 * f64::from(f32::EPSILON),
                );
            }
        }
    }
}
