//! Coverage: each plain C function in the header has an Excel XLL UDF, or an exception with a reason.
//! Copyright (c) 2026 Kevin J. Rice

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

// Names with no XLL UDF, each with its reason. Helpers are not hydraulic functions.
const EXCEPTIONS: &[(&str, &str)] = &[
    ("error_kind", "error code helper, not a hydraulic function"),
    (
        "error_kind_name",
        "error name helper, not a hydraulic function",
    ),
    (
        "version",
        "library version helper, not a hydraulic function",
    ),
];

fn plain_header_names(header: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let marker = "rm_fluidchannel_";
    let mut rest = header;
    while let Some(pos) = rest.find(marker) {
        rest = &rest[pos + marker.len()..];
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
            .collect();
        let after = &rest[name.len()..];
        if after.starts_with('(') && !name.is_empty() {
            let plain =
                !(name.ends_with("_f32") || name.ends_with("_u") || name.ends_with("_propagate"));
            // The number forms of this language come with their own task.
            let new_form = ["_ratio", "_i64"].iter().any(|suffix| {
                name.strip_suffix(suffix)
                    .is_some_and(|base| header.contains(&format!("rm_fluidchannel_{base}(")))
            });
            if plain && !new_form {
                names.insert(name);
            }
        }
    }
    names
}

fn udf_names(root: &Path) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(root.join("excel-xll/src")).expect("excel-xll/src") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "h") {
            let text = fs::read_to_string(&path).expect("read list");
            for line in text.lines() {
                for prefix in ["UDF(", "UUDF(", "CUDF("] {
                    if let Some(rest) = line.trim_start().strip_prefix(prefix) {
                        let name: String = rest
                            .chars()
                            .take_while(|c| {
                                c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_'
                            })
                            .collect();
                        if !name.is_empty() {
                            names.insert(name);
                        }
                    }
                }
            }
        }
    }
    names
}

#[test]
fn every_header_function_has_an_excel_udf_or_a_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let header = fs::read_to_string(root.join("capi/include/ricemath_fluidchannel.h"))
        .expect("header")
        + &fs::read_to_string(root.join("capi/include/ricemath_fluidchannel_expansion.h"))
            .expect("expansion header");
    let udfs = udf_names(root);
    let mut missing = Vec::new();
    for name in plain_header_names(&header) {
        if !udfs.contains(&name) && !EXCEPTIONS.iter().any(|(n, _)| *n == name) {
            missing.push(name);
        }
    }
    assert!(missing.is_empty(), "excel-xll has no UDF for: {missing:?}");
}

#[test]
fn the_named_functions_are_in_the_excel_lists() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let udfs = udf_names(root);
    assert!(udfs.contains("standard_step_profile"));
    assert!(udfs.contains("minimum_specific_energy"));
}
