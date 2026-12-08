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
        .find(|line| !line.trim().is_empty())
        .unwrap();
    assert!(
        !intro.starts_with('#') && !intro.starts_with("<!--"),
        "{intro}"
    );
    assert!(intro.contains("calculates"), "{intro}");
}

#[test]
fn given_readme_when_reading_headings_then_install_example_and_citations_are_in_order() {
    let install = heading_at("## Install").expect("## Install");
    let example = heading_at("## Example").expect("## Example");
    let citations = heading_at("## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    let add = README.find("cargo add ricemath-fluid-network").unwrap();
    assert!(install < add && add < example);
    if let Some(other) = heading_at("## Other languages") {
        assert!(example < other);
    }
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

#[test]
fn given_readme_when_reading_other_languages_then_each_has_header_status_and_link() {
    let other = heading_at("## Other languages").expect("## Other languages");
    let section = &README[other..];
    let section = section[3..]
        .find("\n## ")
        .map_or(section, |end| &section[..end + 3]);
    for (header, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let start = section
            .lines()
            .position(|line| line == header)
            .unwrap_or_else(|| panic!("{header}"));
        let body: Vec<_> = section
            .lines()
            .skip(start + 1)
            .take_while(|line| !line.starts_with('#'))
            .collect();
        let body = body.join("\n");
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header}"
        );
        assert!(
            body.contains(&format!("See [{document}]({document}).")),
            "{header}"
        );
    }
}
