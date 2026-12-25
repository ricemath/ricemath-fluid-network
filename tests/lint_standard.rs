//! Given lint attributes, when checked, then only source directives affect the baseline.

#![cfg(unix)]

mod tool_present;

use std::io::Write;
use std::process::{Command, Stdio};
use tool_present::tool_present;

const CHECKER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lint/check_lints.py");

fn check_attributes(source: &str, count: usize, faults: usize) {
    if !tool_present("python3", "--version") {
        return;
    }
    let mut child = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy, sys; m = runpy.run_path(sys.argv[1]); faults = []; count = m['rust_exceptions'](sys.stdin.read(), 'src/probe.rs', faults); print(count, len(faults)); print('\\n'.join(faults))",
            CHECKER,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start lint checker");
    child
        .stdin
        .take()
        .expect("checker stdin")
        .write_all(source.as_bytes())
        .expect("write attribute source");
    let output = child.wait_with_output().expect("finish lint checker");
    assert!(output.status.success(), "{output:?}");
    let actual = String::from_utf8(output.stdout).expect("UTF-8 diagnostics");
    assert!(
        actual.starts_with(&format!("{count} {faults}\n")),
        "{actual}"
    );
}

#[test]
fn reason_strings_do_not_add_directives_or_hide_lint_counts() {
    check_attributes(
        r#"#[expect(dead_code, unused_imports, reason = "example: allow(x), expect(y)")]"#,
        2,
        0,
    );
    check_attributes(
        r#"#[cfg_attr(feature = "allow(x)", expect(dead_code, reason = "example"))]"#,
        1,
        0,
    );
}

#[test]
fn nested_comments_do_not_hide_real_attributes() {
    check_attributes(r#"/* outer /* inner */ " */ #[allow(dead_code)]"#, 0, 1);
    check_attributes(r"/* outer /* inner */ #[allow(dead_code)] */", 0, 0);
}

#[test]
fn real_directives_require_reasons_and_count_each_lint() {
    check_attributes("#[cfg_attr(test, allow(dead_code))]", 0, 1);
    check_attributes("#[expect(dead_code)]", 1, 1);
    check_attributes(
        r#"#![expect(dead_code, unused_imports, reason = "test") ]"#,
        2,
        0,
    );
}

#[test]
fn repository_and_required_mutations_pass_self_test() {
    let gate = include_str!("../tools/gate.sh");
    for step in [
        "lint standard v1",
        "C lint v1",
        "JavaScript lint v1",
        "Python lint v1",
        "shell lint v1",
    ] {
        assert!(gate.contains(&format!("step \"{step}\"")), "{step}");
    }
    if !tool_present("python3", "--version") {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", CHECKER, "--self-test"])
        .output()
        .expect("run lint standard self-test");
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint standard v1: ok"));
}

#[test]
fn validation_report_has_no_lint_exceptions() {
    // Given the report source, when directives are checked, then no exception is needed.
    check_attributes(include_str!("../examples/validation_report.rs"), 0, 0);
}
