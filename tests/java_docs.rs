//! The Java user page keeps its plain introduction, then shows the measured form later; the gate runs the Java tests.

fn page() -> String {
    std::fs::read_to_string("java/README.md").expect("java/README.md")
}

#[test]
fn java_page_plain_first_then_measured_section() {
    let page = page();
    let quick = page.find("## Quick start").expect("quick start");
    let functions = page.find("## Functions").expect("functions");
    let measured = page
        .find("## Measured inputs and uncertainty")
        .expect("measured section");
    assert!(quick < functions && functions < measured);
    let intro = page[..functions].to_lowercase();
    for word in ["uncertain", "std_dev", "stddev", "measured", "near_limit"] {
        assert!(!intro.contains(word), "plain part mentions {word}");
    }
    let tail = &page[measured..page.find("## Accuracy").expect("accuracy")];
    assert!(tail.contains("Plain calls do not change"));
    assert!(tail.contains("FluidChannel.flowArea(Section.rectangle(3.0), 0.5)"));
    assert!(
        tail.contains("MeasuredSection.rectangle(Measured.exact(3.0)), new Measured(0.5, 0.01)")
    );
    assert!(tail.contains("near_limit"));
}

#[test]
fn gate_runs_java_tests_and_reference_replay() {
    let gate = std::fs::read_to_string("tools/gate.sh").expect("tools/gate.sh");
    for t in ["Replay", "Scope", "Propagate", "DocsExample", "Coverage"] {
        assert!(gate.contains(t), "gate lacks Java test {t}");
    }
    let replay =
        std::fs::read_to_string("java/src/test/java/com/ricemath/fluidchannel/PropagateTest.java")
            .expect("PropagateTest");
    assert!(replay.contains("uncertain_reference.tsv"));
}
