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

fn library() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()?
        .join("target");
    ["debug", "release"]
        .iter()
        .map(|profile| root.join(profile).join("libricemath_fluid_channel_capi.a"))
        .filter(|path| path.exists())
        .max_by_key(|path| path.metadata().and_then(|m| m.modified()).ok())
}

#[test]
fn c_propagate_test_passes() {
    if !tool_present("cc", "--version") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root");
    let lib = library().expect("the static library is built");
    let exe = root.join("target").join("capi").join("uncertain_c_test");
    std::fs::create_dir_all(exe.parent().expect("parent")).expect("create dir");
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
        .expect("run cc");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&exe)
        .current_dir(root)
        .arg("tests/data/uncertain_reference.tsv")
        .output()
        .expect("run the C test");
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success(), "{text}");
    assert!(text.contains("ok"), "{text}");
}
