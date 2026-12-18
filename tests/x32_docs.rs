//! The X32 expansion doc lists each new function with its signature.

#[test]
fn x32_doc_lists_every_function() {
    let text = include_str!("../docs/expansion/x32-remaining-inp-sections-pumps.md");
    let names = [
        "inp_pattern_read",
        "inp_curve_read",
        "inp_pump_read",
        "inp_valve_read",
        "inp_times_read",
        "inp_length_factor",
        "inp_diameter_factor",
        "inp_convert_si",
        "inp_write",
        "flow_unit_factor",
    ];
    for name in names {
        assert!(text.contains(&format!("`{name}<T: Float>(")), "{name}");
    }
}
