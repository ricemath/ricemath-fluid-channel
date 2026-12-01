//! Tests of `tools/lint/check_fn_docs.py`, the rustdoc section check of the gate. Needs python3.

use std::path::Path;
use std::process::Command;

/// Run the check on `root`; return whether it passed, and its output.
fn run(root: &Path) -> (bool, String) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py");
    let done = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(root)
        .output();
    match done {
        Ok(out) => (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        ),
        Err(e) => (false, format!("python3 did not start: {e}")),
    }
}

/// Run the check on a scratch crate whose only source file holds `source`.
fn run_on(name: &str, source: &str) -> (bool, String) {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let written = std::fs::create_dir_all(root.join("src/sub"))
        .and_then(|()| std::fs::write(root.join("src/sub/x.rs"), source));
    assert!(written.is_ok(), "{written:?}");
    run(&root)
}

const COMPLETE: &str = "\
/// Text.
///
/// # Usage
/// # Errors
/// # Examples
/// # See also
#[cfg_attr(
    unix,
    must_use = \"x ]\"
)]
pub fn f<F: Fn(u8) -> u8>(a: [u8; 2], g: F) -> Result<u8, ()> {
";

#[test]
fn the_crate_passes() {
    let (ok, out) = run(Path::new(env!("CARGO_MANIFEST_DIR")));
    assert!(ok, "{out}");
}

#[test]
fn a_complete_function_passes() {
    let (ok, out) = run_on("complete", COMPLETE);
    assert!(ok, "{out}");
}

#[test]
fn each_missing_section_fails_with_file_and_line() {
    for (i, section) in ["Usage", "Errors", "Examples", "See also"]
        .iter()
        .enumerate()
    {
        let source = COMPLETE.replace(&format!("/// # {section}\n"), "");
        let (ok, out) = run_on(&format!("missing{i}"), &source);
        let want = format!("src/sub/x.rs:10: f: missing # {section}\n");
        assert!(!ok && out == want, "{section}: {out}");
    }
}

#[test]
fn errors_is_needed_only_for_a_result() {
    let source = "/// # Usage\n/// # Examples\n/// # See also\n\
                  pub const fn f<F: Fn() -> Result<(), ()>>(g: F) -> u8\nwhere\n    F: Copy,\n{\n";
    let (ok, out) = run_on("no_result", source);
    assert!(ok, "{out}");
}

#[test]
fn a_heading_in_a_code_fence_does_not_count() {
    let source = "/// # Usage\n/// ```\n/// # Examples\n/// ```\n/// # See also\npub fn f() {}\n";
    let (ok, out) = run_on("fence", source);
    assert!(!ok && out.ends_with("missing # Examples\n"), "{out}");
}

#[test]
fn an_undocumented_method_fails_and_a_crate_function_does_not() {
    let source = "pub(crate) fn a() {}\nimpl S {\n    #[must_use] pub fn b() {}\n}\n";
    let (ok, out) = run_on("method", source);
    let want = "src/sub/x.rs:3: b: missing # Usage, # Examples, # See also\n";
    assert!(!ok && out == want, "{out}");
}

#[test]
fn a_tree_without_public_functions_fails() {
    let (ok, out) = run_on("empty", "fn a() {}\n");
    assert!(!ok && out.contains("no public function"), "{out}");
}

#[test]
fn a_multiline_public_declaration_is_checked() {
    let source =
        "/// # Usage\n/// # Examples\npub\nconst\nfn split() -> core::result::Result<(), ()> {\n";
    let (ok, out) = run_on("multiline", source);
    let want = "src/sub/x.rs:3: split: missing # See also, # Errors\n";
    assert!(!ok && out == want, "{out}");
}
