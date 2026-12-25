//! The examples of the guide page "Numbers with an uncertainty" run here, and the page text is checked.

use ricemath_fluid_channel::section::{Section, flow_area, flow_area_u};
use ricemath_fluid_channel::uncertain::{Measured, WarningKind};

const GUIDE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

/// The text of the example program (`fn main`) as a guide page shows it.
fn guide_block(index: usize) -> &'static str {
    let block = GUIDE.split("```rust\n").nth(index + 1).unwrap_or_default();
    block.split("```\n").next().unwrap_or_default()
}

/// The text of the output block that follows the example `index`.
fn guide_output(index: usize) -> &'static str {
    let rest = GUIDE.split("```rust\n").nth(index + 1).unwrap_or_default();
    let after = rest.split_once("```text\n").map_or("", |(_, t)| t);
    after.split("```").next().unwrap_or_default()
}

#[test]
fn plain_and_uncertain_example_output_equals_page() {
    // Given the first guide example, when it runs, then its output equals the output on the page.
    let section = Section::Rectangular { width: 3.0_f64 };
    let area = flow_area(section, 0.5).unwrap();
    let uncertain = flow_area_u(
        Section::Rectangular {
            width: Measured::exact(3.0_f64),
        },
        Measured::new(0.5, 0.01).unwrap(),
    )
    .unwrap();
    assert_eq!(uncertain.value.to_bits(), area.to_bits());
    let printed = format!(
        "plain: {area:.4}\nuncertain: {:.4} +/- {:.4}\n",
        uncertain.value, uncertain.std_dev
    );
    assert!(
        guide_block(1).contains("flow_area_u("),
        "example 0 is the uncertain call"
    );
    assert_eq!(guide_output(1), printed);
}

#[test]
fn warning_example_output_equals_page() {
    // Given a depth near the full circle, when it runs, then it gives a near_limit warning that names the input.
    let r = flow_area_u(
        Section::Circular {
            diameter: Measured::exact(1.0_f64),
        },
        Measured::new(0.99, 0.01).unwrap(),
    )
    .unwrap();
    let w = r.warning.unwrap();
    assert_eq!(w.kind, WarningKind::NearLimit);
    let printed = format!(
        "{:.4} +/- {:.4}\nwarning: near_limit on {}\n",
        r.value, r.std_dev, w.input
    );
    assert!(guide_block(2).contains("near_limit"));
    assert_eq!(guide_output(2), printed);
}

#[test]
fn page_sections_and_order() {
    // Given the page, when reading its headings, then the second section says nothing changes.
    let heads: Vec<&str> = GUIDE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(heads[1], "## Without uncertainty nothing changes");
    for word in [
        "independent",
        "first order",
        "unavailable",
        "correlat",
        "std_dev",
    ] {
        assert!(GUIDE.contains(word), "missing {word}");
    }
}

#[test]
fn readme_plain_call_comes_first() {
    // Given README.md, when finding the uncertain section, then it follows the plain functions and links the guide.
    let readme = include_str!("../README.md");
    let plain = readme.find("### `flow_area`").unwrap_or(usize::MAX);
    let section = readme.find("## Numbers with an uncertainty").unwrap_or(0);
    assert!(plain < section);
    assert!(readme.contains("docs/guide/numbers-with-an-uncertainty.md"));
    assert!(!readme[..plain].to_lowercase().contains("uncertain"));
}

#[test]
fn functions_page_names_uncertain_form_for_every_scope_function() {
    // Given the scope table, when reading functions.md, then each in-scope function has an uncertain line.
    let scope = include_str!("../docs/uncertainty-scope.md");
    let pages = include_str!("../docs/pages/functions.md");
    let mut found = 0;
    for line in scope.lines().filter(|l| l.contains("| in scope |")) {
        let cell = line
            .split('|')
            .nth(1)
            .unwrap_or_default()
            .trim()
            .trim_matches('`');
        let full = cell.rsplit('/').next().unwrap_or_default();
        let name = full.trim_end_matches("_propagate").trim_end_matches("_u");
        let body = pages
            .split("\n### ")
            .skip(1)
            .find(|s| {
                let h = s.lines().next().unwrap_or_default();
                h.split(", ").any(|x| x.trim_matches('`') == name)
            })
            .unwrap_or_default();
        assert!(
            body.contains("**Uncertain form:**"),
            "no uncertain line for {name}"
        );
        found += 1;
    }
    assert!(found >= 60, "found {found}");
}
