//! The X31 expansion doc lists each variable-area tank function with its signature.

#[test]
fn x31_doc_lists_every_function() {
    let text = include_str!("../docs/expansion/x31-water-quality-tank-events-in.md");
    let names = "volume level fill_time step".split(' ');
    let present = names.map(|n| format!("curve_tank_{n}"));
    let built = ["eps_run_curve_euler", "eps_run_curve_trap"].map(String::from);
    for name in present.chain(built) {
        assert!(text.contains(&format!("`{name}<T: Float>(")), "{name}");
    }
}

#[test]
fn x31_doc_lists_every_tank_event_function() {
    let text = include_str!("../docs/expansion/x31-water-quality-tank-events-in.md");
    let names = "tank_event_time_lin curve_event_time_lin curve_event_time_vol tank_event_step_vol";
    for name in names.split(' ') {
        assert!(text.contains(&format!("`{name}<T: Float>(")), "{name}");
    }
    assert!(text.contains("## Tank events"));
}
