//! Given the remaining uncertainty marks, when checked, then every named row is resolved.
#![cfg(test)]

#[test]
fn named_functions_have_no_unfinished_uncertainty_reason() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        eprintln!("number-form lists are absent in the unpacked package");
        return;
    }
    for (module, name) in [
        ("eps", "eps_run"),
        ("eps_curve", "eps_run_curve_euler"),
        ("eps_curve", "eps_run_curve_trap"),
        ("inp", "inp_read"),
        ("inp_sections", "inp_convert_si"),
        ("inp_sections", "inp_curve_read"),
        ("inp_sections", "inp_write"),
        ("model", "check_slices"),
        ("pump", "pump_curve_three_points"),
        ("quality", "node_mix"),
        ("tank", "tank_area"),
    ] {
        let text =
            std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        let mut rows = text.lines();
        let reason = rows
            .next()
            .unwrap()
            .split('\t')
            .position(|c| c == "reason")
            .unwrap();
        let row = rows
            .find(|row| row.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: missing row"));
        assert!(
            !row.split('\t').nth(reason).unwrap().contains("to do"),
            "{module}::{name}: {row}"
        );
    }
}
