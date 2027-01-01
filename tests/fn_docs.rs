//! Tests of `tools/lint/check_fn_docs.py`, the rustdoc section check of the gate. Needs python3.

use std::path::Path;
use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

/// Run the check on `root`; return whether it passed, and its output.
fn run(root: &Path) -> Option<(bool, String)> {
    if !tool_present("python3", "--version") {
        return None;
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py");
    let done = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(root)
        .output();
    match done {
        Ok(out) => Some((
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )),
        Err(e) => {
            eprintln!("SKIP: python3 did not start: {e}");
            None
        }
    }
}

/// Run the check on a scratch crate whose only source file holds `source`.
fn run_on(name: &str, source: &str) -> Option<(bool, String)> {
    if !tool_present("python3", "--version") {
        return None;
    }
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
    let Some((ok, out)) = run(Path::new(env!("CARGO_MANIFEST_DIR"))) else {
        return;
    };
    assert!(ok, "{out}");
}

#[test]
fn a_complete_function_passes() {
    let Some((ok, out)) = run_on("complete", COMPLETE) else {
        return;
    };
    assert!(ok, "{out}");
}

#[test]
fn each_missing_section_fails_with_file_and_line() {
    for (i, section) in ["Usage", "Errors", "Examples", "See also"]
        .iter()
        .enumerate()
    {
        let source = COMPLETE.replace(&format!("/// # {section}\n"), "");
        let Some((ok, out)) = run_on(&format!("missing{i}"), &source) else {
            return;
        };
        let want = format!("src/sub/x.rs:10: f: missing # {section}\n");
        assert!(!ok && out == want, "{section}: {out}");
    }
}

#[test]
fn errors_is_needed_only_for_a_result() {
    let source = "/// # Usage\n/// # Examples\n/// # See also\n\
                  pub const fn f<F: Fn() -> Result<(), ()>>(g: F) -> u8\nwhere\n    F: Copy,\n{\n";
    let Some((ok, out)) = run_on("no_result", source) else {
        return;
    };
    assert!(ok, "{out}");
}

#[test]
fn a_heading_in_a_code_fence_does_not_count() {
    let source = "/// # Usage\n/// ```\n/// # Examples\n/// ```\n/// # See also\npub fn f() {}\n";
    let Some((ok, out)) = run_on("fence", source) else {
        return;
    };
    assert!(!ok && out.ends_with("missing # Examples\n"), "{out}");
}

#[test]
fn an_undocumented_method_fails_and_a_crate_function_does_not() {
    let source = "pub(crate) fn a() {}\nimpl S {\n    #[must_use] pub fn b() {}\n}\n";
    let Some((ok, out)) = run_on("method", source) else {
        return;
    };
    let want = "src/sub/x.rs:3: b: missing # Usage, # Examples, # See also\n";
    assert!(!ok && out == want, "{out}");
}

#[test]
fn a_tree_without_public_functions_fails() {
    let Some((ok, out)) = run_on("empty", "fn a() {}\n") else {
        return;
    };
    assert!(!ok && out.contains("no public function"), "{out}");
}

#[test]
fn a_multiline_public_declaration_is_checked() {
    let source =
        "/// # Usage\n/// # Examples\npub\nconst\nfn split() -> core::result::Result<(), ()> {\n";
    let Some((ok, out)) = run_on("multiline", source) else {
        return;
    };
    let want = "src/sub/x.rs:3: split: missing # See also, # Errors\n";
    assert!(!ok && out == want, "{out}");
}

/// Read a file of the crate.
fn read(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| format!("{rel}: {e}"))
}

/// The text of every spec file and the number of functions it lists.
fn spec_inventory() -> Vec<(String, usize)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("spec");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let text = read(&format!("spec/{}", entry.file_name().to_string_lossy()));
        let count = text
            .lines()
            .find_map(|l| l.strip_prefix("functions:"))
            .map_or(0, |l| l.split(',').filter(|f| !f.trim().is_empty()).count());
        out.push((text, count));
    }
    out
}

#[test]
fn every_spec_states_range_and_citation_status() {
    let all = spec_inventory();
    assert!(all.len() > 1, "spec inventory");
    for (text, count) in &all {
        assert!(*count > 0, "a spec without functions");
        assert!(text.contains("\nrange_note:"), "a spec without range_note");
        assert!(text.contains("\ncitations:"), "a spec without citations");
        assert!(
            text.contains("    read: "),
            "a citation without read status"
        );
    }
}

#[test]
fn the_number_type_policy_is_in_the_crate_docs_and_the_plan() {
    let lib = read("src/lib.rs");
    assert!(
        lib.contains("# Number types") && lib.contains("`f32`"),
        "lib.rs"
    );
    let plan = read("PLAN.md");
    assert!(
        plan.contains("| C10 | Number types (owner decision D45)"),
        "PLAN.md"
    );
}

#[test]
fn the_documented_function_count_agrees_with_the_inventory() {
    let all = spec_inventory();
    let count: usize = all.iter().map(|(_, n)| n).sum();
    let specs = all.len();
    let plan = read("PLAN.md");
    let want = format!("the {count} functions of the {specs} specs");
    assert!(plan.contains(&want), "PLAN.md lacks: {want}");
    assert!(
        plan.contains(&format!("list {count} public functions")),
        "PLAN.md scope"
    );
    let exposes = format!("exposes the {count} functions");
    assert!(read("docs/c-api.md").contains(&exposes) || read("README.md").contains(&exposes));
}

/// Check citation records independently, regardless of YAML key order.
fn unread_citations_have_missing_locators(text: &str) -> bool {
    text.split("\n  - source:").skip(1).all(|record| {
        let mut fields = record
            .lines()
            .skip(1)
            .take_while(|line| line.starts_with("    "))
            .filter_map(|line| line.trim().split_once(':'));
        let mut unread = false;
        let mut locator = None;
        for (key, value) in &mut fields {
            let value = value.trim().trim_matches(['\'', '"']);
            match key {
                "read" => unread = value == "none",
                "locator" => locator = Some(value),
                _ => {}
            }
        }
        !unread || locator == Some("missing")
    })
}

#[test]
fn every_unread_spec_citation_has_a_missing_locator() {
    let all = spec_inventory();
    assert!(!all.is_empty(), "spec inventory");
    for (text, _) in all {
        assert!(
            unread_citations_have_missing_locators(&text),
            "read: none requires locator: missing in {text}"
        );
    }
}

#[test]
fn citation_locator_check_keeps_records_separate() {
    let valid = "citations:
  - source: first
    locator: missing
    read: none
  - source: second
    read: direct
    locator: section 1
";
    assert!(unread_citations_have_missing_locators(valid));
    assert!(!unread_citations_have_missing_locators(
        &valid.replace("read: direct", "read: none")
    ));
    assert!(!unread_citations_have_missing_locators(
        "citations:\n  - source: first\n    read: none\n"
    ));
}

/// The doc comment (the `///` lines) directly above the first line that starts with `anchor`.
fn doc_above(rel: &str, anchor: &str) -> String {
    let text = read(rel);
    let lines: Vec<&str> = text.lines().collect();
    let Some(at) = lines.iter().position(|l| l.starts_with(anchor)) else {
        return format!("{rel}: no line starts with {anchor}");
    };
    let mut doc: Vec<&str> = Vec::new();
    for line in lines[..at].iter().rev() {
        let t = line.trim_start();
        if t.starts_with("///") || t.starts_with("#[") {
            doc.push(t);
        } else {
            break;
        }
    }
    doc.reverse();
    doc.join("\n")
}

/// True when a doc has a code example or a stated reason for none.
fn has_example_or_reason(doc: &str) -> bool {
    doc.contains("```") || doc.contains("No example:")
}

#[test]
fn the_step_profile_doc_states_the_f32_rule_and_the_citation_status() {
    let doc = doc_above("src/step.rs", "pub fn standard_step_profile");
    assert!(doc.contains("# f32"), "f32 rule heading missing:\n{doc}");
    assert!(
        doc.contains("read: none"),
        "citation status missing:\n{doc}"
    );
}

#[test]
fn version_and_the_float_items_have_an_example_or_a_reason() {
    let version = doc_above("src/lib.rs", "pub const VERSION");
    assert!(has_example_or_reason(&version), "VERSION:\n{version}");
    let float = doc_above("src/float.rs", "pub trait Float");
    assert!(has_example_or_reason(&float), "Float:\n{float}");
    assert!(float.contains("No example:"), "no stated reason:\n{float}");
    assert!(float.contains("```"), "no example:\n{float}");
}

#[test]
fn generated_forms_inherit_docs_but_handwritten_functions_still_need_sections() {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("tools").is_dir() {
        eprintln!("SKIP: tools is absent from the crate package");
        return;
    }
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("generated-form-docs");
    std::fs::create_dir_all(root.join("src/generated")).unwrap();
    std::fs::write(root.join("src/plain.rs"), COMPLETE).unwrap();
    std::fs::write(root.join("src/generated/forms.rs"), "pub fn f_ratio() {}\n").unwrap();
    let Some((ok, out)) = run(&root) else {
        return;
    };
    assert!(ok, "{out}");
    std::fs::write(root.join("src/plain.rs"), "pub fn f() {}\n").unwrap();
    let Some((ok, out)) = run(&root) else {
        return;
    };
    assert!(!ok && out.contains("src/plain.rs:1: f: missing"), "{out}");
}
