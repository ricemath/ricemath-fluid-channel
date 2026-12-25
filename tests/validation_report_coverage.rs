//! Each function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason. A name in both gives an error.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// Documented functions that are not in the report, each with the reason.
const NOT_IN_REPORT: [(&str, &str); 14] = [
    (
        "parabola_area",
        "reference rows in tests/data/shapes.tsv; no report entry yet",
    ),
    (
        "parabola_wetted_perimeter",
        "reference rows in tests/data/shapes.tsv; no report entry yet",
    ),
    (
        "parabola_top_width",
        "reference rows in tests/data/shapes.tsv; no report entry yet",
    ),
    (
        "parabola_hydraulic_radius",
        "reference rows in tests/data/shapes.tsv; no report entry yet",
    ),
    (
        "compound_flow_area",
        "reference rows in tests/data/shapes.tsv; no report entry yet",
    ),
    (
        "compound_wetted_perimeter",
        "reference rows in tests/data/shapes.tsv; no report entry yet",
    ),
    (
        "compound_top_width",
        "reference rows in tests/data/shapes.tsv; no report entry yet",
    ),
    (
        "compound_hydraulic_radius",
        "reference rows in tests/data/shapes.tsv; no report entry yet",
    ),
    (
        "compound_conveyance_dcm",
        "reference rows in tests/data/shapes.tsv; no report entry yet",
    ),
    (
        "compound_conveyance_scm",
        "reference rows in tests/data/shapes.tsv; no report entry yet",
    ),
    (
        "shields_parameter",
        "reference rows in tests/data/sediment.tsv; no report entry yet",
    ),
    (
        "critical_shear_stress",
        "reference rows in tests/data/sediment.tsv; no report entry yet",
    ),
    (
        "bedload_mpm",
        "reference rows in tests/data/sediment.tsv; no report entry yet",
    ),
    (
        "bedload_eb",
        "reference rows in tests/data/sediment.tsv; no report entry yet",
    ),
];

fn read(path: &str) -> String {
    let p: PathBuf = [env!("CARGO_MANIFEST_DIR"), path].iter().collect();
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// Function names of the headings before the section "Number methods".
fn documented() -> BTreeSet<String> {
    let text = read("docs/pages/functions.md");
    let mut names = BTreeSet::new();
    for line in text.lines() {
        if line == "## Number methods" {
            break;
        }
        if let Some(rest) = line.strip_prefix("### ") {
            if rest.chars().all(|c| {
                c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == ',' || c == ' '
            }) && rest.contains('_')
            {
                names.extend(rest.split(',').map(|n| n.trim().to_string()));
            }
        }
    }
    names
}

fn in_report() -> BTreeSet<String> {
    read("docs/validation-report.json")
        .split("\"name\":\"")
        .skip(1)
        .filter_map(|t| t.split('"').next())
        .map(str::to_string)
        .collect()
}

#[test]
fn every_documented_function_is_in_the_report_or_listed_with_a_reason() {
    let (docs, report) = (documented(), in_report());
    assert!(
        docs.len() >= 40,
        "too few documented functions: {}",
        docs.len()
    );
    let listed: BTreeSet<String> = NOT_IN_REPORT
        .iter()
        .map(|(n, _)| (*n).to_string())
        .collect();
    for name in &docs {
        assert!(
            report.contains(name) || listed.contains(name),
            "{name}: not in the report and not in NOT_IN_REPORT"
        );
    }
    for (name, reason) in NOT_IN_REPORT {
        assert!(!reason.is_empty(), "{name}: empty reason");
        assert!(
            docs.contains(name),
            "{name}: in NOT_IN_REPORT but not documented"
        );
        assert!(
            !report.contains(name),
            "{name}: in NOT_IN_REPORT and in the report"
        );
    }
}

#[test]
fn new_functions_are_in_the_report_for_both_types() {
    let text = read("docs/validation-report.json");
    for name in [
        "culvert_full_flow_discharge",
        "culvert_outlet_control_discharge",
        "energy_discharge",
        "max_discharge_at_energy",
        "minimum_specific_energy",
        "profile_class",
        "standard_step_profile",
        "chezy_coefficient",
        "manning_roughness",
        "mean_boundary_shear_stress",
        "trapezoidal_weir_discharge",
        "trapezoidal_weir_head",
        "v_notch_weir_head",
    ] {
        for kind in ["f64", "f32"] {
            assert!(
                text.contains(&format!("{{\"name\":\"{name}\",\"type\":\"{kind}\"")),
                "{name} {kind}"
            );
        }
    }
}

#[test]
fn readmes_give_no_wrong_function_count() {
    for p in [
        "README.md",
        "csharp/README.md",
        "java/README.md",
        "python/README.md",
    ] {
        let text = read(p);
        assert!(!text.contains("27 functions"), "{p}: old count");
        assert!(!text.contains("2,342"), "{p}: old row count");
    }
}
