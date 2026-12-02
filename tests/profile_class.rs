//! Exact fixture replay and depth-order properties of profile classification.
mod common;
use ricemath_fluid_channel::gvf::{Profile, gvf_slope, profile_class};
use ricemath_fluid_channel::{Error, Float, critical_depth, normal_depth};

fn index(p: Profile) -> u8 {
    match p {
        Profile::M1 => 1,
        Profile::M2 => 2,
        Profile::M3 => 3,
        Profile::S1 => 4,
        Profile::S2 => 5,
        Profile::S3 => 6,
        Profile::C1 => 7,
        Profile::C3 => 8,
        Profile::H2 => 9,
        Profile::H3 => 10,
        Profile::A2 => 11,
        Profile::A3 => 12,
        _ => panic!("unknown profile"),
    }
}

#[test]
fn replay_both_types() {
    replay::<f64>();
    replay::<f32>();
}
fn replay<T: Float>() {
    let name = if T::MANTISSA_DIGITS == 53 {
        "../data/profile_class.tsv"
    } else {
        "../data/profile_class_f32.tsv"
    };
    let t = common::Table::read_file(name);
    let mut errors = 0;
    for r in &t.rows {
        let a = common::args::<T>(&t, r);
        let [y, q, n, s, k, g] = a.as_slice() else {
            panic!("arguments")
        };
        let section = common::section::<T>(&r[t.col("variant")]);
        let result = profile_class(section, *y, *q, *n, *s, *k, *g);
        let error = &r[t.col("error")];
        if error == "-" {
            let p = result.unwrap();
            let actual = T::from_f64(f64::from(index(p))).to_f64();
            assert!((actual - common::num(&r[t.col("o")])).abs() < f64::EPSILON);
            assert!((actual - common::num(&r[t.col("x")])).abs() < f64::EPSILON);
            let gradient = gvf_slope(section, *y, *q, *n, *s, *k, *g).unwrap();
            let rising = matches!(
                p,
                Profile::M1 | Profile::M3 | Profile::S1 | Profile::S3 | Profile::H3 | Profile::A3
            );
            assert!(if rising {
                gradient > T::ZERO
            } else {
                gradient < T::ZERO
            });
        } else {
            assert!(common::is_error(
                error,
                &result.map(|p| T::from_f64(f64::from(index(p))))
            ));
            errors += 1;
        }
    }
    assert_eq!(errors, 6);
}

#[test]
fn depth_order_and_boundaries() {
    for v in ["rect/3", "trap/2/1.5", "tri/0.75", "circ/3"] {
        let section = common::section::<f64>(v);
        let yc = critical_depth(section, 1.0, 9.81).unwrap();
        for (s, expected) in [
            (0.0001, [Profile::M3, Profile::M2, Profile::M1]),
            (0.05, [Profile::S3, Profile::S2, Profile::S1]),
        ] {
            let yn = normal_depth(section, 1.0, 0.013, s, 1.0).unwrap();
            let depths = [0.5 * yn.min(yc), yn.midpoint(yc), 1.2 * yn.max(yc)];
            for (y, p) in depths.into_iter().zip(expected) {
                assert_eq!(
                    profile_class(section, y, 1.0, 0.013, s, 1.0, 9.81).unwrap(),
                    p
                );
            }
            for y in [yn, yc] {
                assert!(matches!(
                    profile_class(section, y, 1.0, 0.013, s, 1.0, 9.81),
                    Err(Error::NoValue { .. })
                ));
            }
        }
    }
}

#[test]
fn critical_bed_classes_and_horizontal_boundaries() {
    critical_cases::<f64>();
    critical_cases::<f32>();
}
fn critical_cases<T: Float>() {
    let s = common::section::<T>("rect/2");
    let one = T::ONE;
    // At y=1, A=2, R=1/2; choose k so Manning conveyance is exactly 2.
    let k = one / T::HALF.cbrt().powf(T::TWO);
    let yc = critical_depth(s, T::TWO, one).unwrap();
    let yn = normal_depth(s, T::TWO, one, one, k).unwrap();
    assert!((yn - yc).abs() < T::EPSILON);
    for (y, p) in [(T::HALF, Profile::C3), (T::TWO, Profile::C1)] {
        assert_eq!(profile_class(s, y, T::TWO, one, one, k, one).unwrap(), p);
    }
    for slope in [T::ZERO, -one] {
        assert!(matches!(
            profile_class(s, yc, T::TWO, one, slope, k, one),
            Err(Error::NoValue { .. })
        ));
    }
}
