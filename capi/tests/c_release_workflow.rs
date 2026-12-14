//! Offline contracts for the C release workflow and archive documentation.

use std::fs;
use std::path::Path;

const RELEASE_GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read(relative: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(relative),
    )
    .unwrap_or_default()
}

// This is a deliberately strict contract for the workflow's fixed layout, not a YAML parser.
fn valid(workflow: &str) -> bool {
    let Some((build, release)) = workflow.split_once("\n  release:\n") else {
        return false;
    };
    let header = workflow.split("\njobs:\n").next().unwrap_or_default();
    let mut uses = 0;
    for line in workflow.lines() {
        if let Some(action) = line.trim().trim_start_matches("- ").strip_prefix("uses: ") {
            uses += 1;
            let Some((_, revision)) = action.split_once('@') else {
                return false;
            };
            let pin = revision.split_whitespace().next().unwrap_or_default();
            if pin.len() != 40 || !pin.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return false;
            }
        }
    }
    header.contains("\non:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:\n")
        && header.contains("\npermissions:\n  contents: read\n")
        && uses == 4
        && TARGETS
            .iter()
            .all(|target| build.contains(&format!("target: {target}\n")))
        && build.contains("fail-fast: false")
        && build.contains("cargo build --offline --locked --release --target")
        && build.contains("ricemath_fluidchannel.h")
        && build.contains("LICENSE-MIT")
        && build.contains("LICENSE-APACHE")
        && build.contains("NOTICE")
        && !build.contains("gh release")
        && release
            .lines()
            .filter(|line| line.starts_with("    if:"))
            .eq([RELEASE_GUARD])
        && release.contains("    needs: build\n")
        && release.contains("    permissions:\n      contents: write\n")
        && release.contains("sha256sum")
        && release.contains("sha256sum -c SHA256SUMS.txt")
        && release.contains("gh release view")
        && release.contains("gh release create")
        && release.contains("gh release upload")
        && release.contains("--clobber")
}

#[test]
fn given_workflow_when_checked_then_all_platforms_and_tag_only_release_are_present() {
    assert!(valid(&read(".github/workflows/c-release.yml")));
}

#[test]
fn given_manual_release_or_missing_pin_when_checked_then_contract_rejects_it() {
    let workflow = read(".github/workflows/c-release.yml");
    assert!(valid(&workflow));
    for unsafe_guard in [
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: always()",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        let mutation = workflow.replace(RELEASE_GUARD, unsafe_guard);
        assert_ne!(mutation, workflow);
        assert!(!valid(&mutation));
    }
    let named_step = workflow.replace(
        "- uses: actions/checkout@",
        "- name: Checkout\n        uses: actions/checkout@",
    );
    assert!(valid(&named_step));
    assert!(!valid(
        &named_step.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", "v7")
    ));
    for pin in [
        "3d3c42e5aac5ba805825da76410c181273ba90b1",
        "cf430e030ddbb5b0abf93d22962f4752f3646cd9",
        "9000827ccba6bdab643e8b6fd33ac0654aef8333",
    ] {
        for replacement in ["v1", "", "012345678901234567890123456789012345678Z"] {
            let mutation = workflow.replace(pin, replacement);
            assert_ne!(mutation, workflow);
            assert!(!valid(&mutation));
        }
    }
}

#[test]
fn given_archive_docs_when_read_then_download_names_targets_and_verification_are_present() {
    let page = read("docs/c-api.md");
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-fluid-channel/releases",
        "ricemath-fluid-channel-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(page.contains(required), "missing {required}");
    }
}

#[test]
fn given_identical_files_when_packed_twice_then_both_archive_formats_are_repeatable() {
    let workflow = read(".github/workflows/c-release.yml");
    let script = workflow
        .split_once("          \"$PYTHON\" - <<'PY'\n")
        .and_then(|(_, tail)| tail.split_once("          PY\n"))
        .map(|(body, _)| {
            body.lines()
                .map(|line| line.strip_prefix("          ").unwrap_or(line))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    assert!(script.contains("Archive verification failed"));
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/c-release-pack-contract");
    let root = directory.join("ricemath-fluid-channel-capi-test-target");
    for folder in ["include", "lib"] {
        assert!(fs::create_dir_all(root.join(folder)).is_ok());
    }
    assert!(fs::create_dir_all(directory.join("dist")).is_ok());
    for name in [
        "include/ricemath_fluidchannel.h",
        "lib/test-library",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
    ] {
        assert!(fs::write(root.join(name), name.as_bytes()).is_ok());
    }
    for (platform, suffix) in [("Linux", "tar.gz"), ("Windows", "zip")] {
        let archive = directory.join(format!(
            "dist/ricemath-fluid-channel-capi-test-target.{suffix}"
        ));
        let mut first = None;
        for _ in 0..2 {
            let result = std::process::Command::new("python3")
                .args(["-I", "-c", &script])
                .env("ARCHIVE_ROOT", "ricemath-fluid-channel-capi-test-target")
                .env("RUNNER_OS", platform)
                .current_dir(&directory)
                .output();
            assert!(result.is_ok_and(|output| output.status.success()));
            let bytes = fs::read(&archive).unwrap_or_default();
            assert_ne!(bytes, Vec::<u8>::new());
            if let Some(previous) = &first {
                assert_eq!(previous, &bytes);
            }
            first = Some(bytes);
        }
    }
}
