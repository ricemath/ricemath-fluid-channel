//! Executable README examples and documentation acceptance checks.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_fluid_channel::Error> {
    use ricemath_fluid_channel::{Error, Section, manning_discharge, normal_depth};

    // SI inputs: width and depth in m; slope is rise/run; k = 1.
    let section = Section::Rectangular { width: 3.0_f64 };
    let depth = 1.0;
    let discharge = manning_discharge(section, depth, 0.03, 0.001, 1.0)?;
    let recovered = normal_depth(section, discharge, 0.03, 0.001, 1.0)?;
    assert!(discharge > 0.0); // Discharge is in m^3/s.
    assert!((recovered - depth).abs() < 1e-12);
    Ok::<(), Error>(())
}

#[test]
fn readme_sections_and_root_function_index() {
    // Given the root exports, when reading the README, then every function has an index row.
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap_or_default();
        let names = declaration.split("::").last().unwrap_or_default();
        for name in names.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if name.chars().next().is_some_and(|c| c.is_ascii_lowercase()) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
    let mut remainder = readme;
    for heading in [
        "# ricemath-fluid-channel",
        "## What you can compute",
        "## Install and compute Manning discharge",
        "## Find a function",
        "## Handle errors and choose input types",
        "## Accuracy and validation",
        "## Citations and licence",
    ] {
        let (_, rest) = remainder.split_once(heading).unwrap_or_default();
        assert!(!rest.is_empty(), "missing or out-of-order {heading}");
        remainder = rest;
    }
}

#[test]
fn readme_rust_blocks_match_executable_examples() {
    // Given the README, when extracting Rust blocks, then each body matches its test.
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let mut count = 0;
    for block in readme.split("```rust\n").skip(1) {
        let body = block.split("```").next().unwrap_or_default();
        let indented = body.lines().map(|line| {
            if line.is_empty() { String::new() } else { format!("    {line}") }
        }).collect::<Vec<_>>().join("\n");
        assert!(source.contains(&indented), "README example differs from its test");
        assert_eq!(body.lines().count(), 10);
        count += 1;
    }
    assert_eq!(count, 1);
}
