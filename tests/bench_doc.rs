//! Keeps the table format of docs/benchmarks.md and the feature lines of README.md.

use std::path::Path;

fn read(file: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

#[test]
fn table_has_three_measures_for_each_function_and_size() {
    let text = read("docs/benchmarks.md");
    let rows: Vec<Vec<&str>> = text
        .lines()
        .filter(|line| line.starts_with("| ") && line.contains("_weir_discharge"))
        .map(|line| line.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), 6);
    for function in ["rectangular_weir_discharge", "broad_crested_weir_discharge"] {
        for size in ["64", "1000", "100000"] {
            let row = rows
                .iter()
                .find(|r| r[0] == function && r[1] == size)
                .unwrap();
            assert_eq!(row.len(), 6);
            for cell in &row[2..] {
                assert!(cell.parse::<f64>().unwrap() > 0.0);
            }
        }
    }
    assert!(
        text.contains("| Function | Elements | Loop | Batch scalar | Batch SIMD | SIMD / scalar |")
    );
}

#[test]
fn document_names_the_command_and_the_setup() {
    let text = read("docs/benchmarks.md");
    assert!(text.contains("cargo bench --offline --locked --bench batch"));
    assert!(text.contains("cargo bench --offline --locked --features simd --bench batch"));
    assert!(text.contains("Processor family:"));
    assert!(text.contains("Compiler: rustc"));
}

#[test]
fn readme_shows_the_feature_and_same_bits() {
    let text = read("README.md");
    assert!(text.contains("features = [\"simd\"]"));
    assert!(text.contains("same bits as the scalar function"));
}
