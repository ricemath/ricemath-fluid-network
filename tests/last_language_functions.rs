//! Given the final plain-language gaps, when coverage is checked, then all twelve are resolved.
use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn twelve_plain_functions_are_resolved_without_new_gaps() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_language_functions.py").is_file() {
        println!("repository language coverage check skipped: tools are absent");
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .current_dir(root)
        .output()
        .expect("run language coverage checker");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let table = fs::read_to_string(root.join("docs/language-coverage.md")).expect("coverage table");
    for (language, names) in [
        (
            "excel-xll",
            &["gga_solve", "sparse_pcg_solve", "version"][..],
        ),
        (
            "go",
            &[
                "controls_apply_pressure",
                "controls_apply_rules",
                "controls_apply_time",
            ][..],
        ),
        ("perl", &["inp_convert_si", "inp_write"][..]),
        (
            "r",
            &[
                "controls_apply_pressure",
                "controls_apply_rules",
                "controls_apply_time",
                "sparse_pcg_solve",
            ][..],
        ),
    ] {
        let gaps = fs::read_to_string(root.join(format!("tools/language_gaps/{language}.txt")))
            .expect("remaining gap list");
        for name in names {
            assert!(
                !gaps.lines().any(|line| line == *name),
                "{language}: {name}"
            );
            if language == "r" {
                let namespace = fs::read_to_string(root.join("r/NAMESPACE")).expect("R exports");
                assert!(
                    namespace
                        .lines()
                        .any(|line| line == format!("export({name})"))
                );
            } else {
                assert!(
                    table
                        .lines()
                        .any(|line| line.starts_with(&format!("| {language} | {name} | ")))
                );
            }
        }
    }
}
