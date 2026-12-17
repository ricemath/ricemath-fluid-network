//! The X31 expansion doc lists each variable-area tank item with a status and a signature.

#[test]
fn x31_doc_lists_every_function() {
    let text = include_str!("../docs/expansion/x31-water-quality-tank-events-in.md");
    for name in [
        "curve_tank_volume",
        "curve_tank_level",
        "curve_tank_fill_time",
        "curve_tank_step",
        "curve_tank_step_euler",
        "curve_tank_step_trap",
        "eps_run_curve_euler",
        "eps_run_curve_trap",
    ] {
        assert!(
            text.contains(&format!("`{name}<T: Float>(")),
            "no signature for {name}"
        );
    }
    for line in text.lines().filter(|l| l.starts_with("- **")) {
        assert!(
            ["already present", "built", "left out"]
                .iter()
                .any(|s| line.contains(s)),
            "no status: {line}"
        );
    }
}
