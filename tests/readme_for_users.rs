//! Checks that README.md, the crates.io page of the crate, is written for users of the crate.

const README: &str = include_str!("../README.md");

/// Byte offset of the README line that equals `name`, or `None` when no line equals it.
fn heading(name: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == name {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn first_line_and_introduction() {
    // Given the README, when reading its first line, then it is the crate name heading.
    assert_eq!(README.lines().next(), Some("# ricemath-fluid-channel"));
    // Given the README, when reading after the title, then a text paragraph comes before `## `.
    let body = README
        .split_once('\n')
        .map(|(_, rest)| rest)
        .unwrap_or_default();
    let intro = body.split("\n## ").next().unwrap_or_default();
    let first = intro
        .lines()
        .find(|line| !line.trim().is_empty() && !line.starts_with("**Languages:**"));
    let first = first.expect("introduction paragraph");
    assert!(!first.starts_with('#') && !first.starts_with('-') && !first.starts_with('`'));
    assert!(first.contains("calculate"), "introduction: {first}");
}

#[test]
fn sections_in_page_order_and_release_notes_and_footer() {
    // Given the README, when finding the main headings, then they occur in this order.
    let mut last = 0;
    for name in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = heading(name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(at > last, "out of order: {name}");
        last = at;
    }
    let install = heading("## Install").expect("## Install");
    let quick = heading("## Quick start").expect("## Quick start");
    let command = README
        .find("cargo add ricemath-fluid-channel")
        .expect("cargo add line");
    assert!(install < command && command < quick);
    assert!(README.contains("ricemath-fluid-channel = \"0.1\""));
    // Given the README, when reading its start, then the Languages line and the description precede Install.
    let install = heading("## Install").expect("## Install");
    let languages = README.find("**Languages:**").expect("Languages line");
    let description = README.find("This library helps you").expect("description");
    assert!(languages < description && description < install);
    assert!(heading("## Other languages").is_none());
    // Given the README, when searching it, then it has dated release notes and the footer.
    let notes = &README[heading("## Release notes").expect("## Release notes")..];
    assert!(notes.contains("### 0.1.2 (2026-12-14)"));
    assert!(notes.contains("### 0.1.1 (2026-12-08)"));
    assert!(notes.contains("### 0.1.0 (2026-12-08)"));
    assert!(notes.find("0.1.1").expect("0.1.1") < notes.find("0.1.0").expect("0.1.0"));
    assert!(README.contains("https://justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("LICENSE-MIT") && README.contains("LICENSE-APACHE"));
    assert_eq!(README.lines().last(), Some("<!-- user-page -->"));
}

#[test]
fn each_function_section_has_all_its_parts() {
    // Given the README, when reading each function section, then it has all the required parts.
    let functions = README
        .split("\n### `")
        .skip(1)
        .filter(|part| !part.starts_with(char::is_uppercase));
    let mut count = 0;
    for part in functions {
        let section = part.split("\n## ").next().unwrap_or_default();
        let section = section.split("\n### ").next().unwrap_or_default();
        for label in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(section.contains(label), "{label} missing in {section:.40}");
        }
        count += 1;
    }
    assert!(count >= 52, "function sections: {count}");
}

#[test]
fn links_are_absolute_and_no_repository_work_text() {
    // Given the README, when reading every link, then it is absolute or a `#` link.
    for link in README.split("](").skip(1) {
        let target = link.split(')').next().unwrap_or_default();
        assert!(
            target.starts_with('#')
                || target.starts_with("https://github.com/ricemath/ricemath-fluid-channel/")
                || target.starts_with("https://justanyone.com")
                || target.starts_with("https://pkg.go.dev/"),
            "link {target}"
        );
    }
    // Given the README, when searching it, then no text about the work on the repository occurs.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn tables_fit_the_narrow_column() {
    // Given the README, when its table separator lines are read, then none has four or more columns.
    for line in README.lines().filter(|line| line.starts_with("|---")) {
        assert!(line.matches('|').count() < 5, "wide table: {line}");
    }
    // Given each function section, when its inputs are read, then they are list items.
    for part in README.split("\n**Inputs:**\n").skip(1) {
        let inputs = part.split("\n**Result:**").next().unwrap_or_default();
        assert!(inputs.trim_start().starts_with("- "), "{inputs:.60}");
    }
}

#[test]
fn rust_code_lines_are_at_most_72_characters() {
    // Given each Rust block of the README, when its lines are measured, then none is longer than 72.
    for block in README.split("```rust\n").skip(1) {
        let body = block.split("```").next().unwrap_or_default();
        for line in body.lines() {
            assert!(line.chars().count() <= 72, "long line: {line}");
        }
    }
}
