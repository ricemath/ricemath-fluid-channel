//! The Fortran user page keeps its plain introduction, then shows the measured form later.

#[test]
fn fortran_page_plain_first_then_measured_section() {
    let page = std::fs::read_to_string("fortran/README.md").expect("fortran/README.md");
    let quick = page.find("## Quick start").expect("quick start");
    let measured = page
        .find("## Measured inputs and uncertainty")
        .expect("measured section");
    assert!(quick < measured);
    let intro = &page[quick..page.find("## How to read an error").expect("errors")];
    for word in ["uncertain", "std_dev", "measured", "near_limit"] {
        assert!(
            !intro.to_lowercase().contains(word),
            "plain part mentions {word}"
        );
    }
    let tail = &page[measured..];
    assert!(tail.contains("plain call"));
    assert!(tail.contains("do not change"));
    assert!(tail.contains("fc_note_text"));
    assert!(tail.contains("fc_measured(0.5_c_double, 0.01_c_double)"));
    assert!(tail.contains("fc_flow_area(fc_rectangle(3.0_c_double), 0.5_c_double"));
}
