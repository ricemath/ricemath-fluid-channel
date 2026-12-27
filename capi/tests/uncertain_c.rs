//! Builds `capi/tests/uncertain.c` with the C99 compiler against the library and runs it.
//!
//! The C test replays `tests/data/uncertain_reference.tsv` through both precisions of the
//! `_propagate` entry points and checks covariance, invalid inputs, notes, seams and the layout.

#![cfg(all(unix, not(target_env = "musl")))]

#[path = "tool_present/mod.rs"]
mod tool_present;

use std::path::{Path, PathBuf};
use std::process::Command;
use tool_present::tool_present;

/// The target folder of this build: `CARGO_TARGET_DIR` when it is set, else `target/`.
fn target_dir(root: &Path) -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => root.join(dir),
        None => root.join("target"),
    }
}

fn library_in(target: &Path) -> Option<PathBuf> {
    ["debug", "release"]
        .iter()
        .map(|profile| {
            target
                .join(profile)
                .join("libricemath_fluid_channel_capi.a")
        })
        .filter(|path| path.exists())
        .max_by_key(|path| path.metadata().and_then(|m| m.modified()).ok())
}

fn workspace_root() -> Result<&'static Path, String> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or_else(|| "workspace root".to_string())
}

/// The static library; it is built here when it is not there yet, so the test never passes without it.
fn library() -> Result<PathBuf, String> {
    let root = workspace_root()?;
    let target = target_dir(root);
    if let Some(lib) = library_in(&target) {
        return Ok(lib);
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .args([
            "build",
            "--release",
            "--locked",
            "-p",
            "ricemath-fluid-channel-capi",
        ])
        .current_dir(root)
        .status()
        .map_err(|e| format!("cargo: {e}"))?;
    if !status.success() {
        return Err("cargo build of the C library".to_string());
    }
    library_in(&target).ok_or_else(|| "the static library is built".to_string())
}

#[test]
fn c_propagate_test_passes() -> Result<(), String> {
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let root = workspace_root()?;
    let lib = library()?;
    let exe = target_dir(root)
        .join("capi")
        .join("uncertain_c_test");
    let parent = exe.parent().ok_or_else(|| "parent".to_string())?;
    std::fs::create_dir_all(parent).map_err(|e| format!("create dir: {e}"))?;
    let build = Command::new("cc")
        .current_dir(root)
        .args([
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-I",
            "capi/include",
        ])
        .arg("capi/tests/uncertain.c")
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .map_err(|e| format!("run cc: {e}"))?;
    if !build.status.success() {
        return Err(String::from_utf8_lossy(&build.stderr).into_owned());
    }
    let run = Command::new(&exe)
        .current_dir(root)
        .arg("tests/data/uncertain_reference.tsv")
        .output()
        .map_err(|e| format!("run the C test: {e}"))?;
    let text = String::from_utf8_lossy(&run.stdout).into_owned();
    if !run.status.success() {
        return Err(text);
    }
    if !text.contains("ok") {
        return Err(text);
    }
    Ok(())
}
