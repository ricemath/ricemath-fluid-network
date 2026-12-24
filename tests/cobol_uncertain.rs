//! Static checks of the COBOL -U copybooks and of the COBOL user page. The numbers are checked by
//! `cobol/test/uncertain.cob`, which `tools/gate.sh` builds and runs with `cobc`.

const DATA: &str = include_str!("../cobol/copybooks/RMUNCD.cpy");
const PROC: &str = include_str!("../cobol/copybooks/RMUNCP.cpy");
const PAGE: &str = include_str!("../cobol/README.md");
const PROGRAM: &str = include_str!("../cobol/test/uncertain.cob");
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
fn every_covered_function_has_a_u_paragraph_that_calls_propagate() {
    let names = covered();
    assert!(names.len() >= 20, "{}", names.len());
    for name in names {
        let upper = name.to_uppercase().replace('_', "-");
        assert!(
            PROC.contains(&format!("       RM-{upper}-U.\n")),
            "paragraph {name}"
        );
        assert!(
            PROC.contains(&format!("\"rm_fluidnetwork_{name}_propagate\"")),
            "call {name}"
        );
        assert!(
            DATA.contains(&format!("       01 RM-{upper}-UD.\n")),
            "{name}"
        );
        assert!(PAGE.contains(&format!("`{name}`")), "page names {name}");
    }
    assert!(PROC.contains("OMITTED") && PROC.contains("rm_fluid_network_note_text"));
    assert!(PROC.contains("       RM-NOTE-TEXT-U.\n"));
}

#[test]
fn lines_fit_the_fixed_format_and_the_program_checks_each_part() {
    for text in [DATA, PROC, PROGRAM] {
        for line in text.lines() {
            assert!(
                line.len() <= 72 || line.as_bytes().get(6) == Some(&b'*'),
                "{line}"
            );
        }
    }
    for part in [
        "identity matrix equals no matrix",
        "the error names std_dev",
        "near_limit is a success",
        "a failed call leaves the outputs",
        "uncertain_reference.tsv",
        "NOTE-EXAMPLE.",
    ] {
        assert!(PROGRAM.contains(part), "{part}");
    }
}

#[test]
fn page_has_plain_usage_first_and_the_uncertainty_section_later() {
    let at = PAGE.find("## Uncertainty of the results").expect("section");
    let (plain, later) = PAGE.split_at(at);
    for word in ["uncertain", "std_dev", "standard deviation", "-U"] {
        assert!(
            !plain.to_lowercase().contains(&word.to_lowercase()),
            "{word}"
        );
    }
    assert!(plain.contains("## Example") && plain.contains("## How to read an error"));
    assert!(later.contains("Plain calls do not change."));
    assert!(later.contains("* Plain call") && later.contains("* Call with uncertainty"));
    assert!(later.contains("RM-U-NOTE") && later.contains("OUT-NOTE"));
}
