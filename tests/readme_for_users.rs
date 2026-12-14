//! Checks that README.md, the crates.io page of the crate, is written for users of the crate.

const README: &str = include_str!("../README.md");

/// Byte offset of a heading line in the README, or `None` when the heading is absent.
fn heading(name: &str) -> Option<usize> {
    position(README, name)
}

/// Byte offset of the line of `text` that equals `name`, or `None` when no line equals it.
fn position(text: &str, name: &str) -> Option<usize> {
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.trim_end() == name {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn first_line_is_the_crate_name() {
    // Given the README, when reading its first line, then it is the crate name heading.
    assert_eq!(README.lines().next(), Some("# ricemath-fluid-channel"));
}

#[test]
fn an_introduction_comes_before_the_first_section() {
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
    assert!(first.contains("calculates"), "introduction: {first}");
}

#[test]
fn sections_are_in_the_page_order() {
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
}

#[test]
fn languages_line_and_description_come_before_install() {
    // Given the README, when reading its start, then the Languages line and the description precede Install.
    let install = heading("## Install").expect("## Install");
    let languages = README.find("**Languages:**").expect("Languages line");
    let description = README.find("This library helps you").expect("description");
    assert!(languages < description && description < install);
    assert!(heading("## Other languages").is_none());
}

#[test]
fn release_notes_have_dates_and_the_footer_is_present() {
    // Given the README, when searching it, then it has dated release notes and the footer.
    let notes = &README[heading("## Release notes").expect("## Release notes")..];
    assert!(notes.contains("### 0.1.1 (2026-12-08)"));
    assert!(notes.contains("### 0.1.0 (2026-12-08)"));
    assert!(notes.find("0.1.1").expect("0.1.1") < notes.find("0.1.0").expect("0.1.0"));
    assert!(README.contains("https://justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("LICENSE-MIT") && README.contains("LICENSE-APACHE"));
    assert!(README.lines().last() == Some("<!-- user-page -->"));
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
fn all_links_are_absolute_or_in_page() {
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
}

#[test]
fn no_repository_work_text() {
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
