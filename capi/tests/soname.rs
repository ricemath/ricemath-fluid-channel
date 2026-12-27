//! Checks the SONAME of the shared library on Linux, and that a program linked with the full path
//! of the file records only the short name (no build folder) in its NEEDED list.

#![cfg(all(target_os = "linux", not(target_env = "musl")))]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_fluid_channel_capi.so";

fn target_dir(root: &Path) -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => root.join(dir),
        None => root.join("target"),
    }
}

fn shared_in(target: &Path) -> Option<PathBuf> {
    ["debug", "release"]
        .iter()
        .map(|profile| target.join(profile).join(SHORT_NAME))
        .filter(|path| path.exists())
        .max_by_key(|path| path.metadata().and_then(|m| m.modified()).ok())
}

/// The shared library; it is built here when it is not there yet.
fn shared_library() -> Result<PathBuf, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or_else(|| "workspace root".to_string())?;
    let target = target_dir(root);
    if let Some(lib) = shared_in(&target) {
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
    shared_in(&target).ok_or_else(|| "the shared library is built".to_string())
}

/// The `Library soname` value and the `Shared library` entries of `readelf -d`.
fn dynamic_section(file: &Path) -> Result<(Option<String>, Vec<String>), String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(file)
        .output()
        .map_err(|e| format!("readelf: {e}"))?;
    if !out.status.success() {
        return Err(format!("readelf -d failed on {}", file.display()));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut soname = None;
    let mut needed = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.split("Library soname: [").nth(1) {
            soname = rest.strip_suffix(']').map(str::to_string);
        } else if let Some(rest) = line.split("Shared library: [").nth(1) {
            if let Some(name) = rest.strip_suffix(']') {
                needed.push(name.to_string());
            }
        }
    }
    Ok((soname, needed))
}

#[test]
fn shared_library_has_the_short_soname() -> Result<(), String> {
    let lib = shared_library()?;
    let (soname, _) = dynamic_section(&lib)?;
    if soname.as_deref() == Some(SHORT_NAME) {
        Ok(())
    } else {
        Err(format!("SONAME is {soname:?}, expected {SHORT_NAME}"))
    }
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() -> Result<(), String> {
    let lib = shared_library()?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or_else(|| "workspace root".to_string())?;
    let work = target_dir(root).join("soname-test");
    std::fs::create_dir_all(&work).map_err(|e| format!("create folder: {e}"))?;
    let source = work.join("main.c");
    // The program calls one function, so that the linker records the library as NEEDED.
    let code = "const char *rm_fluidchannel_version(void);\n\
                int main(void) { return rm_fluidchannel_version()[0] == 0; }\n";
    std::fs::write(&source, code).map_err(|e| format!("write source: {e}"))?;
    let program = work.join("linked-by-path");
    let cc = std::env::var("CC").unwrap_or_else(|_| "cc".into());
    let status = Command::new(cc)
        .arg(&source)
        .arg(&lib)
        .arg("-o")
        .arg(&program)
        .status()
        .map_err(|e| format!("cc: {e}"))?;
    if !status.success() {
        return Err("cc could not link the program with the full path".to_string());
    }
    let (_, needed) = dynamic_section(&program)?;
    if needed.iter().any(|name| name.contains('/')) {
        return Err(format!("NEEDED has a path: {needed:?}"));
    }
    if needed.iter().any(|name| name == SHORT_NAME) {
        Ok(())
    } else {
        Err(format!("NEEDED is {needed:?}, expected {SHORT_NAME}"))
    }
}
