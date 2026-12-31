//! Isolated checks of language selection and lint failures without installed linters.
#![cfg(unix)]

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Sandbox(PathBuf);

impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("remove temporary repository");
    }
}

fn run(root: &Path, program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("run command")
}

fn success(output: &Output) {
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn sandbox() -> Option<Sandbox> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/lint").is_dir() {
        eprintln!("skipped: tools/lint/ is not in this package");
        return None;
    }
    let directory = std::env::temp_dir().join(format!(
        "fluidchannel-lint-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let fixture = Sandbox(directory);
    for folder in ["tools", "wasm", "php", "bin", "home"] {
        fs::create_dir_all(fixture.0.join(folder)).expect("create test folder");
    }
    fs::copy(root.join("tools/lint.sh"), fixture.0.join("tools/lint.sh"))
        .expect("tools/lint.sh must exist when tools/lint/ is present");
    for tool in [
        "dirname", "mktemp", "mkfifo", "rm", "git", "cut", "sort", "grep", "cat", "touch", "find",
        "sh", "tr",
    ] {
        let path = ["/usr/bin", "/bin"]
            .iter()
            .map(|directory| Path::new(directory).join(tool))
            .find(|candidate| candidate.is_file())
            .expect("standard shell utility must exist");
        symlink(path, fixture.0.join("bin").join(tool)).expect("link shell utility");
    }
    fs::write(fixture.0.join("wasm/first.js"), "// test\n").expect("write tracked file");
    fs::write(fixture.0.join("php/first.php"), "<?php\n").expect("write tracked file");
    success(&run(&fixture.0, "git", &["init", "-q"]));
    success(&run(&fixture.0, "git", &["add", "."]));
    success(&run(
        &fixture.0,
        "git",
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "initial",
        ],
    ));
    success(&run(
        &fixture.0,
        "git",
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    ));
    Some(fixture)
}

fn linter(fixture: &Sandbox, tool: &str, body: &str) {
    let path = fixture.0.join("bin").join(tool);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("write false linter");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("set executable mode");
}

fn lint(fixture: &Sandbox, args: &[&str]) -> Output {
    Command::new("/bin/sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(&fixture.0)
        .env_clear()
        .env("HOME", fixture.0.join("home"))
        .env("PATH", fixture.0.join("bin"))
        .output()
        .expect("run lint script")
}

#[test]
fn clean_branch_selects_no_language() {
    let Some(fixture) = sandbox() else { return };
    let output = lint(&fixture, &[]);
    success(&output);
    assert!(
        output.stdout.is_empty(),
        "a clean branch must select no language"
    );
}

#[test]
fn untracked_file_selects_only_its_language() {
    let Some(fixture) = sandbox() else { return };
    linter(&fixture, "php", "echo php-checked; exit 0");
    fs::write(fixture.0.join("php/new.php"), "<?php\n").expect("write untracked file");
    let output = lint(&fixture, &[]);
    success(&output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("lint: php is done"));
    assert!(!stdout.contains("wasm"));
}

#[test]
fn finding_names_language_and_exits_one() {
    let Some(fixture) = sandbox() else { return };
    linter(&fixture, "php", "echo deliberate-finding >&2; exit 9");
    let output = lint(&fixture, &["php"]);
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("deliberate-finding"));
    assert!(stdout.contains("lint: php has findings"));
}

#[test]
fn missing_tool_fails_and_names_language() {
    let Some(fixture) = sandbox() else { return };
    let output = lint(&fixture, &["php"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint: php has findings"));
}

#[test]
fn committed_and_working_changes_select_only_their_language() {
    let Some(fixture) = sandbox() else { return };
    linter(&fixture, "php", "exit 0");
    fs::write(fixture.0.join("php/first.php"), "<?php // changed\n").expect("change file");
    success(&lint(&fixture, &[]));
    success(&run(&fixture.0, "git", &["add", "php/first.php"]));
    success(&run(
        &fixture.0,
        "git",
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "change",
        ],
    ));
    let output = lint(&fixture, &[]);
    success(&output);
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint: php is done"));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("wasm"));
}

#[test]
fn list_names_only_present_languages_without_running_tools() {
    let Some(fixture) = sandbox() else { return };
    let output = lint(&fixture, &["--list"]);
    success(&output);
    assert_eq!(String::from_utf8_lossy(&output.stdout), "wasm\nphp\n");
}

#[test]
fn failure_does_not_hide_other_language_checks() {
    let Some(fixture) = sandbox() else { return };
    linter(&fixture, "node", "echo wasm-finding >&2; exit 9");
    linter(&fixture, "php", "exit 0");
    let output = lint(&fixture, &["--all"]);
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("lint: wasm has findings"));
    assert!(stdout.contains("lint: php is done"));
    assert!(!stdout.contains("lint: php has findings"));
}
