//! The npm package and the C archive carry the same NOTICE and licence files as the root.
//! Each build script must copy them; each package list must name them.

use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&full).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

#[test]
fn npm_build_copies_notice_and_licences() {
    let script = read("wasm/build-npm.sh");
    assert!(script.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/"));
}

#[test]
fn npm_package_lists_notice_and_licences() {
    let package = read("wasm/js/package.json");
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        assert!(
            package.contains(&format!("\"{name}\"")),
            "package.json does not list {name}"
        );
    }
}

#[test]
fn c_archive_copies_notice_and_licences() {
    let workflow = read(".github/workflows/c-release.yml");
    assert!(workflow.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE \"$package/\""));
    assert!(workflow.contains("cmp \"$file\" \"$package/$file\""));
}

#[test]
fn python_package_names_notice_in_license_files() {
    let pyproject = read("python/pyproject.toml");
    assert!(
        pyproject.contains("license-files = [\"LICENSE-MIT\", \"LICENSE-APACHE\", \"NOTICE\"]")
    );
}

#[test]
fn wheel_workflow_stages_root_notice_and_licences_before_each_wheel_build() {
    let workflow = read(".github/workflows/wheels.yml");
    assert_eq!(
        workflow
            .matches("cp LICENSE-MIT LICENSE-APACHE NOTICE python/")
            .count(),
        3,
        "each wheel build path must stage all root licence files into python/"
    );
}
