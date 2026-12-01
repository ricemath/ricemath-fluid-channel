//! Tests of the section geometry (seed): the replay of every fixture row with the routes O, X
//! and P, and properties of the geometry.

mod common;

use ricemath_fluid_channel::section::{
    Section, centroid_depth, flow_area, hydraulic_radius, top_width, wetted_perimeter,
};
use ricemath_fluid_channel::{Error, Float};

/// The rows and the error rows of each function, the same in `values.tsv` and
/// `values_f32.tsv`.
const COUNTS: [(usize, usize); 5] = [(79, 17), (79, 17), (79, 17), (79, 17), (79, 17)];

type GeoFn<T> = fn(Section<T>, T) -> Result<T, Error>;

fn replay_all<T: Float>() -> Vec<(usize, usize)> {
    let fns: [(&str, GeoFn<T>); 5] = [
        ("flow_area", flow_area::<T>),
        ("wetted_perimeter", wetted_perimeter::<T>),
        ("top_width", top_width::<T>),
        ("hydraulic_radius", hydraulic_radius::<T>),
        ("centroid_depth", centroid_depth::<T>),
    ];
    fns.iter()
        .map(|(name, f)| {
            let r = common::replay::<T, _>(name, |v, a| f(common::section(v), a[0]));
            (r.rows, r.error_rows)
        })
        .collect()
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

/// Route P: a trapezoid with side slope 0 is the rectangle of its bed width, and a trapezoid
/// is a rectangle plus a triangle (area and first moment add up).
#[test]
fn trapezoid_is_rectangle_plus_triangle() {
    let (b, z, y) = (2.5_f64, 1.25, 0.8);
    let trap = Section::Trapezoidal {
        bottom_width: b,
        side_slope: z,
    };
    let rect = Section::Rectangular { width: b };
    let tri = Section::Triangular { side_slope: z };
    let flat = Section::Trapezoidal {
        bottom_width: b,
        side_slope: 0.0,
    };
    assert_eq!(flow_area(flat, y), flow_area(rect, y));
    assert_eq!(wetted_perimeter(flat, y), wetted_perimeter(rect, y));
    let a = flow_area(trap, y).unwrap();
    let parts = flow_area(rect, y).unwrap() + flow_area(tri, y).unwrap();
    assert!(common::close(a, parts, 4.0));
    let m = a * centroid_depth(trap, y).unwrap();
    let mr = flow_area(rect, y).unwrap() * centroid_depth(rect, y).unwrap();
    let mt = flow_area(tri, y).unwrap() * centroid_depth(tri, y).unwrap();
    assert!(common::close(m, mr + mt, 8.0));
}

/// Route P: a circle at depth y and at depth D - y fills the whole circle together (area and
/// perimeter), and the top widths are equal (the depths are chosen so that `D - y` is exact).
#[test]
fn circle_halves_are_complements() {
    let d = 1.25_f64;
    let s = Section::Circular { diameter: d };
    let full = flow_area(s, d).unwrap();
    for y in [1.0 / 1_048_576.0, 0.0625, 0.375, 0.5625] {
        let a = flow_area(s, y).unwrap() + flow_area(s, d - y).unwrap();
        assert!(common::close(a, full, 8.0), "{y}");
        let p = wetted_perimeter(s, y).unwrap() + wetted_perimeter(s, d - y).unwrap();
        assert!(common::close(p, core::f64::consts::PI * d, 8.0), "{y}");
        let t1 = top_width(s, y).unwrap();
        assert!(common::close(t1, top_width(s, d - y).unwrap(), 4.0), "{y}");
    }
}

/// Route P: the scale rule: lengths scale with s, the area with s^2 (s = 4, exact in the
/// inputs).
#[test]
fn scaling() {
    let pairs = [
        (
            Section::Circular { diameter: 0.75_f64 },
            Section::Circular { diameter: 3.0 },
        ),
        (
            Section::Trapezoidal {
                bottom_width: 0.75,
                side_slope: 0.5,
            },
            Section::Trapezoidal {
                bottom_width: 3.0,
                side_slope: 0.5,
            },
        ),
    ];
    for (s, big) in pairs {
        let (a, a4) = (flow_area(s, 0.3).unwrap(), flow_area(big, 1.2).unwrap());
        assert!(common::close(a4, 16.0 * a, 4.0));
        let (r, r4) = (
            hydraulic_radius(s, 0.3).unwrap(),
            hydraulic_radius(big, 1.2).unwrap(),
        );
        assert!(common::close(r4, 4.0 * r, 4.0));
    }
}

/// Route P: the f32 functions agree with the f64 functions at f32 inputs, also at a small
/// depth in a circle, where the series form is used.
#[test]
fn f32_agrees_with_f64() {
    for y in [1e-6_f32, 1e-3, 0.2, 0.9] {
        let a = flow_area(Section::Circular { diameter: 1.2_f32 }, y).unwrap();
        let b = flow_area(
            Section::Circular {
                diameter: f64::from(1.2_f32),
            },
            f64::from(y),
        )
        .unwrap();
        assert!(Float::abs(f64::from(a) - b) <= 64.0 * f64::from(f32::EPSILON) * b);
    }
}
