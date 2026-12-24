//! The measured-input section of `docs/matlab.md` keeps its order and its statements.
use std::fs;

fn page() -> String {
    fs::read_to_string("docs/matlab.md").unwrap_or_default()
}

#[test]
fn plain_call_comes_before_the_measured_section() {
    let text = page();
    let plain = text.find("## Quick start").unwrap_or(usize::MAX);
    let measured = text.find("## Measured inputs").unwrap_or(0);
    assert!(plain < measured, "plain call first");
    let intro = &text[measured..];
    let first_block = intro.find("```").unwrap_or(0);
    assert!(!intro[..first_block].to_lowercase().contains("uncertain"));
}

#[test]
fn section_states_independence_gradient_and_handle_limit() {
    let text = page();
    for phrase in [
        "The plain call does not change.",
        "The measured inputs are independent of each other.",
        "correlated",
        "stored as a double",
        "ricemath:fluidnetwork:near_limit",
    ] {
        assert!(text.contains(phrase), "docs/matlab.md lacks: {phrase}");
    }
}

#[test]
fn octave_test_and_feature_file_exist() {
    let test = fs::read_to_string("matlab/tests/test_measured.m").unwrap_or_default();
    assert!(test.contains("uncertain_reference.tsv"));
    let feature =
        fs::read_to_string("tests/features/fluidnetwork_matlab.feature").unwrap_or_default();
    for name in [
        "Plain MATLAB compatibility",
        "Cross-language reference agreement",
        "MATLAB variance propagation",
        "MATLAB input errors",
        "MATLAB limit warnings",
        "MATLAB corners and jumps",
        "MATLAB usage page",
        "Final binding regression gate",
    ] {
        assert!(
            feature.contains(&format!("Scenario: {name}")),
            "missing {name}"
        );
    }
}
