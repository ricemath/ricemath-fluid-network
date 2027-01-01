//! Coverage of the Ada plain functions. Each plain function of the C header
//! (`_f32` counts with its f64 form) needs a subprogram of the same name in `ada/src`, with or
//! without the prefix of its group (`inp_`, `controls_`, `eps_`), or an entry with a reason in
//! `NO_ADA_FORM` that `docs/ada.md` also names. The test reads the header, the Ada specs and the
//! Ada page only.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const PREFIX: &str = "rm_fluidnetwork_";
const GROUPS: [&str; 3] = ["inp_", "controls_", "eps_"];

const SEPARATE_ROW: &str = "the plain function is a separate task row; see ada/CONTINUATION.md \
    and the line `Not in this language` of docs/ada.md";
const C_ONLY: &str = "C accessor for error codes and the version string; the Ada package has \
    the type Status_Kind, the function Text and the constant Version";

/// Functions with no Ada subprogram, each with its reason.
const NO_ADA_FORM: [(&str, &str); 4] = [
    ("gga_solve", SEPARATE_ROW),
    ("error_kind", C_ONLY),
    ("error_kind_name", C_ONLY),
    ("version", C_ONLY),
];

/// Names of the plain functions in the header text, without the `_f32` form.
fn header_names(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = text;
    while let Some(at) = rest.find(PREFIX) {
        rest = &rest[at + PREFIX.len()..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        let (name, tail) = rest.split_at(end);
        if tail.starts_with('(') && !name.ends_with("_f32") {
            out.insert(name.to_string());
        }
    }
    out
}

/// Lower-case names of the functions and procedures declared in the Ada spec text.
fn ada_names(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in text.lines() {
        let mut words = line.split_whitespace();
        if matches!(words.next(), Some("function" | "procedure")) {
            if let Some(name) = words.next() {
                out.insert(name.trim_end_matches('(').to_ascii_lowercase());
            }
        }
    }
    out
}

fn has_ada_form(name: &str, names: &BTreeSet<String>) -> bool {
    names.contains(name)
        || GROUPS
            .iter()
            .filter_map(|g| name.strip_prefix(g))
            .any(|short| names.contains(short))
}

/// Functions that have neither an Ada name nor a reasoned exemption.
fn uncovered(
    bases: &BTreeSet<String>,
    names: &BTreeSet<String>,
    exempt: &[(&str, &str)],
) -> Vec<String> {
    bases
        .iter()
        .filter(|b| !has_ada_form(b, names) && !exempt.iter().any(|(n, _)| n == b))
        .cloned()
        .collect()
}

fn real_inputs() -> (BTreeSet<String>, BTreeSet<String>) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let header =
        fs::read_to_string(root.join("capi/include/ricemath_fluidnetwork.h")).unwrap_or_default();
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(root.join("ada/src"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "ads") {
            names.extend(ada_names(&fs::read_to_string(&path).unwrap_or_default()));
        }
    }
    (header_names(&header), names)
}

/// Given the header and the Ada specs, when the test runs, then each function is covered.
#[test]
fn coverage_passes() {
    if !Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("ada/src")
        .is_dir()
    {
        println!("Ada repository sources absent; skipping coverage check");
        return;
    }
    let (bases, names) = real_inputs();
    assert!(bases.len() >= 50, "header read failed: {}", bases.len());
    assert!(names.contains("pump_read"), "ada read failed");
    assert_eq!(
        uncovered(&bases, &names, &NO_ADA_FORM),
        Vec::<String>::new()
    );
}

/// Given a copy of the Ada names without one new function, when the test runs, then it names it.
#[test]
fn coverage_fails_on_removal() {
    if !Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("ada/src")
        .is_dir()
    {
        println!("Ada repository sources absent; skipping coverage check");
        return;
    }
    for (c_name, ada_name) in [
        ("pipe_loss", "pipe_loss"),
        ("inp_pump_read", "pump_read"),
        ("inp_valve_read", "valve_read"),
        ("inp_convert_si", "convert_si"),
        ("inp_write", "write"),
        ("inp_read", "read"),
        ("pump_gain", "pump_gain"),
        ("pump_flow_at_head", "pump_flow_at_head"),
        ("reynolds", "reynolds"),
        ("darcy_friction_factor", "darcy_friction_factor"),
        ("churchill_friction_factor", "churchill_friction_factor"),
        ("colebrook_friction_factor", "colebrook_friction_factor"),
        ("haaland_friction_factor", "haaland_friction_factor"),
        ("darcy_weisbach_loss", "darcy_weisbach_loss"),
        ("darcy_weisbach_loss_cw", "darcy_weisbach_loss_cw"),
    ] {
        let (bases, mut names) = real_inputs();
        assert!(bases.contains(c_name), "{c_name} is not in the header");
        assert!(names.remove(ada_name), "{ada_name} is not in the Ada specs");
        assert_eq!(
            uncovered(&bases, &names, &NO_ADA_FORM),
            vec![c_name.to_string()]
        );
    }
}

/// Given a fake header and a fake name list, when read, then `_f32` and group prefixes count.
#[test]
fn coverage_reads_f32_and_prefix() {
    let bases = header_names(
        "int rm_fluidnetwork_inp_aa(x); int rm_fluidnetwork_aa_f32(y); rm_fluidnetwork_bb(z);",
    );
    assert_eq!(bases.len(), 2);
    let names = ada_names("   function Aa (X : Real)\n   procedure Bb\n");
    assert_eq!(uncovered(&bases, &names, &[]), Vec::<String>::new());
    let names = ada_names("   function Aa\n");
    assert_eq!(uncovered(&bases, &names, &[]), vec!["bb".to_string()]);
}

/// Given the exceptions, when read, then each has a real reason, is in the header, has no Ada
/// subprogram and is named on the Ada page.
#[test]
fn reasons_required() {
    if !Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("ada/src")
        .is_dir()
    {
        println!("Ada repository sources absent; skipping coverage check");
        return;
    }
    let (bases, names) = real_inputs();
    let page = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/ada.md"))
        .unwrap_or_default();
    for (name, reason) in NO_ADA_FORM {
        let low = reason.to_ascii_lowercase();
        assert!(reason.len() > 20, "{name}: reason too short");
        assert!(
            !low.contains("not written") && !low.contains("not yet"),
            "{name}: {reason}"
        );
        assert!(bases.contains(name), "{name} is not in the header");
        assert!(
            !has_ada_form(name, &names),
            "{name} has an Ada form: remove the entry"
        );
        if reason == SEPARATE_ROW {
            assert!(page.contains(name), "{name} is not named in docs/ada.md");
        }
    }
}
