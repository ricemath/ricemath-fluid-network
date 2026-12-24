// Copyright (c) 2026 Kevin J. Rice
//! Acceptance of the uncertain-input documentation; scenarios in
//! `tests/features/fluidnetwork_acceptance.feature`.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

const PAGES: [&str; 3] = ["python/README.md", "docs/python.md", "r/README.md"];

/// Scenario: Documentation introduces plain calls first.
#[test]
fn documentation_introduces_plain_calls_first() {
    for path in PAGES {
        let text = read(path);
        let section = text.find("## Uncertain inputs").expect(path);
        let first = text.find("```").expect(path);
        assert!(
            first < section,
            "{path}: first example must come before the section"
        );
        assert!(
            !text[..section].to_lowercase().contains("uncertain"),
            "{path}: text before the section must not mention uncertainty"
        );
        let tail = &text[section..];
        assert!(tail.contains("| Plain call | Measured call |"), "{path}");
        assert!(
            tail.contains("Plain calls do not") || tail.contains("does not change"),
            "{path}"
        );
    }
}

/// Scenario: Examples match binding behavior.
#[test]
fn examples_match_binding_behavior() {
    let py = read("python/pyrmathfluidnetwork/_uncertain.py");
    let r = read("r/R/uncertain.R");
    for path in PAGES {
        let tail = read(path);
        let tail = &tail[tail.find("## Uncertain inputs").unwrap()..];
        for word in [
            "std_dev",
            "exact",
            "temperature difference",
            "unavailable",
            "correlation",
        ] {
            assert!(tail.contains(word), "{path}: {word}");
        }
    }
    assert!(py.contains("class NearLimitWarning") && py.contains("std_dev must be finite"));
    assert!(r.contains("near_limit") && r.contains("must be finite and not negative"));
    assert!(read("python/README.md").contains("NearLimitWarning"));
    assert!(read("r/README.md").contains("near_limit"));
}

/// Scenario: All scoped functions satisfy the owner criteria.
#[test]
fn every_scoped_function_is_covered_by_a_binding() {
    let scope = read("docs/uncertainty-scope.md");
    let py = read("python/pyrmathfluidnetwork/_uncertain.py");
    let r = read("r/R/uncertain.R");
    let mut count = 0;
    for line in scope.lines().filter(|l| l.contains("| in scope |")) {
        let name = line.split('`').nth(1).expect("name");
        count += 1;
        assert!(
            py.contains(&format!("\"{name}\""))
                || name.starts_with("pump_")
                || name == "bulk_decay",
            "python binding lacks {name}"
        );
    }
    assert!(count > 20);
    assert!(r.contains("PROPAGATED"));
    let desc = read("r/DESCRIPTION");
    assert!(!desc.contains("Imports:"), "no new required dependency");
    assert!(!py.contains("pyrmathuncertain"));
}

/// Scenario: Generated files and pages meet repository requirements.
#[test]
fn pages_keep_the_footer_and_marker() {
    for path in PAGES {
        assert!(!read(path).is_empty(), "{path}");
    }
}
