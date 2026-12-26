//! Coverage of the COBOL test programs against the plain C header.

use std::collections::BTreeSet;
use std::fs;

const HEADER: &str = include_str!("../capi/include/ricemath_fluidnetwork.h");
const REPLAY: &str = include_str!("../cobol/test/replay.cob");
const UNCERTAIN: &str = include_str!("../cobol/copybooks/RMUNCP.cpy");
const MORE: &str = include_str!("../cobol/test/plain_more.cob");
const GATE: &str = include_str!("../tools/gate.sh");

/// Header functions that COBOL cannot call, each with the reason.
const EXEMPT: &[(&str, &str)] = &[
    (
        "gga_solve",
        "it needs a C callback, which a COBOL program cannot give, and it takes C structs by value",
    ),
    (
        "eps_run",
        "it takes four C structs by value, which a COBOL CALL cannot pass",
    ),
    (
        "eps_run_curve_euler",
        "it takes five C structs by value, which a COBOL CALL cannot pass, and the curves need a table of counts that COBOL cannot pass without them",
    ),
    (
        "eps_run_curve_trap",
        "it takes five C structs by value, which a COBOL CALL cannot pass, and the curves need a table of counts that COBOL cannot pass without them",
    ),
    (
        "inp_convert_si",
        "it takes a C struct of slices by value, which a COBOL CALL cannot pass",
    ),
    (
        "inp_write",
        "it takes two C structs by value, which a COBOL CALL cannot pass",
    ),
    (
        "pipe_loss",
        "it takes a C struct (RmLaw) by value, which a COBOL CALL cannot pass",
    ),
    (
        "inp_read",
        "it takes a C struct of slices by value, which a COBOL CALL cannot pass",
    ),
    (
        "check_slices",
        "it takes a C struct of slices by value, which a COBOL CALL cannot pass",
    ),
    (
        "sparse_pcg_solve",
        "it needs a C callback or index arrays of C size_t pairs that a COBOL table does not give",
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

/// Header functions that no COBOL program calls and that have no reasoned exemption.
fn uncovered(header: &str, programs: &[&str], exempt: &[(&str, &str)]) -> Vec<String> {
    header_names(header)
        .into_iter()
        .filter(|n| !n.ends_with("_propagate") && !n.ends_with("_u"))
        .filter(|n| {
            let call = format!("\"rm_fluidnetwork_{n}\"");
            let twin = format!("\"rm_fluidnetwork_{n}_propagate\"");
            !programs
                .iter()
                .any(|p| p.contains(&call) || p.contains(&twin))
                && !exempt.iter().any(|(e, _)| e == n)
        })
        .collect()
}

#[test]
fn every_plain_function_is_covered() {
    assert!(header_names(HEADER).len() >= 60);
    let found = uncovered(HEADER, &[REPLAY, MORE, UNCERTAIN], EXEMPT);
    // The functions that replay.cob does not call and that the C header lists but the programs
    // of other rows cover are none: the list must be empty.
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn removed_function_fails_the_test_and_is_named() {
    let dir = std::env::temp_dir().join(format!("cobol_plain_coverage_{}", std::process::id()));
    assert!(fs::create_dir_all(&dir).is_ok());
    let copy = dir.join("plain_more.cob");
    let kept: Vec<&str> = MORE
        .lines()
        .filter(|l| !l.contains("\"rm_fluidnetwork_node_mix\""))
        .collect();
    assert!(fs::write(&copy, kept.join("\n")).is_ok());
    let read = fs::read_to_string(&copy).unwrap_or_default();
    let lost = uncovered(HEADER, &[REPLAY, &read, UNCERTAIN], EXEMPT);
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
fn gate_builds_and_runs_the_program() {
    assert!(GATE.contains("cobol/test/plain_more.cob"));
    assert!(GATE.contains("--test cobol_plain_coverage"));
}
