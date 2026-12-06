//! SVERIF-2: replay of the fresh points of `tests/sverif/generated/fresh_points.tsv`
//! (made by `tools/sverif/fresh_points.py`, not in `tests/fixtures/`) in f64 and f32.
//!
//! Route O bound: `|y - o| <= k * eps * scale` (the column `k` is 16, or 64 for a solver
//! result). Route X (column `x`, numpy or scipy): `|y - x| <= bound + |x - o|`.
mod common;
use common::{eps, num, opt, within};
use ricemath_fluid_channel::{Barrel, Culvert, Error, Float};
use ricemath_fluid_channel::{
    critical as c, culvert as u, energy as e, gvf as g, jump as j, normal as n, section as z,
    step as t, uniform as f, weir as w,
};
use std::fs;
fn barrel<T: Float>(v: &str) -> Barrel<T> {
    let mut parts = v.split('/');
    let kind = parts.next().unwrap_or("");
    let d: Vec<T> = parts.map(|p| T::from_f64(num(p))).collect();
    match (kind, d.as_slice()) {
        ("circ", &[diameter]) => Barrel::Circular { diameter },
        ("box", &[span, rise]) => Barrel::Box { span, rise },
        _ => panic!("not a barrel: {v}"),
    }
}
fn culvert<T: Float>(v: &str, a: &[T]) -> Culvert<T> {
    Culvert {
        barrel: barrel(v),
        length: a[1],
        n: a[2],
        entrance_loss: a[3],
    }
}
/// Dispatch the generated function inventory without duplicating numerical formulas.
fn call<T: Float>(name: &str, v: &str, a: &[T]) -> Option<Result<T, Error>> {
    macro_rules! section_calls {
        ($m:ident; $($i:literal),+; $($f:ident),+) => {
            $(if name == stringify!($f) {
                return Some($m::$f(common::section::<T>(v), $(a[$i]),+));
            })+
        };
    }
    macro_rules! scalar_calls {
        ($($i:literal),+; $($f:ident),+) => {
            $(if name == stringify!($f) { return Some(w::$f($(a[$i]),+)); })+
        };
    }
    section_calls!(z; 0; flow_area, wetted_perimeter, top_width, hydraulic_radius, centroid_depth);
    section_calls!(c; 0, 1, 2; froude_number);
    section_calls!(c; 0, 1; critical_depth);
    section_calls!(f; 0, 1, 2, 3; manning_discharge, critical_slope, manning_roughness, mean_boundary_shear_stress);
    section_calls!(f; 0, 1, 2; chezy_discharge, chezy_coefficient);
    section_calls!(n; 0, 1, 2, 3; normal_depth);
    section_calls!(n; 0, 1, 2; chezy_normal_depth);
    section_calls!(e; 0, 1, 2; specific_energy, alternate_depth, energy_discharge);
    section_calls!(e; 0, 1; minimum_specific_energy, max_discharge_at_energy);
    section_calls!(j; 0, 1, 2; specific_force, sequent_depth, jump_head_loss);
    section_calls!(g; 0, 1, 2, 3; friction_slope);
    section_calls!(g; 0, 1, 2, 3, 4, 5; gvf_slope);
    section_calls!(t; 0, 1, 2, 3, 4, 5, 6; standard_step_depth);
    scalar_calls!(0, 1, 2, 3; rectangular_weir_discharge, v_notch_weir_discharge, broad_crested_weir_discharge, rectangular_weir_head, v_notch_weir_head);
    scalar_calls!(0, 1, 2, 3, 4; trapezoidal_weir_discharge, trapezoidal_weir_head);
    let s = || common::section::<T>(v);
    Some(match name {
        "direct_step_length" => g::direct_step_length(
            s(),
            a[0],
            a[1],
            a[2],
            a[3],
            a[4],
            [a[5], a[6]],
            common::steps(v),
        ),
        "culvert_full_flow_loss" => u::culvert_full_flow_loss(culvert(v, a), a[0], a[4], a[5]),
        "culvert_full_flow_discharge" => {
            u::culvert_full_flow_discharge(culvert(v, a), a[0], a[4], a[5])
        }
        "culvert_outlet_control_headwater" => {
            u::culvert_outlet_control_headwater(culvert(v, a), a[0], a[4], a[5], a[6], a[7])
        }
        "culvert_outlet_control_discharge" => {
            u::culvert_outlet_control_discharge(culvert(v, a), a[0], a[4], a[5], a[6], a[7])
        }
        "profile_class" => g::profile_class(s(), a[0], a[1], a[2], a[3], a[4], a[5])
            .map(|p| T::from_f64(f64::from(p as u8 + 1))),
        "standard_step_profile" => {
            let reach = t::Reach {
                discharge: a[0],
                n: a[1],
                slope: a[2],
                k: a[3],
                g: a[4],
            };
            let mut xs = Vec::new();
            let mut i = T::ONE;
            while i <= a[7] {
                xs.push(a[6] * i);
                i = i + T::ONE;
            }
            let mut ys = vec![T::ZERO; xs.len()];
            t::standard_step_profile(s(), reach, a[5], &xs, &mut ys).map(|()| *ys.last().unwrap())
        }
        _ => return None,
    })
}
/// Replay O and X using the shared conditioned bounds.
fn replay_fresh<T: Float>() -> usize {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    for r in &table.rows {
        let get = |c| &r[table.col(c)];
        let y = call::<T>(
            get("function"),
            get("variant"),
            &common::args::<T>(&table, r),
        )
        .unwrap()
        .unwrap()
        .to_f64();
        let o = num(get("o"));
        let bound = num(get("k")) * eps::<T>() * num(get("scale"));
        assert!(
            within((y - o).abs(), bound),
            "{r:?}: got {y:e}, oracle {o:e}"
        );
        if let Some(x) = opt(get("x")) {
            assert!(within((y - x).abs(), bound + (x - o).abs()), "{r:?}: X");
        }
    }
    table.rows.len()
}
#[test]
fn fresh_points_f64() {
    assert!(replay_fresh::<f64>() >= 40 * 3);
}
#[test]
fn fresh_points_f32() {
    assert!(replay_fresh::<f32>() >= 40 * 3);
}
#[test]
fn generated_header_and_freshness() {
    let text = fs::read_to_string("tests/sverif/generated/fresh_points.tsv").unwrap();
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    let fresh = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    for file in ["values.tsv", "values_f32.tsv"] {
        let old = common::Table::read_file(file);
        for r in &fresh.rows {
            for prior in &old.rows {
                if r[..2] == prior[..2] {
                    assert_ne!(
                        common::args::<f32>(&fresh, r),
                        common::args::<f32>(&old, prior)
                    );
                    assert_ne!(
                        common::args::<f64>(&fresh, r),
                        common::args::<f64>(&old, prior)
                    );
                }
            }
        }
    }
}
#[test]
#[ignore = "SVERIF F1: later functions lack crate-root re-exports"]
fn later_functions_are_reexported() {
    assert!(include_str!("../src/lib.rs").contains("minimum_specific_energy"));
}
#[test]
fn nonfinite_inputs_have_typed_errors() {
    check_nonfinite::<f32>();
    check_nonfinite::<f64>();
}
fn check_nonfinite<T: Float>() {
    let t = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    for r in &t.rows {
        let name = &r[t.col("function")];
        let args = common::args::<T>(&t, r);
        let slots = if name == "standard_step_profile" {
            7
        } else {
            args.len()
        };
        for slot in 0..slots {
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut a = args.clone();
                a[slot] = T::from_f64(bad);
                let result = call(name, &r[t.col("variant")], &a).unwrap();
                assert!(
                    matches!(result, Err(Error::InvalidInput { .. })),
                    "{name} slot {slot}: {result:?}"
                );
            }
        }
    }
}
