//! SVERIF-2: replay of the fresh points of `tests/sverif/generated/fresh_points.tsv`
//! (made by `tools/sverif/fresh_points.py`, not in `tests/fixtures/`) in f64 and f32.
//!
//! Route O bound: `|y - o| <= k * eps * scale` (the column `k` is 16, or 64 for a solver
//! result). Route X (column `x`, numpy or scipy): `|y - x| <= bound + |x - o|`.

mod common;

use std::fs;

use common::{eps, num, opt, within};
use ricemath_fluid_channel::{
    Barrel, Culvert, Error, Float, alternate_depth, broad_crested_weir_discharge, centroid_depth,
    chezy_discharge, chezy_normal_depth, critical_depth, critical_slope, culvert_full_flow_loss,
    culvert_outlet_control_headwater, direct_step_length, flow_area, friction_slope, froude_number,
    gvf_slope, hydraulic_radius, jump_head_loss, manning_discharge, normal_depth,
    rectangular_weir_discharge, rectangular_weir_head, sequent_depth, specific_energy,
    specific_force, standard_step_depth, top_width, v_notch_weir_discharge, wetted_perimeter,
};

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

/// Calls a function named by the generated table.
fn call<T: Float>(name: &str, v: &str, a: &[T]) -> Option<Result<T, Error>> {
    let s = || common::section::<T>(v.split('@').next().unwrap_or(v));
    Some(match name {
        "flow_area" => flow_area(s(), a[0]),
        "wetted_perimeter" => wetted_perimeter(s(), a[0]),
        "top_width" => top_width(s(), a[0]),
        "hydraulic_radius" => hydraulic_radius(s(), a[0]),
        "centroid_depth" => centroid_depth(s(), a[0]),
        "froude_number" => froude_number(s(), a[0], a[1], a[2]),
        "critical_depth" => critical_depth(s(), a[0], a[1]),
        "manning_discharge" => manning_discharge(s(), a[0], a[1], a[2], a[3]),
        "chezy_discharge" => chezy_discharge(s(), a[0], a[1], a[2]),
        "critical_slope" => critical_slope(s(), a[0], a[1], a[2], a[3]),
        "normal_depth" => normal_depth(s(), a[0], a[1], a[2], a[3]),
        "chezy_normal_depth" => chezy_normal_depth(s(), a[0], a[1], a[2]),
        "specific_energy" => specific_energy(s(), a[0], a[1], a[2]),
        "alternate_depth" => alternate_depth(s(), a[0], a[1], a[2]),
        "specific_force" => specific_force(s(), a[0], a[1], a[2]),
        "sequent_depth" => sequent_depth(s(), a[0], a[1], a[2]),
        "jump_head_loss" => jump_head_loss(s(), a[0], a[1], a[2]),
        "friction_slope" => friction_slope(s(), a[0], a[1], a[2], a[3]),
        "gvf_slope" => gvf_slope(s(), a[0], a[1], a[2], a[3], a[4], a[5]),
        "direct_step_length" => direct_step_length(
            s(),
            a[0],
            a[1],
            a[2],
            a[3],
            a[4],
            [a[5], a[6]],
            common::steps(v),
        ),
        "standard_step_depth" => standard_step_depth(s(), a[0], a[1], a[2], a[3], a[4], a[5], a[6]),
        "rectangular_weir_discharge" => rectangular_weir_discharge(a[0], a[1], a[2], a[3]),
        "v_notch_weir_discharge" => v_notch_weir_discharge(a[0], a[1], a[2], a[3]),
        "broad_crested_weir_discharge" => broad_crested_weir_discharge(a[0], a[1], a[2], a[3]),
        "rectangular_weir_head" => rectangular_weir_head(a[0], a[1], a[2], a[3]),
        "culvert_full_flow_loss" => culvert_full_flow_loss(culvert(v, a), a[0], a[4], a[5]),
        "culvert_outlet_control_headwater" => {
            culvert_outlet_control_headwater(culvert(v, a), a[0], a[4], a[5], a[6], a[7])
        }
        _ => return later(name, v, a),
    })
}

fn later<T: Float>(name: &str, v: &str, a: &[T]) -> Option<Result<T, Error>> {
    let s = || common::section::<T>(v);
    Some(match name {
        "minimum_specific_energy" => {
            ricemath_fluid_channel::energy::minimum_specific_energy(s(), a[0], a[1])
        }
        "energy_discharge" => {
            ricemath_fluid_channel::energy::energy_discharge(s(), a[0], a[1], a[2])
        }
        "max_discharge_at_energy" => {
            ricemath_fluid_channel::energy::max_discharge_at_energy(s(), a[0], a[1])
        }
        "manning_roughness" => {
            ricemath_fluid_channel::uniform::manning_roughness(s(), a[0], a[1], a[2], a[3])
        }
        "chezy_coefficient" => {
            ricemath_fluid_channel::uniform::chezy_coefficient(s(), a[0], a[1], a[2])
        }
        "mean_boundary_shear_stress" => {
            ricemath_fluid_channel::uniform::mean_boundary_shear_stress(s(), a[0], a[1], a[2], a[3])
        }
        "culvert_full_flow_discharge" => {
            ricemath_fluid_channel::culvert::culvert_full_flow_discharge(
                culvert(v, a),
                a[0],
                a[4],
                a[5],
            )
        }
        "culvert_outlet_control_discharge" => {
            ricemath_fluid_channel::culvert::culvert_outlet_control_discharge(
                culvert(v, a),
                a[0],
                a[4],
                a[5],
                a[6],
                a[7],
            )
        }
        "trapezoidal_weir_discharge" => {
            ricemath_fluid_channel::weir::trapezoidal_weir_discharge(a[0], a[1], a[2], a[3], a[4])
        }
        "trapezoidal_weir_head" => {
            ricemath_fluid_channel::weir::trapezoidal_weir_head(a[0], a[1], a[2], a[3], a[4])
        }
        "v_notch_weir_head" => {
            ricemath_fluid_channel::weir::v_notch_weir_head(a[0], a[1], a[2], a[3])
        }
        "profile_class" => {
            ricemath_fluid_channel::gvf::profile_class(s(), a[0], a[1], a[2], a[3], a[4], a[5])
                .map(|p| T::from_f64(f64::from(p as u8 + 1)))
        }
        "standard_step_profile" => {
            let reach = ricemath_fluid_channel::step::Reach {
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
            ricemath_fluid_channel::step::standard_step_profile(s(), reach, a[5], &xs, &mut ys)
                .map(|()| *ys.last().unwrap())
        }
        _ => return None,
    })
}

/// Replays the file in the type `T`; returns the number of rows checked.
fn replay_fresh<T: Float>() -> usize {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    let col = |c: &str| table.col(c);
    let (cf, cv, co, cs, ck, cx) = (
        col("function"),
        col("variant"),
        col("o"),
        col("scale"),
        col("k"),
        col("x"),
    );
    let (mut rows, mut failures) = (0, Vec::new());
    for r in &table.rows {
        let a = common::args::<T>(&table, r);
        let Some(got) = call::<T>(&r[cf], &r[cv], &a) else {
            panic!("unknown function {}", r[cf]);
        };
        rows += 1;
        let (o, bound) = (num(&r[co]), num(&r[ck]) * eps::<T>() * num(&r[cs]));
        match got {
            Ok(y) => {
                let y = y.to_f64();
                let mut bad = !within((y - o).abs(), bound);
                if let Some(x) = opt(&r[cx]) {
                    bad |= !within((y - x).abs(), bound + (x - o).abs());
                }
                if bad {
                    failures.push(format!(
                        "{} {} {a:?}: got {y:e}, oracle {o:e}",
                        r[cf], r[cv]
                    ));
                }
            }
            Err(e) => failures.push(format!("{} {} {a:?}: error {e:?}", r[cf], r[cv])),
        }
    }
    common::finish("fresh_points.tsv", &failures);
    rows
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
