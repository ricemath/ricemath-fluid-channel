//! Checks the Java page order and the Java coverage of the scoped functions, and that the gate runs the Java tests.
//! Scenarios of `tests/features/fluidchannel_java_gate.feature` (names in the comments below).

const README: &str = include_str!("../java/README.md");
const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");
const BINDING: &str =
    include_str!("../java/src/main/java/com/ricemath/fluidchannel/FluidChannel.java");
const GATE: &str = include_str!("../tools/gate.sh");
const MEASURED_TEST: &str =
    include_str!("../java/src/test/java/com/ricemath/fluidchannel/MeasuredTest.java");
const PROPAGATE_TEST: &str =
    include_str!("../java/src/test/java/com/ricemath/fluidchannel/PropagateTest.java");
const REPLAY_TEST: &str =
    include_str!("../java/src/test/java/com/ricemath/fluidchannel/ReplayTest.java");

const SECTION: &str = "## Measured inputs and uncertainty";
const TERMS: [&str; 5] = [
    "uncertain",
    "measuredsection",
    "stddev",
    "standard deviation",
    "propagat",
];

fn camel(snake: &str) -> String {
    let mut out = String::new();
    for (i, part) in snake.split('_').enumerate() {
        if i == 0 {
            out.push_str(part);
        } else {
            let mut chars = part.chars();
            if let Some(first) = chars.next() {
                out.push(first.to_ascii_uppercase());
                out.push_str(chars.as_str());
            }
        }
    }
    out
}

/// Names of the functions that the scope page puts in scope, in snake case.
fn scoped() -> Vec<String> {
    let mut names = Vec::new();
    for line in SCOPE.lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        if cells.len() > 3
            && cells[2].starts_with("in scope")
            && !cells[1].ends_with("_u`")
            && !cells[1].ends_with("_propagate`")
        {
            let name = cells[1].trim_matches('`');
            names.push(name.rsplit('/').next().unwrap_or(name).to_string());
        }
    }
    names
}

#[test]
fn plain_calls_come_first() {
    // Scenario: Present plain calls first.
    // Given java/README.md, when reading the text before the uncertainty section, then it has no uncertainty term.
    let at = README.find(SECTION).expect("uncertainty section");
    let plain = README[..at].to_lowercase();
    for term in TERMS {
        assert!(!plain.contains(term), "plain part has the term {term}");
    }
    // Then the later section shows both calls and says that plain calls do not change.
    let later = &README[at..];
    assert!(later.contains("The plain calls above do not change."));
    assert!(later.contains("FluidChannel.flowArea(section, 0.5)"));
    assert!(later.contains("FluidChannel.flowArea(measuredSection, new Measured(0.5, 0.01))"));
    assert!(README.find("## Accuracy").expect("accuracy") > at);
}

#[test]
fn every_scoped_method_has_both_forms() {
    // Scenario: Verify scoped Java coverage.
    let names = scoped();
    assert!(names.len() > 30, "scope list too short: {}", names.len());
    let mut missing = Vec::new();
    for name in names {
        let java = camel(&name);
        let measured = BINDING.contains(&format!("UncertainResult {java}(Measured"))
            || BINDING.contains(&format!("UncertainResult {java}(MeasuredSection"));
        let propagate = BINDING.contains(&format!("UncertainResult {java}Propagate("));
        if !(measured && propagate) {
            missing.push(java);
        }
    }
    assert!(
        missing.is_empty(),
        "no measured or Propagate method: {missing:?}"
    );
}

#[test]
fn gate_runs_the_java_tests_and_the_reference() {
    // Scenario: Verify scoped Java coverage (gate part).
    assert!(GATE.contains("for t in Coverage Replay Error Thread Measured Propagate; do"));
    assert!(GATE.contains("bash java/build-jar.sh"));
    assert!(MEASURED_TEST.contains("Measured"));
    assert!(PROPAGATE_TEST.contains("uncertain_reference.tsv"));
    // The replay test runs both the double and the float form.
    assert!(REPLAY_TEST.contains("float"));
    assert!(REPLAY_TEST.contains("double"));
}

#[test]
fn java_sources_name_no_build_machine() {
    // Scenario: Check combined change limits (naming part).
    for text in [README, BINDING, MEASURED_TEST, PROPAGATE_TEST, REPLAY_TEST] {
        let low = text.to_lowercase();
        assert!(
            !low.contains("buildbox")
                && !low.contains("build box")
                && !low.contains("build machine")
        );
    }
}
