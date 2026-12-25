//! Coverage of the Excel XLL worksheet functions against the plain C header.

use std::collections::BTreeSet;
use std::fs;

const HEADER: &str = include_str!("../capi/include/ricemath_fluidnetwork.h");
const LIST: &str = include_str!("../excel-xll/src/udf_list.h");
const LIST_U: &str = include_str!("../excel-xll/src/udf_u_list.h");
const GATE: &str = include_str!("../tools/gate.sh");

/// Header functions with no worksheet function of their own name, each with the reason.
const EXEMPT: &[(&str, &str)] = &[
    (
        "eps_run_curve_euler",
        "it takes C structs by value, which a worksheet cell cannot give; it is a separate task row",
    ),
    (
        "eps_run_curve_trap",
        "it takes C structs by value, which a worksheet cell cannot give; it is a separate task row",
    ),
    (
        "gga_solve",
        "it needs a C callback, which a worksheet cell cannot give",
    ),
    (
        "sparse_pcg_solve",
        "it needs index arrays of whole numbers and work buffers, which a worksheet range does not hold",
    ),
    (
        "error_kind",
        "library information about an error code, not a calculation",
    ),
    (
        "error_kind_name",
        "library information about an error code, not a calculation",
    ),
    ("version", "library information, not a calculation"),
];

/// Names of the C functions without the prefix; the `_f32` twins count with their `f64` form.
fn header_names(header: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for word in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        if let Some(rest) = word.strip_prefix("rm_fluidnetwork_") {
            if !rest.is_empty() {
                out.insert(rest.strip_suffix("_f32").unwrap_or(rest).to_owned());
            }
        }
    }
    out
}

/// Names of the worksheet functions in a list file for the given macro.
fn list_names(list: &str, prefix: &str) -> BTreeSet<String> {
    list.lines()
        .filter_map(|l| l.strip_prefix(prefix))
        .filter_map(|l| l.split(',').next())
        .map(str::to_owned)
        .collect()
}

/// Header functions that no list has (a `_U` twin counts) and that have no reasoned exemption.
fn uncovered(header: &str, list: &str, list_u: &str, exempt: &[(&str, &str)]) -> Vec<String> {
    let plain = list_names(list, "UDF(");
    let twins = list_names(list_u, "UDFU(");
    header_names(header)
        .into_iter()
        .filter(|n| {
            // The helper names of the header that are not calculations carry the `_propagate` or `_u` suffix.
            !n.ends_with("_propagate") && !n.ends_with("_u") && !n.starts_with("error_")
        })
        .filter(|n| !plain.contains(n) && !twins.contains(n) && !exempt.iter().any(|(e, _)| e == n))
        .collect()
}

#[test]
fn every_plain_function_is_covered() {
    assert!(header_names(HEADER).len() >= 60);
    assert_eq!(
        uncovered(HEADER, LIST, LIST_U, EXEMPT),
        Vec::<String>::new()
    );
}

#[test]
fn removed_function_fails_the_test_and_is_named() {
    let dir = std::env::temp_dir().join(format!("xll_plain_coverage_{}", std::process::id()));
    assert!(fs::create_dir_all(&dir).is_ok());
    let copy = dir.join("udf_list.h");
    let kept: Vec<&str> = LIST
        .lines()
        .filter(|l| !l.starts_with("UDF(node_mix,"))
        .collect();
    assert!(fs::write(&copy, kept.join("\n")).is_ok());
    let read = fs::read_to_string(&copy).unwrap_or_default();
    let lost = uncovered(HEADER, &read, LIST_U, EXEMPT);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(lost, vec!["node_mix".to_owned()]);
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
fn gate_runs_the_plain_coverage_test() {
    assert!(GATE.contains("--test xll_plain_coverage"));
}
