//! Language guides put build details in their final technical section.

const PAGES: [&str; 6] = ["ada", "c-api", "excel-xll", "excel", "matlab", "perl"];

fn read_page(name: &str) -> String {
    std::fs::read_to_string(format!("docs/{name}.md")).unwrap_or_default()
}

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
    for name in PAGES {
        let page = read_page(name);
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
                    let found = lower.match_indices(word).any(|(index, _)| {
                        lower.get(index + word.len()..).is_some_and(|rest| {
                            !rest.starts_with(|ch: char| ch.is_ascii_alphabetic())
                        })
                    });
                    assert!(!found, "{name}: {line}");
                }
            }
        }
    }
}

#[test]
fn given_language_pages_when_headings_are_read_then_work_headings_are_nested() {
    for name in PAGES {
        let page = read_page(name);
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
    for name in PAGES {
        let page = read_page(name);
        assert_eq!(
            page.lines().rfind(|line| line.starts_with("## ")),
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
