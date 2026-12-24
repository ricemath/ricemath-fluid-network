//! Static checks of the Fortran measured calls and of the Fortran user page. The numbers are checked by
//! `fortran/test/uncertain.f90`, which `tools/gate.sh` builds and runs with `fpm test`.

const MODULE: &str = include_str!("../fortran/src/ricemath_fluidnetwork.f90");
const PAGE: &str = include_str!("../fortran/README.md");
const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");
const UNCERTAIN_HEADER: &str = include_str!("../capi/include/ricemath_fluid_network_uncertain.h");

/// The functions in scope that have a C propagate function.
fn covered() -> Vec<String> {
    SCOPE
        .lines()
        .filter(|l| l.contains("| in scope |"))
        .filter_map(|l| l.split('`').nth(1))
        .filter(|n| UNCERTAIN_HEADER.contains(&format!("rm_fluidnetwork_{n}_propagate(")))
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_covered_function_has_a_generic_with_the_measured_procedure() {
    let names = covered();
    assert!(names.len() >= 20, "{}", names.len());
    for name in names {
        for suffix in ["", "_f32"] {
            let full = format!("rm_fluidnetwork_{name}{suffix}");
            assert!(
                MODULE.contains(&format!("  interface {full}\n    procedure {full}\n    module procedure {full}_measured\n")),
                "generic of {full}"
            );
            assert!(
                MODULE.contains(&format!("function {full}_measured(")),
                "{full}"
            );
            let call = format!("rm_fluidnetwork_{name}_propagate{suffix}(v, s, cp");
            assert!(MODULE.contains(&call), "{call}");
            assert!(
                MODULE.contains(&format!("bind(c, name='{full}')")),
                "plain {full}"
            );
        }
        assert!(
            MODULE.contains(&format!("rm_fluidnetwork_{name}_inputs(")),
            "{name}"
        );
    }
}

#[test]
fn measured_types_and_note_helpers_exist() {
    for text in [
        "type, bind(c) :: RmMeasured\n",
        "type, bind(c) :: RmMeasuredOut\n",
        "type, bind(c) :: RmMeasured_f32\n",
        "type, bind(c) :: RmMeasuredOut_f32\n",
        "function rm_note_kind(note)",
        "function rm_note_input(note)",
        "function rm_note_text(note, names)",
        "bind(c, name='rm_fluid_network_note_text')",
        "RM_FLUID_NETWORK_NOTE_NEAR_LIMIT = 1",
    ] {
        assert!(MODULE.contains(text), "{text}");
    }
    assert!(MODULE.contains("corr(:,:)") && MODULE.contains("grad(:,:)"));
}

#[test]
fn page_has_plain_usage_first_and_the_uncertainty_section_later() {
    let at = PAGE.find("## Uncertainty of the results").expect("section");
    let (plain, later) = PAGE.split_at(at);
    for word in ["uncertain", "std_dev", "RmMeasured", "standard deviation"] {
        assert!(
            !plain.to_lowercase().contains(&word.to_lowercase()),
            "{word}"
        );
    }
    assert!(plain.contains("## Example") && plain.contains("## Functions"));
    assert!(later.contains("Plain calls do not change."));
    assert!(later.contains("! Plain call") && later.contains("! Measured call"));
    for word in [
        "rm_note_text",
        "rm_note_kind",
        "rm_note_input",
        "near_limit",
        "unavailable",
        "corr",
        "grad",
    ] {
        assert!(later.contains(word), "{word}");
    }
}
