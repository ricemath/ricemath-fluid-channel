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
