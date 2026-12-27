//! Builds the C99 and C++ tests of the measured `_u` calls and runs them.
//!
//! `capi/tests/measured.c` covers layout, reference replay, notes, failures and four threads.
//! `capi/tests/measured_coexist.c` is built as C99 and as C++ with both include orders against a
//! second header that defines the same guarded types. A plain-header-only program must not see
//! any measured type.
//!
//! The tests compile C programs, so they run on Unix only and not on musl. Each test first
//! checks that its compiler starts; in the gate a missing compiler is an error.

#![cfg(all(unix, not(target_env = "musl")))]

#[path = "tool_present/mod.rs"]
mod tool_present;

use std::path::{Path, PathBuf};
use std::process::Command;
use tool_present::tool_present;

fn root() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest.parent().unwrap_or(manifest).to_path_buf()
}

/// The static library. It is built first when it is not there (the lookup honors `CARGO_TARGET_DIR`).
fn library() -> PathBuf {
    let base = root();
    let target = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => base.join(dir),
        None => base.join("target"),
    };
    let find = || {
        ["debug", "release"]
            .iter()
            .map(|profile| {
                target
                    .join(profile)
                    .join("libricemath_fluid_channel_capi.a")
            })
            .filter(|path| path.exists())
            .max_by_key(|path| path.metadata().and_then(|m| m.modified()).ok())
    };
    if find().is_none() {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let status = Command::new(cargo)
            .args([
                "build",
                "--release",
                "--locked",
                "-p",
                "ricemath-fluid-channel-capi",
            ])
            .current_dir(&base)
            .status();
        assert!(
            status.is_ok_and(|s| s.success()),
            "cargo build of the C library"
        );
    }
    let found = find();
    assert!(found.is_some(), "the static library is built");
    found.unwrap_or_default()
}

fn out_dir() -> PathBuf {
    let target = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => root().join(dir),
        None => root().join("target"),
    };
    let dir = target.join("capi");
    assert!(std::fs::create_dir_all(&dir).is_ok(), "create dir");
    dir
}

/// Compiles `source` with `compiler`; returns the executable path.
fn build(compiler: &str, flags: &[&str], source: &str, name: &str) -> PathBuf {
    let exe = out_dir().join(name);
    let mut command = Command::new(compiler);
    command
        .current_dir(root())
        .args(flags)
        .args([
            "-Wall",
            "-Wextra",
            "-Werror",
            "-I",
            "capi/include",
            "-I",
            "capi/tests",
        ])
        .arg(source)
        .args(["-x", "none"])
        .arg(library())
        .args(["-ldl", "-lpthread", "-lm"]);
    let output = command.arg("-o").arg(&exe).output();
    assert!(output.is_ok(), "{name}: run compiler");
    let build = output.unwrap_or_else(|_| std::process::Output {
        status: std::process::ExitStatus::default(),
        stdout: Vec::new(),
        stderr: Vec::new(),
    });
    assert!(
        build.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    exe
}

fn run(exe: &Path, args: &[&str]) {
    let output = Command::new(exe).current_dir(root()).args(args).output();
    assert!(output.is_ok(), "run the test program");
    let result = output.unwrap_or_else(|_| std::process::Output {
        status: std::process::ExitStatus::default(),
        stdout: Vec::new(),
        stderr: Vec::new(),
    });
    let text = String::from_utf8_lossy(&result.stdout);
    assert!(result.status.success(), "{}: {text}", exe.display());
    assert!(text.contains("ok"), "{text}");
}

#[test]
fn c_measured_test_passes() {
    if !tool_present("cc", "--version") {
        return;
    }
    let exe = build(
        "cc",
        &["-std=c99", "-pedantic"],
        "capi/tests/measured.c",
        "measured_c_test",
    );
    run(&exe, &["tests/data/uncertain_reference.tsv"]);
}

#[test]
fn shared_measured_types_coexist_in_c99_and_cpp() {
    if !tool_present("cc", "--version") || !tool_present("c++", "--version") {
        return;
    }
    for order in ["-DORDER=1", "-DORDER=2"] {
        let c = build(
            "cc",
            &["-std=c99", "-pedantic", order],
            "capi/tests/measured_coexist.c",
            &format!("coexist_c{order}"),
        );
        run(&c, &[]);
        let cpp = build(
            "c++",
            &["-std=c++11", "-x", "c++", order],
            "capi/tests/measured_coexist.c",
            &format!("coexist_cpp{order}"),
        );
        run(&cpp, &[]);
    }
}

#[test]
fn plain_header_exposes_no_measured_type() {
    if !tool_present("cc", "--version") {
        return;
    }
    let source = out_dir().join("plain_only.c");
    std::fs::write(
        &source,
        "#include \"ricemath_fluidchannel.h\"\n\
         #ifdef RM_MEASURED_DEFINED\n#error measured type in the plain header\n#endif\n\
         int main(void) { return rm_fluidchannel_version()[0] == 0; }\n",
    )
    .expect("write plain_only.c");
    let build = Command::new("cc")
        .current_dir(root())
        .args([
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-fsyntax-only",
        ])
        .args(["-I", "capi/include"])
        .arg(&source)
        .output()
        .expect("run cc");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let text = std::fs::read_to_string(root().join("capi/include/ricemath_fluidchannel.h"))
        .expect("read the plain header");
    assert!(!text.contains("rm_measured"));
}
