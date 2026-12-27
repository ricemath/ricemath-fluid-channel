//! Checks the "Test in Alpine" job of .github/workflows/release-ci.yml.
//! Its script sits between `sh -eu -c '` and the closing quote, so a single quote
//! inside the script ends the outer quote early and cargo gets an unquoted path.
//! The test takes the script text, requires that it has no single quote, and runs
//! each `--config` argument through sh to check that cargo receives a quoted value.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const JOB_HEADER: &str = "  - name: Test in Alpine\n";
const SCRIPT_OPEN: &str = "sh -eu -c '";
const SCRIPT_CLOSE: &str = "\n            '";

// The crates.io package does not ship .github/, so the unpacked package has no
// workflow file. The repository run of this test checks the workflow; there the
// file is always present and a missing file is an error.
fn workflow_text() -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(".github")
        .join("workflows")
        .join("release-ci.yml");
    if !path.exists() {
        eprintln!("skipped: {} is not in the package", path.display());
        return None;
    }
    Some(
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display())),
    )
}

// The text of the Alpine job's sh script, without the outer quotes.
fn alpine_script(workflow: &str) -> String {
    let job_start = workflow
        .find(JOB_HEADER)
        .expect("the workflow has a `Test in Alpine` step");
    let after_job = &workflow[job_start..];
    let open = after_job
        .find(SCRIPT_OPEN)
        .expect("the Alpine step opens its script with sh -eu -c '");
    let body = &after_job[open + SCRIPT_OPEN.len()..];
    let close = body
        .find(SCRIPT_CLOSE)
        .expect("the Alpine script ends with a closing quote line");
    body[..close].to_string()
}

// Each `--config` argument of the script, as the rest of its line.
fn config_args(script: &str) -> Vec<String> {
    script
        .lines()
        .filter_map(|line| {
            line.find("--config ")
                .map(|i| line[i + "--config ".len()..].to_string())
        })
        .collect()
}

#[test]
fn alpine_script_has_no_single_quote() {
    let Some(workflow) = workflow_text() else {
        return;
    };
    let script = alpine_script(&workflow);
    assert!(
        !script.contains('\''),
        "the Alpine script must hold no single quote; found one in:\n{script}"
    );
}

#[test]
fn alpine_config_args_give_cargo_a_quoted_path() {
    let Some(workflow) = workflow_text() else {
        return;
    };
    let script = alpine_script(&workflow);
    let args = config_args(&script);
    assert!(
        !args.is_empty(),
        "the Alpine script has a --config argument"
    );

    let dir = std::env::temp_dir().join("alpine_config_quotes_pwd");
    fs::create_dir_all(&dir).expect("create a working directory for the sh check");
    let dir_text = dir.to_string_lossy().to_string();

    for arg in &args {
        // Run the argument through sh the way the job does: the word after
        // `--config` is shell text, and cargo receives the value sh produces.
        let probe = format!("printf '%s\\n' {arg}");
        let out = Command::new("sh")
            .arg("-c")
            .arg(&probe)
            .current_dir(&dir)
            .env("PWD", &dir_text)
            .output()
            .expect("run sh");
        assert!(out.status.success(), "sh failed on `{probe}`");
        let value = String::from_utf8_lossy(&out.stdout).trim_end().to_string();
        let expected_prefix = "patch.crates-io.ricemath-core.path=\"";
        assert!(
            value.starts_with(expected_prefix) && value.ends_with('"'),
            "cargo must get a quoted path, got: {value}"
        );
        assert_eq!(
            value,
            "patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\"",
            "the quoted path must be the relative core path"
        );
    }
}
