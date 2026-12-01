//! Checks of the fixture files themselves: both files hold every function of the plan, the
//! tolerance factors have their floor, and the hard cases of `PLAN.md` have rows.

mod common;

use common::{Table, num, opt};
use ricemath_fluid_channel::Float;

const PLAN: [&str; 27] = [
    "alternate_depth",
    "broad_crested_weir_discharge",
    "centroid_depth",
    "chezy_discharge",
    "chezy_normal_depth",
    "critical_depth",
    "critical_slope",
    "culvert_full_flow_loss",
    "culvert_outlet_control_headwater",
    "direct_step_length",
    "flow_area",
    "friction_slope",
    "froude_number",
    "gvf_slope",
    "hydraulic_radius",
    "jump_head_loss",
    "manning_discharge",
    "normal_depth",
    "rectangular_weir_discharge",
    "rectangular_weir_head",
    "sequent_depth",
    "specific_energy",
    "specific_force",
    "standard_step_depth",
    "top_width",
    "v_notch_weir_discharge",
    "wetted_perimeter",
];

fn names<T: Float>() -> Vec<String> {
    let t = Table::read::<T>();
    let c = t.col("function");
    let mut v: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn both_files_hold_the_plan() {
    let plan: Vec<String> = PLAN.iter().map(|s| (*s).to_string()).collect();
    assert_eq!(names::<f64>(), plan, "values.tsv");
    assert_eq!(names::<f32>(), plan, "values_f32.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for t in [Table::read::<f64>(), Table::read::<f32>()] {
        let (e, o, s, k) = (t.col("error"), t.col("o"), t.col("scale"), t.col("k"));
        for r in &t.rows {
            if r[e] == "-" {
                assert!(num(&r[k]) >= 16.0, "{}: {r:?}", t.name);
                assert!(num(&r[s]) >= num(&r[o]).abs(), "{}: {r:?}", t.name);
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{}: {r:?}", t.name);
                assert!(
                    r[e] == "NoValue"
                        || r[e].starts_with("InvalidInput:")
                        || r[e].starts_with("OutOfRange:"),
                    "{}: {r:?}",
                    t.name
                );
            }
        }
    }
}

/// True when the file has a row of `function` with `variant`, the arguments `a1` and `a2`
/// (relative match 1e-6; `None` matches any) and a value (`error` `None`) or that error text.
fn has(t: &Table, function: &str, variant: &str, a: [Option<f64>; 2], error: Option<&str>) -> bool {
    let (f, v, e) = (t.col("function"), t.col("variant"), t.col("error"));
    let cols = [t.col("a1"), t.col("a2")];
    t.rows.iter().any(|r| {
        r[f] == function
            && r[v] == variant
            && cols.iter().zip(a).all(|(&c, want)| {
                want.is_none_or(|w| opt(&r[c]).is_some_and(|z| (z - w).abs() <= 1e-6 * w.abs()))
            })
            && error.map_or(r[e] == "-", |want| r[e] == want)
    })
}

/// The hard cases of `PLAN.md` have rows in both files: a circle at 1e-12 of its diameter (the
/// textbook segment forms cancel), a full circle, a large discharge (`Q^2` overflows in f32), a
/// discharge above the largest one of a circle, a weak jump (the Belanger form cancels), a
/// standard step against the flow, and a depth above the diameter.
#[test]
fn the_hard_cases_have_rows() {
    let t64 = Table::read::<f64>();
    let t32 = Table::read::<f32>();
    for t in [&t64, &t32] {
        for function in ["flow_area", "centroid_depth", "wetted_perimeter"] {
            assert!(has(t, function, "circ/1.2", [Some(1.2e-12), None], None));
        }
        assert!(has(t, "top_width", "circ/1.2", [Some(1.2), None], None));
        let depth_error = Some("InvalidInput:depth");
        assert!(has(
            t,
            "flow_area",
            "circ/1.2",
            [Some(1.8), None],
            depth_error
        ));
        assert!(has(
            t,
            "specific_energy",
            "rect/3",
            [Some(1.0), Some(5e19)],
            None
        ));
        assert!(has(
            t,
            "normal_depth",
            "circ/1.2",
            [Some(10.0), None],
            Some("NoValue")
        ));
        assert!(has(
            t,
            "sequent_depth",
            "rect/3",
            [Some(2.0), Some(1e-3)],
            None
        ));
        let against = t.rows.iter().any(|r| {
            r[t.col("function")] == "standard_step_depth" && r[t.col("error")] == "OutOfRange:dx"
        });
        assert!(against, "{}", t.name);
    }
    assert!(has(
        &t32,
        "specific_energy",
        "rect/3",
        [Some(1e-4), Some(5e19)],
        Some("NoValue")
    ));
    assert!(has(
        &t64,
        "specific_energy",
        "rect/3",
        [Some(1e-4), Some(5e19)],
        None
    ));
}
