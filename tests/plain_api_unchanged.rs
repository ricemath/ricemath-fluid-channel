//! Plain-call compatibility pins. Regenerate explicitly (the tests never write data):
//! `nice -n 10 cargo build --offline --locked -j 2`
//! `CARGO_MANIFEST_DIR="$PWD" rustc --edition=2024 tools/oracle/gen_plain_api.rs --extern ricemath_fluid_channel=target/debug/libricemath_fluid_channel.rlib -L dependency=target/debug/deps -o target/gen_plain_api`
//! `target/gen_plain_api > tests/data/plain_api.txt`
//! These are implementation snapshots, not mathematical reference fixtures.
#[path = "support/plain_calls.rs"]
mod plain;

use std::collections::BTreeMap;

fn pinned() -> BTreeMap<String, String> {
    plain::read("tests/data/plain_api.txt").lines().filter(|l| !l.starts_with('#')).map(|l| {
        let (key, value) = l.split_once('\t').unwrap();
        (key.to_owned(), value.to_owned())
    }).collect()
}

fn differences(expected: &BTreeMap<String, String>, actual: &BTreeMap<String, String>) -> Vec<String> {
    expected.iter().filter(|(key, value)| actual.get(*key) != Some(*value)).map(|(key, _)| key.clone()).collect()
}

#[test]
fn plain_signatures_and_result_bits_are_unchanged() {
    let errors = differences(&pinned(), &plain::snapshot());
    assert!(errors.is_empty(), "changed or missing plain functions: {errors:?}");
}

#[test]
fn changed_or_missing_pins_name_the_function_and_additions_pass() {
    let expected = pinned();
    assert!(!expected.is_empty());
    for (key, value) in &expected {
        let mut actual = expected.clone();
        actual.insert(key.clone(), format!("{value} changed"));
        assert_eq!(differences(&expected, &actual), [key.clone()]);
        actual.remove(key);
        assert_eq!(differences(&expected, &actual), [key.clone()]);
    }
    let mut actual = expected.clone();
    actual.insert("new/function".to_owned(), "allowed".to_owned());
    assert!(differences(&expected, &actual).is_empty());
}

#[test]
fn scope_table_covers_every_public_function() {
    let document = plain::read("docs/uncertainty-scope.md");
    for key in plain::signatures().keys().filter(|k| k.starts_with("rust/")) {
        let name = key.strip_prefix("rust/").unwrap();
        let row = document.lines().find(|l| l.starts_with(&format!("| `{name}` |")));
        assert!(row.is_some_and(|l| l.contains("| in scope |") || l.contains("| out: ")), "missing scope or reason: {name}");
    }
}
