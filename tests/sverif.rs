//! Replay independent SVERIF O/X points and probe input errors in both float types.
mod common;
use common::{eps, num, opt, within};
use ricemath_fluid_channel::{Barrel, Culvert, Error, Float};
use ricemath_fluid_channel::{
    critical as c, culvert as u, energy as e, gvf as g, jump as j, normal as n, section as z,
    step as t, uniform as f, weir as w,
};
use std::fs;
fn culvert<T: Float>(v: &str, a: &[T]) -> Culvert<T> {
    let mut parts = v.split('/');
    let kind = parts.next().unwrap_or("");
    let d: Vec<T> = parts.map(|p| T::from_f64(num(p))).collect();
    let barrel = match (kind, d.as_slice()) {
        ("circ", &[diameter]) => Barrel::Circular { diameter },
        ("box", &[span, rise]) => Barrel::Box { span, rise },
        _ => panic!("not a barrel: {v}"),
    };
    Culvert {
        barrel,
        length: a[1],
        n: a[2],
        entrance_loss: a[3],
    }
}
/// Dispatch the generated function inventory without duplicating numerical formulas.
fn call<T: Float>(name: &str, v: &str, a: &[T]) -> Option<Result<T, Error>> {
    let s = || common::section::<T>(v);
    let b = || culvert(v, a);
    macro_rules! calls {
        ($m:ident, $prefix:tt; $ix:tt; $($f:ident),+) => {
            $(calls!(@one $m, $prefix, $f, $ix);)+
        };
        (@one $m:ident, [$($p:expr),*], $f:ident, [$($i:literal),+]) => {
            if name == stringify!($f) { return Some($m::$f($($p,)* $(a[$i]),+)); }
        };
    }
    calls!(z, [s()]; [0]; flow_area, wetted_perimeter, top_width, hydraulic_radius, centroid_depth);
    calls!(c, [s()]; [0, 1, 2]; froude_number);
    calls!(c, [s()]; [0, 1]; critical_depth);
    calls!(f, [s()]; [0, 1, 2, 3]; manning_discharge, critical_slope, manning_roughness, mean_boundary_shear_stress);
    calls!(f, [s()]; [0, 1, 2]; chezy_discharge, chezy_coefficient);
    calls!(n, [s()]; [0, 1, 2, 3]; normal_depth);
    calls!(n, [s()]; [0, 1, 2]; chezy_normal_depth);
    calls!(e, [s()]; [0, 1, 2]; specific_energy, alternate_depth, energy_discharge);
    calls!(e, [s()]; [0, 1]; minimum_specific_energy, max_discharge_at_energy);
    calls!(j, [s()]; [0, 1, 2]; specific_force, sequent_depth, jump_head_loss);
    calls!(g, [s()]; [0, 1, 2, 3]; friction_slope);
    calls!(g, [s()]; [0, 1, 2, 3, 4, 5]; gvf_slope);
    calls!(t, [s()]; [0, 1, 2, 3, 4, 5, 6]; standard_step_depth);
    calls!(w, []; [0, 1, 2, 3]; rectangular_weir_discharge, v_notch_weir_discharge, broad_crested_weir_discharge, rectangular_weir_head, v_notch_weir_head);
    calls!(w, []; [0, 1, 2, 3, 4]; trapezoidal_weir_discharge, trapezoidal_weir_head);
    calls!(u, [b()]; [0, 4, 5]; culvert_full_flow_loss, culvert_full_flow_discharge);
    calls!(u, [b()]; [0, 4, 5, 6, 7]; culvert_outlet_control_headwater, culvert_outlet_control_discharge);
    Some(match name {
        "direct_step_length" => {
            let depths = [a[5], a[6]];
            g::direct_step_length(s(), a[0], a[1], a[2], a[3], a[4], depths, common::steps(v))
        }
        "profile_class" => g::profile_class(s(), a[0], a[1], a[2], a[3], a[4], a[5])
            .map(|p| T::from_f64(f64::from(p as u8 + 1))),
        "standard_step_profile" => {
            let (discharge, n, slope, k, g) = (a[0], a[1], a[2], a[3], a[4]);
            let reach = t::Reach {
                discharge,
                n,
                slope,
                k,
                g,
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
        let a = common::args::<T>(&table, r);
        let y = call(get("function"), get("variant"), &a)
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
                    let a = common::args::<f32>(&fresh, r);
                    let b = common::args::<f64>(&fresh, r);
                    assert_ne!(a, common::args::<f32>(&old, prior));
                    assert_ne!(b, common::args::<f64>(&old, prior));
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
        let slots = args.len() - usize::from(name == "standard_step_profile");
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
