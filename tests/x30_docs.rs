//! The X30 expansion doc lists each pump and valve item as built, already present or left out.

#[test]
fn x30_doc_lists_every_item_with_a_status() {
    let text = include_str!("../docs/expansion/x30-pumps-and-valves-in-the-solv.md");
    for item in [
        "pump",
        "check valve",
        "PRV",
        "PSV",
        "FCV",
        "TCV",
        "shutoff",
        "emitter",
        "PDD",
        "controls",
        "rules",
    ] {
        let line = text
            .lines()
            .find(|l| l.starts_with("- **") && l.contains(item))
            .unwrap_or_else(|| panic!("item missing: {item}"));
        assert!(
            line.contains("already present") || line.contains("left out") || line.contains("built"),
            "no status for {item}"
        );
    }
    assert!(text.contains("src/pump.rs"));
    assert!(text.contains("src/minor.rs"));
}
