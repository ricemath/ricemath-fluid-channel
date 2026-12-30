//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_fluid_channel::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

const G: f64 = 9.81;

#[test]
fn section_trapezoid_with_no_slope_is_the_rectangle_and_radius_is_area_over_perimeter() {
    law(1, [(0.5, 20.0), (0.05, 5.0)], |[b, y]| {
        let rect = Section::Rectangular { width: b };
        let trap = Section::Trapezoidal {
            bottom_width: b,
            side_slope: 0.0,
        };
        close(
            "area",
            flow_area(trap, y).unwrap(),
            flow_area(rect, y).unwrap(),
            1e-14,
        );
        close(
            "area of a rectangle",
            flow_area(rect, y).unwrap(),
            b * y,
            1e-14,
        );
        let r = flow_area(rect, y).unwrap() / wetted_perimeter(rect, y).unwrap();
        close("radius", hydraulic_radius(rect, y).unwrap(), r, 1e-13);
    });
}

#[test]
fn critical_depth_has_froude_number_one() {
    law(2, [(0.5, 20.0), (0.1, 50.0)], |[b, q]| {
        let s = Section::Rectangular { width: b };
        let yc = critical_depth(s, q, G).unwrap();
        close("froude", froude_number(s, yc, q, G).unwrap(), 1.0, 1e-8);
        close("depth", yc, (q * q / (b * b * G)).cbrt(), 1e-8);
    });
}

#[test]
fn normal_depth_is_the_inverse_of_manning_discharge() {
    law(
        3,
        [(0.5, 20.0), (0.1, 4.0), (0.01, 0.05), (1.0e-4, 1.0e-2)],
        |[b, y, n, i]| {
            let s = Section::Trapezoidal {
                bottom_width: b,
                side_slope: 1.5,
            };
            let q = manning_discharge(s, y, n, i, 1.0).unwrap();
            close("depth", normal_depth(s, q, n, i, 1.0).unwrap(), y, 1e-8);
        },
    );
}

#[test]
fn manning_discharge_scales_with_the_root_of_the_slope() {
    law(
        4,
        [(0.5, 20.0), (0.1, 4.0), (0.01, 0.05), (1.0e-4, 1.0e-2)],
        |[b, y, n, i]| {
            let s = Section::Rectangular { width: b };
            let q1 = manning_discharge(s, y, n, i, 1.0).unwrap();
            let q4 = manning_discharge(s, y, n, 4.0 * i, 1.0).unwrap();
            close("scale", q4, 2.0 * q1, 1e-13);
        },
    );
}

#[test]
fn alternate_depth_is_an_involution_with_equal_energy() {
    law(5, [(0.5, 20.0), (0.1, 30.0), (0.05, 0.9)], |[b, q, f]| {
        let s = Section::Rectangular { width: b };
        let yc = critical_depth(s, q, G).unwrap();
        let y = yc * f;
        let alt = alternate_depth(s, y, q, G).unwrap();
        assert!(
            alt > yc,
            "the alternate depth is on the other side of critical depth"
        );
        close(
            "energy",
            specific_energy(s, alt, q, G).unwrap(),
            specific_energy(s, y, q, G).unwrap(),
            1e-8,
        );
        close("back", alternate_depth(s, alt, q, G).unwrap(), y, 1e-7);
    });
}

#[test]
fn sequent_depth_follows_the_belanger_equation_in_a_rectangle() {
    law(6, [(0.5, 20.0), (0.1, 30.0), (0.05, 0.9)], |[b, q, f]| {
        let s = Section::Rectangular { width: b };
        let y1 = critical_depth(s, q, G).unwrap() * f;
        let fr = froude_number(s, y1, q, G).unwrap();
        let want = y1 * 0.5 * ((1.0 + 8.0 * fr * fr).sqrt() - 1.0);
        close("sequent", sequent_depth(s, y1, q, G).unwrap(), want, 1e-8);
        assert!(jump_head_loss(s, y1, q, G).unwrap() >= 0.0);
    });
}

#[test]
fn friction_slope_at_normal_depth_is_the_bed_slope() {
    law(
        7,
        [(0.5, 20.0), (0.1, 4.0), (0.01, 0.05), (1.0e-4, 1.0e-2)],
        |[b, y, n, i]| {
            let s = Section::Rectangular { width: b };
            let q = manning_discharge(s, y, n, i, 1.0).unwrap();
            close("slope", friction_slope(s, y, q, n, 1.0).unwrap(), i, 1e-12);
            assert!(gvf_slope(s, y, q, n, i, 1.0, G).unwrap().abs() < 1e-9);
        },
    );
}

#[test]
fn standard_step_keeps_the_normal_depth() {
    law(
        8,
        [
            (0.5, 20.0),
            (0.2, 4.0),
            (0.01, 0.05),
            (1.0e-4, 1.0e-2),
            (1.0, 100.0),
        ],
        |[b, y, n, i, dx]| {
            let s = Section::Rectangular { width: b };
            let q = manning_discharge(s, y, n, i, 1.0).unwrap();
            if froude_number(s, y, q, G).unwrap() >= 0.95 {
                return; // the step needs a positive distance, which means subcritical flow
            }
            close(
                "depth",
                standard_step_depth(s, q, n, i, 1.0, G, y, dx).unwrap(),
                y,
                1e-6,
            );
        },
    );
}

#[test]
fn weir_head_is_the_inverse_of_weir_discharge_and_discharge_scales_with_width() {
    law(
        9,
        [(0.5, 20.0), (0.02, 2.0), (0.5, 0.7), (0.0, 1.0)],
        |[w, h, cd, z]| {
            let q = rectangular_weir_discharge(w, h, cd, G).unwrap();
            close(
                "rectangular",
                rectangular_weir_head(w, q, cd, G).unwrap(),
                h,
                1e-8,
            );
            close(
                "scale",
                rectangular_weir_discharge(2.0 * w, h, cd, G).unwrap(),
                2.0 * q,
                1e-13,
            );
            let t = trapezoidal_weir_discharge(w, z, h, cd, G).unwrap();
            close(
                "trapezoidal",
                trapezoidal_weir_head(w, z, t, cd, G).unwrap(),
                h,
                1e-8,
            );
            let v = v_notch_weir_discharge(1.5, h, cd, G).unwrap();
            close(
                "v notch",
                v_notch_weir_head(1.5, v, cd, G).unwrap(),
                h,
                1e-8,
            );
            close(
                "broad crested",
                broad_crested_weir_discharge(w, h, cd, G).unwrap() / w,
                broad_crested_weir_discharge(1.0, h, cd, G).unwrap(),
                1e-13,
            );
        },
    );
}

#[test]
fn culvert_full_flow_discharge_is_the_inverse_of_the_loss() {
    law(
        10,
        [
            (0.3, 3.0),
            (5.0, 60.0),
            (0.011, 0.03),
            (0.0, 1.0),
            (0.1, 5.0),
        ],
        |[d, l, n, ke, q]| {
            let c = Culvert {
                barrel: Barrel::Circular { diameter: d },
                length: l,
                n,
                entrance_loss: ke,
            };
            let loss = culvert_full_flow_loss(c, q, 1.0, G).unwrap();
            close(
                "discharge",
                culvert_full_flow_discharge(c, loss, 1.0, G).unwrap(),
                q,
                1e-9,
            );
        },
    );
}

#[test]
fn shields_parameter_is_the_inverse_of_the_critical_shear_stress() {
    law(
        11,
        [(0.0, 1.0), (2000.0, 3000.0), (0.0005, 0.02), (0.03, 0.06)],
        |[_, rs, d, th]| {
            let t = sediment::critical_shear_stress(th, rs, 1000.0, d, G).unwrap();
            close(
                "shields",
                sediment::shields_parameter(t, rs, 1000.0, d, G).unwrap(),
                th,
                1e-12,
            );
        },
    );
}

#[test]
fn parabola_and_compound_sections_agree_with_closed_forms() {
    law(12, [(0.5, 10.0), (0.1, 3.0), (0.0, 2.0)], |[c, y, z]| {
        let a = shapes::parabola_area(c, y).unwrap();
        let t = shapes::parabola_top_width(c, y).unwrap();
        close("area to top width", a, 2.0 / 3.0 * t * y, 1e-12);
        let comp = shapes::Compound {
            bottom_width: c,
            side_slope: z,
            bank_height: 3.5,
            left_width: 4.0,
            right_width: 5.0,
        };
        let trap = Section::Trapezoidal {
            bottom_width: c,
            side_slope: z,
        };
        close(
            "below the bank",
            shapes::compound_flow_area(&comp, y).unwrap(),
            flow_area(trap, y).unwrap(),
            1e-12,
        );
    });
}
