//! Coverage of the Excel XLL `_U` worksheet functions against the C header.
//! Coverage of the Excel XLL `_U` worksheet functions against the C header.

use std::collections::BTreeSet;
use std::fs;

const HEADER: &str = include_str!("../capi/include/ricemath_fluid_network_uncertain.h");
const LIST: &str = include_str!("../excel-xll/src/udf_u_list.h");
const GATE: &str = include_str!("../tools/gate.sh");

/// Functions with an uncertainty form in the C header that have no `_U` worksheet function, each with
/// the reason. The list is empty: every function of the header has its form.
const EXEMPT: &[(&str, &str)] = &[];

/// Base names of the functions that the header gives an uncertainty form (`_u` or `_propagate`).
/// The `_f32` form counts with its `f64` form.
fn header_names(header: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for word in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let rest = word
            .strip_prefix("rm_fluid_network_")
            .or_else(|| word.strip_prefix("rm_fluidnetwork_"));
        let Some(rest) = rest else { continue };
        let base = if let Some(b) = rest.strip_suffix("_u") {
            b
        } else if let Some(b) = rest.strip_suffix("_propagate") {
            b
        } else if let Some(b) = rest.strip_suffix("_propagate_f32") {
            b
        } else {
            continue;
        };
        out.insert(base.strip_suffix("_f32").unwrap_or(base).to_owned());
    }
    out
}

/// Names that the XLL list registers.
fn list_names(list: &str) -> BTreeSet<String> {
    list.lines()
        .filter_map(|l| l.strip_prefix("UDFU("))
        .filter_map(|l| l.split(',').next())
        .map(str::to_owned)
        .collect()
}

/// Header functions with no `_U` form and no reasoned exemption.
fn uncovered(header: &str, list: &str, exempt: &[(&str, &str)]) -> Vec<String> {
    let have = list_names(list);
    header_names(header)
        .into_iter()
        .filter(|n| !have.contains(n) && !exempt.iter().any(|(e, _)| e == n))
        .collect()
}

#[test]
fn every_uncertain_function_is_covered() {
    let names = header_names(HEADER);
    assert!(names.len() >= 22, "header names read: {}", names.len());
    assert_eq!(uncovered(HEADER, LIST, EXEMPT), Vec::<String>::new());
}

#[test]
fn removed_form_fails_the_test() {
    let dir = std::env::temp_dir().join(format!("xll_coverage_{}", std::process::id()));
    assert!(fs::create_dir_all(&dir).is_ok());
    let copy = dir.join("udf_u_list.h");
    let kept: Vec<&str> = LIST
        .lines()
        .filter(|l| !l.starts_with("UDFU(pump_gain,"))
        .collect();
    let cut = kept.join("\n");
    assert!(fs::write(&copy, &cut).is_ok());
    let read = fs::read_to_string(&copy).unwrap_or_default();
    let lost = uncovered(HEADER, &read, EXEMPT);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(lost, vec!["pump_gain".to_owned()]);
}

#[test]
fn exemptions_have_reasons() {
    let header = header_names(HEADER);
    for (name, reason) in EXEMPT {
        assert!(header.contains(*name), "{name} is not in the header");
        let r = reason.trim().to_lowercase();
        assert!(!r.is_empty() && !r.contains("not written yet"), "{name}");
    }
}

#[test]
fn gate_runs_the_coverage_test() {
    assert!(GATE.contains("--test xll_coverage"));
    assert!(
        GATE.trim_end().ends_with("GATE GREEN\\n'"),
        "last gate line"
    );
}
