//! Language guides put build details in their final technical section.

const PAGES: [(&str, &str); 6] = [
    ("Ada", include_str!("../docs/ada.md")),
    ("C", include_str!("../docs/c-api.md")),
    ("XLL", include_str!("../docs/excel-xll.md")),
    ("Excel", include_str!("../docs/excel.md")),
    ("MATLAB", include_str!("../docs/matlab.md")),
    ("Perl", include_str!("../docs/perl.md")),
];

#[test]
fn given_language_pages_when_read_then_user_text_has_no_build_work() {
    let banned = [
        "the gate",
        "gate.sh",
        "gate green",
        "owner step",
        "owner check",
        "the owner",
        "owner decision",
        "later task",
        "later row",
        "(d54)",
        "(d55)",
    ];
    for (name, page) in PAGES {
        let mut fenced = false;
        for line in page
            .lines()
            .take_while(|line| *line != "## Technical notes")
        {
            if line.trim_start().starts_with("```") {
                fenced = !fenced;
            } else if !fenced {
                let lower = line.to_lowercase();
                for word in banned {
                    assert!(!lower.contains(word), "{name}: {line}");
                }
            }
        }
    }
}

#[test]
fn given_language_pages_when_headings_are_read_then_work_headings_are_nested() {
    for (name, page) in PAGES {
        for line in page.lines() {
            assert!(
                ![
                    "## Status",
                    "## Lint and tests",
                    "## Lint",
                    "## Tests",
                    "## Test"
                ]
                .contains(&line),
                "{name}: {line}"
            );
            if line.starts_with('#') {
                assert!(
                    !line.to_lowercase().contains("(owner steps)"),
                    "{name}: {line}"
                );
            }
        }
    }
}

#[test]
fn given_language_pages_when_sections_end_then_notes_and_footer_are_last() -> Result<(), String> {
    for (name, page) in PAGES {
        assert_eq!(
            page.lines()
                .filter(|line| line.starts_with("## "))
                .next_back(),
            Some("## Technical notes"),
            "{name}"
        );
        let (body, footer) = page
            .rsplit_once("\n---\n")
            .ok_or_else(|| format!("{name}: missing footer"))?;
        assert!(body.contains("\n## Technical notes\n"), "{name}");
        let (_, after) = footer
            .split_once("at your option.")
            .ok_or_else(|| format!("{name}: missing licence"))?;
        let after = after.trim();
        assert!(
            after.is_empty() || after == "<!-- user-page -->",
            "{name}: {after}"
        );
    }
    Ok(())
}
