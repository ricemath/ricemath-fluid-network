//! Given README.md as the crate page, verify that it starts with user text and holds no repository-work text.

const README: &str = include_str!("../README.md");

/// Gives the byte offset of a line that equals `heading`.
fn heading_at(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end_matches(['\n', '\r']) == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn given_readme_when_reading_first_line_then_it_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-fluid-network"));
}

#[test]
fn given_readme_when_reading_intro_then_it_describes_the_calculation() {
    let intro = README
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty() && !line.starts_with("**Languages:**"))
        .unwrap();
    assert!(
        !intro.starts_with('#') && !intro.starts_with("<!--"),
        "{intro}"
    );
    assert!(intro.contains("calculates"), "{intro}");
}

#[test]
fn given_readme_when_reading_headings_then_sections_are_in_the_page_order() {
    let mut last = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = heading_at(heading).unwrap_or_else(|| panic!("{heading}"));
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    let languages = README.find("**Languages:**").expect("Languages line");
    let install = heading_at("## Install").unwrap();
    assert!(languages < install);
    let add = README.find("cargo add ricemath-fluid-network").unwrap();
    assert!(install < add && add < heading_at("## Quick start").unwrap());
    assert!(heading_at("## Other languages").is_none());
}

#[test]
fn given_readme_when_reading_footer_then_it_ends_with_the_page_mark() {
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(README.contains("### Rust 0.1.2 (2026-12-14)"));
    assert!(README.contains("### Rust 0.1.1 (2026-12-08)"));
}

#[test]
fn given_readme_when_searching_then_no_repository_work_text_occurs() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}
