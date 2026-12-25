//! Structure of the R uncertain binding: every scenario of `tests/features/fluidnetwork_r.feature` is proved by
//! a `# Scenario:` block of `r/tests/testthat/test-uncertain.R` (the gate runs that file), the C entry point
//! covers each scoped function, and the package adds no Imports entry.

fn scenarios(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix("Scenario: "))
        .collect()
}

#[test]
fn every_feature_scenario_has_an_r_test() {
    let feature = include_str!("features/fluidnetwork_r.feature");
    let tests = include_str!("../r/tests/testthat/test-uncertain.R");
    let names = scenarios(feature);
    assert_eq!(names.len(), 7);
    for name in names {
        assert!(
            tests.contains(&format!("# Scenario: {name}")),
            "no R test for: {name}"
        );
    }
}

#[test]
fn every_scoped_function_reaches_the_c_propagation() {
    let r_code = include_str!("../r/R/uncertain.R");
    let wrapper = format!(
        "{}{}",
        include_str!("../r/R/simple.R"),
        include_str!("../r/R/other.R")
    );
    let c_code = include_str!("../r/src/wrap.c");
    let namespace = include_str!("../r/NAMESPACE");
    for line in r_code
        .lines()
        .filter(|l| l.starts_with("  ") && l.contains(" = c(\""))
    {
        let name = line.trim().split(' ').next().unwrap_or("");
        if !name.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
            continue;
        }
        assert!(
            wrapper.contains(&format!("uncertain_call(\"{name}\"")),
            "R function not routed: {name}"
        );
        assert!(
            c_code.contains(&format!("PR({name},")),
            "C table lacks: {name}"
        );
        assert!(
            namespace.contains(&format!("export({name})")),
            "not exported: {name}"
        );
    }
}

#[test]
fn the_package_adds_no_imports_entry() {
    let description = include_str!("../r/DESCRIPTION");
    assert!(!description.lines().any(|l| l.starts_with("Imports:")));
}
