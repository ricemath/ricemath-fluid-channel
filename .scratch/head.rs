#[test]
fn readme_sections_and_root_function_index() {
    // Given the root exports, when reading the README, then every function has an index row and a section.
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap_or_default();
        let names = declaration.split("::").last().unwrap_or_default();
        for name in names.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if name.chars().next().is_some_and(|c| c.is_ascii_lowercase()) {
                assert!(
                    readme.contains(&format!("| [`{name}`](#{name}) |")),
                    "missing index row {name}"
                );
                assert!(
                    readme.lines().any(|line| line == format!("### `{name}`")),
                    "missing section {name}"
                );
            }
        }
    }
    let mut remainder = readme;
    for heading in [
        "# ricemath-fluid-channel",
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
        let (_, rest) = remainder.split_once(heading).unwrap_or_default();
        assert!(!rest.is_empty(), "missing or out-of-order {heading}");
        remainder = rest;
    }
}

#[test]
fn readme_rust_blocks_match_executable_examples() {
    // Given the README, when extracting Rust blocks, then each program is in its test and has an output block.
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let mut count = 0;
    for block in readme.split("```rust\n").skip(1) {
        let (body, rest) = block.split_once("```\n").unwrap_or_default();
        if !body.contains("fn main()") {
            continue;
        }
        let indented = body
            .replace("fn main()", "pub fn main()")
            .lines()
            .map(|line| {
                if line.is_empty() {
                    String::new()
                } else {
                    format!("        {line}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            source.contains(&indented),
            "README example differs from its test"
        );
        assert!(
            rest.trim_start().starts_with("```text\n"),
            "no output block after example {count}"
        );
        count += 1;
    }
    assert_eq!(source.matches("\nfn readme_example_").count(), count);
    assert!(count >= 55, "examples: {count}");
}

