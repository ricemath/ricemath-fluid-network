//! Given the guide page `docs/guide/numbers-with-an-uncertainty.md`, verify that its Rust example
//! is the code that runs here, that its output is the printed output, and that the page order holds.

use ricemath_fluid_network::{
    Error, Measured, UncertainError, hazen_williams_loss, hazen_williams_loss_u,
};

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
const README: &str = include_str!("../README.md");
const SOURCE: &str = include_str!("uncertainty_guide.rs");

// example guide_plain begins
fn plain_call() -> Result<String, Error> {
    let [h, slope] = hazen_williams_loss(0.1_f64, 1000.0, 0.3, 130.0)?;
    Ok(format!(
        "head loss = {h:.3} m\nslope = {slope:.1} m per m^3/s"
    ))
}
// example guide_plain ends

// example guide_uncertain begins
fn uncertain_call() -> Result<String, UncertainError> {
    let [h, slope] = hazen_williams_loss_u(
        Measured::new(0.1_f64, 0.005)?, // flow and its std_dev
        Measured::exact(1000.0),
        Measured::new(0.3, 0.003)?, // diameter and its std_dev
        Measured::new(130.0, 5.0)?, // C and its std_dev
    )?;
    let Some(h) = h.available() else {
        return Ok(String::from("head loss is unavailable"));
    };
    let mut lines = vec![format!("head loss = {:.3} +/- {:.3} m", h.value, h.std_dev)];
    if let Some(w) = h.warning {
        lines.push(format!("warning: {w}"));
    }
    lines.push(match slope.available() {
        Some(s) => format!("slope = {:.1} +/- {:.1}", s.value, s.std_dev),
        None => String::from("slope is unavailable"),
    });
    Ok(lines.join("\n"))
}
// example guide_uncertain ends

/// Give the text of the fenced block that follows `marker` in `text`.
fn block_after<'a>(text: &'a str, marker: &str) -> &'a str {
    let at = text.find(marker).unwrap_or_else(|| panic!("no {marker}"));
    let rest = &text[at + marker.len()..];
    let rest = &rest[rest.find("```").unwrap() + 3..];
    let body = &rest[rest.find('\n').unwrap() + 1..];
    body[..body.find("```").unwrap()].trim_end_matches('\n')
}

/// Give the source lines between the markers of an example, as the page shows them.
fn example_source(name: &str) -> String {
    let begin = format!("// example {name} begins\n");
    let end = format!("// example {name} ends");
    let from = SOURCE.find(&begin).unwrap() + begin.len();
    let to = SOURCE[from..].find(&end).unwrap() + from;
    SOURCE[from..to].trim_end_matches('\n').to_string()
}

#[test]
fn given_the_page_when_the_plain_example_runs_then_its_output_is_on_the_page() {
    assert_eq!(
        block_after(PAGE, "<!-- output guide_plain -->"),
        plain_call().unwrap()
    );
}

#[test]
fn given_the_page_when_the_uncertain_example_runs_then_its_output_is_on_the_page() {
    assert_eq!(
        block_after(PAGE, "<!-- output guide_uncertain -->"),
        uncertain_call().unwrap()
    );
}

#[test]
fn given_the_page_when_comparing_code_then_the_blocks_are_the_tested_code() {
    for name in ["guide_plain", "guide_uncertain"] {
        let shown = block_after(PAGE, &format!("<!-- code {name} -->"));
        assert_eq!(shown, example_source(name), "{name}");
    }
}

#[test]
fn given_the_page_when_reading_headings_then_nothing_changes_is_second() {
    let heads: Vec<&str> = PAGE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(
        heads[1], "## Without uncertainty nothing changes",
        "{heads:?}"
    );
    for want in [
        "## Warnings",
        "## An output that is unavailable",
        "## Linked inputs",
        "## The method is first order",
    ] {
        assert!(heads.contains(&want), "{want}");
    }
}

#[test]
fn given_the_plain_result_when_the_uncertain_call_runs_then_the_value_has_the_same_bits() {
    let [plain, _] = hazen_williams_loss(0.1_f64, 1000.0, 0.3, 130.0).unwrap();
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let [h, _] =
        hazen_williams_loss_u(m(0.1, 0.005), m(1000.0, 0.0), m(0.3, 0.003), m(130.0, 5.0)).unwrap();
    assert_eq!(h.available().unwrap().value.to_bits(), plain.to_bits());
}

#[test]
fn given_the_readme_when_reading_then_the_plain_call_comes_before_the_uncertain_section() {
    let section = README
        .find("\n## Numbers with an uncertainty\n")
        .expect("section");
    let quick = README.find("\n## Quick start\n").unwrap();
    assert!(quick < section);
    assert!(!README[..section].to_lowercase().contains("uncertain"));
    let body = &README[section + 1..];
    let end = body[3..].find("\n## ").map_or(body.len(), |i| i + 3);
    let lines = body[..end].lines().filter(|l| !l.trim().is_empty()).count();
    assert!((5..=14).contains(&lines), "{lines}");
    assert!(body[..end].contains("docs/guide/numbers-with-an-uncertainty.md"));
}

#[test]
fn given_the_guide_index_when_reading_then_it_links_the_page() {
    let index = include_str!("../docs/guide/index.md");
    assert!(index.contains("(numbers-with-an-uncertainty.md)"));
}
