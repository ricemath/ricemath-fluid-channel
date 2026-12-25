//! COBOL measured entries: coverage of the C _propagate functions and the example output.

use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

fn propagate_names() -> Vec<String> {
    let h = std::fs::read_to_string("capi/include/ricemath_fluid_channel_uncertain.h").unwrap();
    h.lines()
        .filter_map(|l| l.strip_prefix("int32_t rm_fluidchannel_"))
        .filter_map(|l| l.split_once("_propagate(").map(|p| p.0.to_string()))
        .collect()
}

#[test]
fn every_propagate_function_has_a_u_entry() {
    let proc = std::fs::read_to_string("cobol/copy/FCUPROC.cpy").unwrap();
    let names = propagate_names();
    assert!(names.len() >= 50);
    for n in names {
        let para = format!("       {}-U.", n.to_uppercase().replace('_', "-"));
        assert!(proc.contains(&para), "missing {para}");
        assert!(proc.contains(&format!("\"rm_fluidchannel_{n}_propagate\"")));
    }
}

#[test]
fn generated_copybooks_are_current() {
    if !tool_present("python3", "--version") {
        return;
    }
    let st = Command::new("python3")
        .args(["-I", "tools/gen_cobol_measured.py", "--check"])
        .status()
        .unwrap();
    assert!(st.success());
}

#[test]
fn page_shows_plain_first_then_measured() {
    let page = std::fs::read_to_string("cobol/README.md").unwrap();
    let quick = page.find("## Quick start").unwrap();
    let measured = page.find("## Measured inputs and uncertainty").unwrap();
    assert!(quick < measured);
    let intro = page[quick..measured].to_lowercase();
    for w in ["uncertain", "std_dev", "measured", "near_limit"] {
        assert!(!intro.contains(w), "plain part mentions {w}");
    }
    let tail = &page[measured..];
    for w in ["FC-NOTE-TEXT-U", "FLOW-AREA-U", "plain calls do not change"] {
        assert!(tail.contains(w), "{w}");
    }
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn measured_example_output() {
    if !tool_present("cobc", "--version") {
        return;
    }
    let build = Command::new("cargo")
        .args([
            "build",
            "--release",
            "--offline",
            "-p",
            "ricemath-fluid-channel-capi",
        ])
        .status()
        .unwrap();
    assert!(build.success());
    std::fs::create_dir_all("target/cobol").unwrap();
    let st = Command::new("cobc")
        .args([
            "-x",
            "-free",
            "-fstatic-call",
            "-I",
            "cobol/copy",
            "cobol/examples/measured.cob",
        ])
        .arg("target/release/libricemath_fluid_channel_capi.a")
        .args([
            "-ldl",
            "-lpthread",
            "-lm",
            "-o",
            "target/cobol/measured_test",
        ])
        .output()
        .unwrap();
    assert!(
        st.status.success(),
        "{}",
        String::from_utf8_lossy(&st.stderr)
    );
    let out = Command::new("./target/cobol/measured_test")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("area      1.5000000 status +0000000000"),
        "{text}"
    );
    assert!(text.contains("std_dev      0.0299999"), "{text}");
    assert!(text.contains("gradient depth      3.0000000"), "{text}");
    assert!(text.contains("note +0000000000 no note"), "{text}");
    assert!(
        text.contains("error kind 000000001 field std_dev"),
        "{text}"
    );
    assert!(text.contains("near_limit: input 3"), "{text}");
    assert!(text.contains("error kind 000000001 field depth"), "{text}");
}
