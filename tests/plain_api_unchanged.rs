//! Plain-call compatibility pins. Regenerate explicitly (the tests never write data):
//! `nice -n 10 cargo run --offline --locked -j 2 --example gen_plain_api > tests/data/plain_api.txt`
//! These are implementation snapshots, not mathematical reference fixtures.
//! not here: `error_kind`: gives a small whole number from an error, no number input
//! not here: `error_kind_name`: gives a text from an error kind, no number input
//! not here: `note_text`: gives a text from a note kind, no number input
//! not here: `version`: gives a text, no input
#[path = "support/plain_calls.rs"]
mod plain;

use std::collections::BTreeMap;

fn pinned() -> BTreeMap<String, String> {
    plain::read("tests/data/plain_api.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let (key, value) = l.split_once('\t').unwrap();
            (key.to_owned(), value.to_owned())
        })
        .collect()
}

fn differences(
    expected: &BTreeMap<String, String>,
    actual: &BTreeMap<String, String>,
) -> Vec<String> {
    expected
        .iter()
        .filter(|(key, value)| actual.get(*key) != Some(*value))
        .map(|(key, _)| key.clone())
        .collect()
}

#[test]
fn plain_signatures_and_result_bits_are_unchanged() {
    let errors = differences(&pinned(), &plain::snapshot());
    assert!(
        errors.is_empty(),
        "changed or missing plain functions: {errors:?}"
    );
}

#[test]
fn changed_or_missing_pins_name_the_function_and_additions_pass() {
    let expected = pinned();
    assert!(!expected.is_empty());
    for (key, value) in &expected {
        let mut actual = expected.clone();
        actual.insert(key.clone(), format!("{value} changed"));
        assert_eq!(differences(&expected, &actual), core::slice::from_ref(key));
        actual.remove(key);
        assert_eq!(differences(&expected, &actual), core::slice::from_ref(key));
    }
    let mut actual = expected.clone();
    actual.insert("new/function".to_owned(), "allowed".to_owned());
    assert_eq!(differences(&expected, &actual), Vec::<String>::new());
}

#[test]
fn scope_table_covers_every_public_function() {
    let document = plain::read("docs/uncertainty-scope.md");
    for key in plain::signatures()
        .keys()
        .filter(|k| k.starts_with("rust/"))
    {
        let name = key.strip_prefix("rust/").unwrap();
        let row = document
            .lines()
            .find(|l| l.starts_with(&format!("| `{name}` |")));
        assert!(
            row.is_some_and(|l| l.contains("| in scope |") || l.contains("| out: ")),
            "missing scope or reason: {name}"
        );
    }
}

#[test]
fn baseline_has_three_points_per_scalar_function_in_both_precisions() {
    let expected = pinned();
    for (key, signature) in &expected {
        if key.starts_with("rust/") && signature.ends_with("-> Result<T, Error>") {
            let function = key.strip_prefix("rust/").unwrap();
            for precision in ["f32", "f64"] {
                let prefix = format!("bits/{precision}/{function}@");
                assert!(
                    expected.keys().filter(|k| k.starts_with(&prefix)).count() >= 3,
                    "missing ordinary points: {precision}/{function}"
                );
            }
        }
    }
}

/// All ricemath libraries use one libm version: another one makes two libraries unusable together.
#[test]
fn libm_version_is_exact_in_each_manifest() {
    for manifest in ["Cargo.toml", "capi/Cargo.toml", "wasm/Cargo.toml"] {
        let text = plain::read(manifest);
        for line in text.lines().filter(|l| l.trim_start().starts_with("libm")) {
            assert!(line.contains("\"=0.2.16\""), "{manifest}: {line}");
            assert!(!line.contains("force-soft-floats"), "{manifest}: {line}");
        }
    }
    assert!(plain::read("Cargo.toml").contains("libm = \"=0.2.16\""));
}
