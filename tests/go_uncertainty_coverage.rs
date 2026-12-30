//! Coverage of the Go uncertainty forms: each function with a `_u` or `_propagate` form in the C
//! header has a `U` and a `Propagate` form in `go/`, or an entry with a reason in `EXCLUDED`.
//! The `_f32` form counts with its f64 form. The test reads the repository sources only.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

const HEADER: &str = include_str!("../capi/include/ricemath_fluid_network_uncertain.h");
const GATE: &str = include_str!("../tools/gate.sh");
const GO_PAGE: &str = include_str!("../docs/go.md");

/// Functions that cannot have a Go uncertainty form: (C name, reason). No entry today.
const EXCLUDED: &[(&str, &str)] = &[];

/// The C names (snake case, no suffix) that have a `_u` or `_propagate` form in the header.
fn header_names(header: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for word in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let rest = word
            .strip_prefix("rm_fluidnetwork_")
            .or_else(|| word.strip_prefix("rm_fluid_network_"));
        let Some(rest) = rest else { continue };
        if !header.contains(&format!("{word}(")) {
            continue;
        }
        // The first suffix that matches wins; the `_f32` form counts with its f64 form.
        for suffix in ["_propagate_f32", "_propagate", "_f32_u", "_u"] {
            if let Some(name) = rest.strip_suffix(suffix) {
                out.insert(name.to_owned());
                break;
            }
        }
    }
    out
}

fn camel(name: &str) -> String {
    name.split('_')
        .map(|p| {
            let mut c = p.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect()
}

/// All non-test Go source text of `dir`.
fn go_source(dir: &Path) -> String {
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("go/ is readable")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.extension().is_some_and(|e| e == "go") && !p.to_string_lossy().ends_with("_test.go")
        })
        .collect();
    files.sort();
    files
        .iter()
        .map(|p| fs::read_to_string(p).expect("go file is readable"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The forms (`NameU`, `NamePropagate`) that the header has and the Go text lacks.
fn missing(header: &str, go: &str) -> Vec<String> {
    let mut out = Vec::new();
    for name in header_names(header) {
        if EXCLUDED.iter().any(|(n, _)| *n == name) {
            continue;
        }
        for form in ["U", "Propagate"] {
            let func = format!("{}{form}", camel(&name));
            if !go.contains(&format!("\nfunc {func}[")) {
                out.push(func);
            }
        }
    }
    out
}

fn go_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("go")
}

// Scenario: coverage passes now.
#[test]
fn coverage_passes_now() {
    let names = header_names(HEADER);
    assert!(names.len() >= 20, "header list too short: {}", names.len());
    assert_eq!(missing(HEADER, &go_source(&go_dir())), Vec::<String>::new());
}

// Scenario: removed form fails the test.
#[test]
fn removed_form_fails_the_test() {
    let go = go_source(&go_dir());
    for func in ["ReynoldsPropagate", "PumpGainU", "TankCmixStepU"] {
        let copy = go.replace(
            &format!("\nfunc {func}["),
            &format!("\nfunc removed{func}["),
        );
        assert_eq!(missing(HEADER, &copy), vec![func.to_owned()]);
    }
}

// Scenario: exclusions have reasons.
#[test]
fn exclusions_have_reasons() {
    for (name, reason) in EXCLUDED {
        let lower = reason.to_lowercase();
        assert!(reason.len() > 10, "{name}: reason too short");
        assert!(!lower.contains("not written"), "{name}: {reason}");
        assert!(!lower.contains("todo"), "{name}: {reason}");
    }
}

// Scenario: gate runs coverage test.
#[test]
fn gate_runs_coverage_test() {
    assert!(GATE.contains("--test go_uncertainty_coverage"));
    assert_eq!(
        GATE.trim_end().lines().last(),
        Some("printf '\\nGATE GREEN\\n'")
    );
}

// Scenario: user page is complete.
#[test]
fn go_page_lists_the_forms_with_examples() {
    for name in header_names(HEADER) {
        assert!(GO_PAGE.contains(&camel(&name)), "docs/go.md names {name}");
    }
    assert!(GO_PAGE.contains("PumpGainU"), "uncertainty example");
    assert!(GO_PAGE.contains("fluidnetwork.PumpGain("), "plain example");
}

/// The change log, joined at run time: it is not in git, and a fresh clone has no joined file.
fn changelog() -> String {
    let out = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "CHANGELOG.md"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run tools/parts.py");
    assert!(
        out.status.success(),
        "tools/parts.py --show CHANGELOG.md failed"
    );
    String::from_utf8(out.stdout).expect("utf-8")
}

// Scenario: changelog has entry.
#[test]
fn changelog_has_go_entry() {
    assert!(
        changelog()
            .lines()
            .any(|l| l.contains("**Go:**") && l.contains("Propagate")),
        "no Go uncertainty line"
    );
}
