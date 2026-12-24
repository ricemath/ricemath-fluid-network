//! Order and wording of the Java README: the plain call comes first, the measured call comes later.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file")
}

#[test]
fn plain_calls_come_first() {
    let text = read("java/README.md");
    let quick = text.find("## Quick start").expect("quick start");
    let measured = text.find("## Measured inputs").expect("measured section");
    assert!(quick < measured);
    let errors = text.find("## Errors").expect("errors");
    let before = text[quick..errors].to_lowercase();
    for word in ["uncertain", "measured", "standard deviation"] {
        assert!(
            !before.contains(word),
            "term {word} before the measured section"
        );
    }
    let section = &text[measured..];
    assert!(section.contains("FluidNetwork.reynolds(0.1, 0.2, 1e-6)"));
    assert!(section.contains("new Measured(0.1, 0.002)"));
    assert!(section.contains("The plain calls do not change"));
}

#[test]
fn functions_page_points_to_java() {
    assert!(read("docs/pages/functions.md").contains("java/README.md"));
}
