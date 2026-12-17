//! The x30 doc states the Controls encoding and that Controls solve stays Rust-only.
use std::fs;

fn doc() -> String {
    fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/expansion/x30-pumps-and-valves-in-the-solv.md"
    ))
    .unwrap()
}

#[test]
fn the_x30_doc_states_that_controls_solve_stays_rust_only() {
    // Given the x30 doc, when read, then it says Controls solve has no C or wasm export.
    assert!(doc().contains("Controls solve has no C or wasm export"));
}

#[test]
fn the_x30_doc_names_the_three_exports_and_the_encoding() {
    // Given the x30 doc, when read, then each exported method and the record layouts are named.
    let text = doc();
    for word in [
        "rm_fluidnetwork_controls_apply_time",
        "controls_apply_pressure",
        "controlsApplyRules",
        "Flat encoding of controls",
        "simple control",
        "premise",
    ] {
        assert!(text.contains(word), "{word}");
    }
}
