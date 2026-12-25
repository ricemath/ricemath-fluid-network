//! Coverage of the Ada uncertainty forms. Each function of the optional C uncertainty header that
//! has a `_u` or `_propagate` form (the `_f32` form counts with its f64 form) needs a same-name
//! overload in `ada/src`, or an entry with a reason in `NO_ADA_FORM`. The test reads the header and
//! the Ada specs only.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const PREFIX: &str = "rm_fluidnetwork_";

/// Functions that cannot have an Ada overload, each with its reason.
const NO_ADA_FORM: [(&str, &str); 7] = [
    ("reynolds", PLAIN_MISSING),
    ("darcy_friction_factor", PLAIN_MISSING),
    ("churchill_friction_factor", PLAIN_MISSING),
    ("colebrook_friction_factor", PLAIN_MISSING),
    ("haaland_friction_factor", PLAIN_MISSING),
    ("darcy_weisbach_loss", PLAIN_MISSING),
    ("darcy_weisbach_loss_cw", PLAIN_MISSING),
];

const PLAIN_MISSING: &str = "the Ada package has the plain form (package `Darcy`, `Law_Variants`), but the \
    uncertain overload is a separate task row: it must give the bits of the plain result \
    (docs/ada.md, section Uncertain forms)";

/// Base names of the functions with a `_u` or `_propagate` form in the header text.
fn header_bases(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = word.strip_prefix(PREFIX) else {
            continue;
        };
        let rest = rest.strip_suffix("_f32").unwrap_or(rest);
        for ending in ["_propagate", "_u"] {
            if let Some(base) = rest.strip_suffix(ending) {
                out.insert(base.to_string());
            }
        }
    }
    out
}

/// Lower-case names of the functions declared in the Ada spec text.
fn ada_names(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in text.lines() {
        let mut words = line.split_whitespace();
        if words.next() == Some("function") {
            if let Some(name) = words.next() {
                out.insert(name.trim_end_matches('(').to_ascii_lowercase());
            }
        }
    }
    out
}

/// Functions that have neither an Ada name nor a reasoned exemption.
fn uncovered(
    bases: &BTreeSet<String>,
    names: &BTreeSet<String>,
    exempt: &[(&str, &str)],
) -> Vec<String> {
    bases
        .iter()
        .filter(|b| !names.contains(*b) && !exempt.iter().any(|(n, _)| n == b))
        .cloned()
        .collect()
}

fn real_inputs() -> (BTreeSet<String>, BTreeSet<String>) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let header = fs::read_to_string(root.join("capi/include/ricemath_fluid_network_uncertain.h"))
        .unwrap_or_default();
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(root.join("ada/src"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let path = entry.path();
        if path
            .file_name()
            .is_some_and(|n| n == "ricemath_fluid_network-uncertain.ads")
        {
            names.extend(ada_names(&fs::read_to_string(&path).unwrap_or_default()));
        }
    }
    (header_bases(&header), names)
}

/// Scenario: coverage passes.
#[test]
fn coverage_passes() {
    let (bases, names) = real_inputs();
    assert!(
        bases.len() >= 20,
        "header read failed: {} functions",
        bases.len()
    );
    assert!(names.contains("minor_loss"), "ada read failed");
    assert_eq!(
        uncovered(&bases, &names, &NO_ADA_FORM),
        Vec::<String>::new()
    );
}

/// Scenario: coverage fails on removal.
#[test]
fn coverage_fails_on_removal() {
    let (bases, mut names) = real_inputs();
    assert!(names.remove("hazen_williams_loss"));
    let missing = uncovered(&bases, &names, &NO_ADA_FORM);
    assert_eq!(missing, vec!["hazen_williams_loss".to_string()]);
}

/// A fake header and fake name list: the `_f32` form counts with its f64 form.
#[test]
fn coverage_reads_both_endings_and_f32() {
    let bases = header_bases(
        "int rm_fluidnetwork_aa_u_f32(x); rm_fluidnetwork_bb_propagate(y); rm_fluidnetwork_cc(z);",
    );
    assert_eq!(bases.len(), 2);
    let names = ada_names("   function Aa (X : Real)\n   function Bb\n");
    assert_eq!(uncovered(&bases, &names, &[]), Vec::<String>::new());
    let names = ada_names("   function Aa\n");
    assert_eq!(uncovered(&bases, &names, &[]), vec!["bb".to_string()]);
}

/// Scenario: reasons required.
#[test]
fn reasons_required() {
    for (name, reason) in NO_ADA_FORM {
        let low = reason.to_ascii_lowercase();
        assert!(reason.len() > 20, "{name}: reason too short");
        assert!(
            !low.contains("not written") && !low.contains("not yet"),
            "{name}: {reason}"
        );
    }
    let (bases, names) = real_inputs();
    for (name, _) in NO_ADA_FORM {
        assert!(bases.contains(name), "{name} is not in the header");
        assert!(
            !names.contains(name),
            "{name} has an Ada form: remove it from the list"
        );
    }
}
