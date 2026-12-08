//! Checks that README.md holds exactly one factory-progress block, placed after the first heading.

/// The README has one marker pair after its title and the supplied counts.
#[test]
fn readme_has_one_factory_progress_block_after_title() {
    let path = format!("{}/README.md", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).expect("README.md is readable");
    assert_eq!(text.matches("<!-- factory-progress:start -->").count(), 1);
    assert_eq!(text.matches("<!-- factory-progress:end -->").count(), 1);
    let title = text.find("# ").expect("title present");
    let start = text.find("<!-- factory-progress:start -->").unwrap();
    assert!(title < start);
    assert!(text.contains("Commits main..dev-001: 105"));
    assert!(text.contains("Commits to the 500 close: 395"));
    assert!(text.contains("| 107 | 1 | 0 | 1 |"));
    assert!(text.contains("- `FNET-PYTHON-PYO3-PYRMFLUIDNETWORK-3`"));
}
