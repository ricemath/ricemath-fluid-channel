//! Regression tests for the lint standard checker, run through its isolated Python entry point.

use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

/// Make a minimal repository with the standard configuration and its SIMD exception.
fn repository(name: &str) -> PathBuf {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    for directory in ["src", "tests", "tools/lint", ".cargo"] {
        std::fs::create_dir_all(root.join(directory)).unwrap();
    }
    for file in [
        "Cargo.toml",
        ".cargo/config.toml",
        "tools/lint/check_lints.py",
        "tools/lint/clippy.toml",
        "tools/lint/ruff.toml",
        "tools/lint/ruff-baseline.toml",
        "tools/lint/clang-tidy.yaml",
        "tools/lint/tsconfig.lint.json",
    ] {
        std::fs::copy(source.join(file), root.join(file)).unwrap();
    }
    std::fs::copy(source.join("src/lib.rs"), root.join("src/lib.rs")).unwrap();
    std::fs::write(root.join("tools/lint/baseline.txt"), "src/lib.rs 1\n").unwrap();
    root
}

/// Return the checker status and all diagnostics.
fn check(root: &Path, self_test: bool) -> Option<(bool, String)> {
    if !tool_present("python3", "--version") {
        return None;
    }
    let mut command = Command::new("python3");
    command
        .arg("-I")
        .arg(root.join("tools/lint/check_lints.py"));
    if self_test {
        command.arg("--self-test");
    }
    let output = match command.output() {
        Ok(output) => output,
        Err(error) => {
            eprintln!("SKIP: python3 did not start: {error}");
            return None;
        }
    };
    Some((
        output.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
    ))
}

#[test]
fn standard_configuration_and_mutation_self_test_pass() {
    let root = repository("lint-standard-valid");
    let Some((ok, output)) = check(&root, false) else {
        return;
    };
    assert!(ok && output.contains("1 baseline exceptions"), "{output}");
    let Some((ok, output)) = check(&root, true) else {
        return;
    };
    assert!(ok && output.contains("3 mutations rejected"), "{output}");
}

#[test]
fn conditional_allow_and_expect_without_reason_fail() {
    let root = repository("lint-standard-attributes");
    for (attribute, diagnostic) in [
        (
            concat!("#", "[cfg_attr(test, allow(dead_code))]"),
            "has an allow lint attribute",
        ),
        (
            concat!("#", "[expect(dead_code)]"),
            "an expect attribute has no reason",
        ),
    ] {
        std::fs::write(root.join("src/extra.rs"), attribute).unwrap();
        let Some((ok, output)) = check(&root, false) else {
            return;
        };
        assert!(!ok && output.contains(diagnostic), "{output}");
    }
}

#[test]
fn exception_counts_include_each_lint_and_suppression_marker() {
    let root = repository("lint-standard-counts");
    std::fs::write(
        root.join("src/extra.rs"),
        concat!(
            "#",
            "[expect(dead_code, clippy::unwrap_used, reason = \"test\")]"
        ),
    )
    .unwrap();
    std::fs::write(
        root.join("tests/extra.c"),
        concat!(
            "// NO",
            "LINT\n// NO",
            "LINTNEXTLINE\n// cppcheck-",
            "suppress test\n"
        ),
    )
    .unwrap();
    std::fs::write(
        root.join("tests/extra.go"),
        concat!("//no", "lint:test // reason\n"),
    )
    .unwrap();
    std::fs::write(
        root.join("tools/lint/baseline.txt"),
        "src/lib.rs 1\nsrc/extra.rs 2\ntests/extra.c 3\ntests/extra.go 1\n",
    )
    .unwrap();
    let Some((ok, output)) = check(&root, false) else {
        return;
    };
    assert!(ok && output.contains("7 baseline exceptions"), "{output}");
    std::fs::write(root.join("tools/lint/baseline.txt"), "src/extra.rs 1\n").unwrap();
    let Some((ok, output)) = check(&root, false) else {
        return;
    };
    assert!(!ok && output.contains("2 lint exceptions"), "{output}");
}

#[test]
fn duplicate_baseline_entries_fail() {
    let root = repository("lint-standard-duplicates");
    std::fs::write(
        root.join("src/extra.rs"),
        concat!("#", "[expect(dead_code, reason = \"test\")]"),
    )
    .unwrap();
    std::fs::write(
        root.join("tools/lint/baseline.txt"),
        "src/extra.rs 2\nsrc/extra.rs 1\n",
    )
    .unwrap();
    let Some((ok, output)) = check(&root, false) else {
        return;
    };
    assert!(
        !ok && output.contains("duplicate baseline entry"),
        "{output}"
    );
}

#[test]
fn unsafe_policy_is_limited_to_the_feature_module() {
    let root = repository("lint-standard-simd");
    let path = root.join("src/lib.rs");
    let original = std::fs::read_to_string(&path).unwrap();
    for (old, new) in [
        (
            "#![cfg_attr(feature = \"simd\", deny(unsafe_code))]",
            "#![deny(unsafe_code)]",
        ),
        ("#[cfg(feature = \"simd\")]", ""),
        ("#![cfg_attr(feature = \"simd\", deny(unsafe_code))]", ""),
    ] {
        std::fs::write(&path, original.replace(old, new)).unwrap();
        let Some((ok, output)) = check(&root, false) else {
            return;
        };
        assert!(!ok && output.contains("src/lib.rs"), "{output}");
    }
    std::fs::write(&path, original).unwrap();
    std::fs::write(
        root.join("src/extra.rs"),
        concat!("#", "[expect(unsafe_code, reason = \"test\")]"),
    )
    .unwrap();
    let Some((ok, output)) = check(&root, false) else {
        return;
    };
    assert!(
        !ok && output.contains("unexpected unsafe_code exception"),
        "{output}"
    );
}
