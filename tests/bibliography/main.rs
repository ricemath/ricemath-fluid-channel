//! Tests of `tools/bibliography.py`: each failure of the check is proved on a small sample.

use std::path::Path;
use std::process::Command;

#[path = "../tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

/// Run the tool with one argument; return (success, standard output, standard error).
fn tool(argument: &str) -> (bool, String, String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("python3")
        .args(["-I", "tools/bibliography.py", argument])
        .current_dir(root)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The self-test prints `self-test <case>: ok` for each case.
fn case_passes(case: &str) {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("SKIP: tools/ is absent from this unpacked crate");
        return;
    }
    assert!(
        root.join("tools/bibliography.py").is_file(),
        "tools/ exists but tools/bibliography.py is missing"
    );
    let (success, stdout, stderr) = tool("--self-test");
    assert!(success, "{stdout}{stderr}");
    assert!(
        stdout.contains(&format!("self-test {case}: ok")),
        "case {case} is missing: {stdout}"
    );
}

#[test]
fn good_sample_passes() {
    case_passes("good");
}

#[test]
fn function_without_entry_fails_and_is_named() {
    case_passes("no entry");
}

#[test]
fn complete_function_in_gap_list_fails() {
    case_passes("complete in gap list");
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    case_passes("gap not in first-gaps");
}

#[test]
fn name_not_in_source_fails() {
    case_passes("name not in src");
}

#[test]
fn ref_with_no_work_fails() {
    case_passes("ref names no work");
}

#[test]
fn via_and_heading_and_locator_faults_fail() {
    case_passes("via missing");
    case_passes("heading missing");
    case_passes("direct without locator");
}

#[test]
fn written_file_that_differs_fails() {
    case_passes("file differs");
}

#[test]
fn repository_register_passes_the_check() {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("SKIP: tools/ is absent from this unpacked crate");
        return;
    }
    assert!(
        root.join("tools/bibliography.py").is_file(),
        "tools/ exists but tools/bibliography.py is missing"
    );
    let (success, stdout, stderr) = tool("--check");
    assert!(success, "{stdout}{stderr}");
}
