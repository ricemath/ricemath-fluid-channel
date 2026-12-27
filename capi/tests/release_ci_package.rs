//! Offline contract: each job of `release-ci.yml` tests the unpacked crate package.
#![cfg(test)]

use std::fs;
use std::path::Path;

fn workflow() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(".github/workflows/release-ci.yml")).expect("release-ci.yml")
}

fn job(text: &str, name: &str) -> String {
    let mut found = false;
    let mut body = String::new();
    for line in text.lines() {
        let top = line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':');
        if top {
            found = line.trim() == format!("{name}:");
        }
        if found {
            body.push_str(line);
            body.push('\n');
        }
    }
    assert!(!body.is_empty(), "job {name} exists");
    body
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: package"
        );
        assert!(body.contains("tar -xzf"), "{name}: unpack");
        assert!(body.contains("unpacked"), "{name}: unpacked folder");
    }
    assert!(job(&text, "emulated").contains("cross test --release --target ${{ matrix.target }}"));
    assert!(job(&text, "native").contains("cargo test --release)"));
    assert!(job(&text, "musl").contains("cargo test --release)"));
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    let body = job(&workflow(), "native");
    assert!(
        body.contains(
            r#"if [ "$RUNNER_OS" = Windows ]; then pkg_dir="$(cygpath -u "$pkg_dir")"; fi"#
        )
    );
}

const JOBS: [&str; 3] = ["native", "musl", "emulated"];
const LOOP: &str = "for f in capi/tests/*.rs";

/// The file names of capi/tests/ without `.rs`, sorted.
fn capi_test_files() -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let entries = fs::read_dir(root.join("capi/tests")).expect("capi/tests");
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().to_str().map(str::to_owned))
        .filter_map(|name| name.strip_suffix(".rs").map(str::to_owned))
        .collect();
    names.sort();
    names
}

/// The value of an env key of the workflow, e.g. `  LIB_CAPI_EMULATED_SKIP: 'a b'`.
fn env_value(text: &str, key: &str) -> String {
    let prefix = format!("  {key}: '");
    text.lines()
        .find_map(|line| line.strip_prefix(&prefix))
        .and_then(|rest| rest.strip_suffix('\''))
        .unwrap_or_default()
        .to_owned()
}

/// True when the workflow lists `name` with a reason: `# exception <name>: <reason>`.
fn has_reason(text: &str, name: &str) -> bool {
    let marker = format!("# exception {name}:");
    text.lines().any(|line| {
        line.trim()
            .strip_prefix(&marker)
            .is_some_and(|reason| !reason.trim().is_empty())
    })
}

/// Test files that no job runs and that the workflow does not list with a reason.
fn uncovered(text: &str, files: &[String]) -> Vec<String> {
    let skip = env_value(text, "LIB_CAPI_EMULATED_SKIP");
    let skipped: Vec<&str> = skip.split_whitespace().collect();
    let every_job_loops = JOBS.iter().all(|name| job(text, name).contains(LOOP));
    let mut out = Vec::new();
    for file in files {
        let excepted = skipped.contains(&file.as_str()) && has_reason(text, file);
        let runs_everywhere = every_job_loops && !skipped.contains(&file.as_str());
        if !runs_everywhere && !excepted {
            out.push(file.clone());
        }
    }
    for name in &skipped {
        if !files.iter().any(|file| file == name) {
            out.push(format!("{name}: listed but no such file"));
        }
    }
    out
}

#[test]
fn every_capi_test_file_runs_in_a_job_or_is_excepted() {
    let files = capi_test_files();
    assert!(!files.is_empty(), "capi/tests has test files");
    assert_eq!(uncovered(&workflow(), &files), Vec::<String>::new());
}

#[test]
fn a_workflow_without_the_loop_leaves_test_files_uncovered() {
    // The workflow before the change ran one named file only: its shape must be rejected.
    let files = capi_test_files();
    let old = workflow().replace(LOOP, "cargo test --test mutants_1_fields");
    assert_ne!(uncovered(&old, &files), Vec::<String>::new());
}

#[test]
fn an_exception_without_a_reason_is_rejected() {
    let files = capi_test_files();
    let text = workflow();
    assert!(has_reason(&text, "measured_c"));
    let bare = text.replace("# exception measured_c:", "# note measured_c:");
    assert!(uncovered(&bare, &files).iter().any(|f| f == "measured_c"));
}
