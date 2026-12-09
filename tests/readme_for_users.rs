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
    let first = intro.lines().find(|line| !line.trim().is_empty());
    let first = first.expect("introduction paragraph");
    assert!(!first.starts_with('#') && !first.starts_with('-') && !first.starts_with('`'));
    assert!(first.contains("calculates"), "introduction: {first}");
}

#[test]
fn install_example_and_citations_are_in_order() {
    // Given the README, when finding the main headings, then they occur in this order.
    let install = heading("## Install").expect("## Install");
    let example = heading("## Example").expect("## Example");
    let citations = heading("## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    let command = README
        .find("cargo add ricemath-fluid-channel")
        .expect("cargo add line");
    assert!(install < command && command < example);
    assert!(README.contains("ricemath-fluid-channel = \"0.1\""));
}

#[test]
fn other_languages_come_after_the_example() {
    // Given the README, when it has other languages, then that section follows the example.
    if let Some(other) = heading("## Other languages") {
        let example = heading("## Example").expect("## Example");
        assert!(example < other);
    }
}

#[test]
fn each_language_has_a_header_status_and_document() {
    // Given the README, when reading other languages, then each language has a status and a link.
    let Some(start) = heading("## Other languages") else {
        return;
    };
    let section = &README[start..];
    let end = section[3..]
        .find("\n## ")
        .map_or(section.len(), |at| at + 3);
    let section = &section[..end];
    let mut last = 0;
    for (title, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let at = position(section, title).unwrap_or_else(|| panic!("missing {title}"));
        assert!(at >= last, "out of order: {title}");
        last = at;
        let part = section[at + title.len()..]
            .split("\n### ")
            .next()
            .unwrap_or_default();
        // Only the JavaScript package is on a package registry that the README names.
        let published = title == "### WebAssembly and JavaScript"
            && part.contains("Status: complete, published on npm.");
        assert!(
            published
                || part.contains("Status: complete, not yet published.")
                || part.contains("Status: partial."),
            "status of {title}"
        );
        assert!(part.contains(&format!("]({document})")), "link of {title}");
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
