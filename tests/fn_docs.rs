//! Given Rust source, when the documentation checker runs, then required sections are enforced.

#![cfg(unix)]

mod tool_present;

use std::io::Write;
use std::process::{Command, Stdio};
use tool_present::tool_present;

const CHECKER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lint/check_fn_docs.py");
const SECTIONS: &str =
    "/// # Usage\n/// Text.\n/// # Examples\n/// Text.\n/// # See also\n/// Text.\n";

fn diagnostics(source: &str) -> String {
    let mut child = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy, sys; m = runpy.run_path(sys.argv[1]); print('\\n'.join(m['check_source'](sys.stdin.read(), 'src/probe.rs')))",
            CHECKER,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start documentation checker");
    child
        .stdin
        .take()
        .expect("checker stdin")
        .write_all(source.as_bytes())
        .expect("write Rust source");
    let output = child
        .wait_with_output()
        .expect("finish documentation checker");
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).expect("UTF-8 diagnostics")
}

#[test]
fn missing_sections_report_function_line_and_each_heading() {
    if !tool_present("python3", "--version") {
        return;
    }
    let errors = diagnostics("\npub fn missing() {}\n");
    assert!(errors.contains("src/probe.rs:2"));
    for heading in ["# Usage", "# Examples", "# See also"] {
        assert!(errors.contains(heading), "{errors}");
        let source = format!(
            "{}pub fn incomplete() {{}}",
            SECTIONS.replace(heading, "Other")
        );
        assert!(diagnostics(&source).contains(heading));
    }
    assert!(!errors.contains("# Errors"));
}

#[test]
fn result_returns_require_errors_even_across_lines_and_attributes() {
    if !tool_present("python3", "--version") {
        return;
    }
    let source = format!(
        "{SECTIONS}#[must_use]\n#[cfg_attr(\n test, inline\n)]\npub fn checked<T: Fn() -> Result<(), E>>(\n f: T,\n) -> core::result::Result<(), E>\nwhere T: Copy {{ todo!() }}"
    );
    let errors = diagnostics(&source);
    assert!(errors.contains("checked") && errors.contains("# Errors"));
    assert_eq!(errors.lines().count(), 1);
    assert_eq!(diagnostics(&format!("/// # Errors\n{source}")).trim(), "");
    let source = format!("{SECTIONS}pub fn callback<F: Fn() -> Result<(), E>>(f: F) {{}}");
    assert_eq!(diagnostics(&source).trim(), "");
}

#[test]
fn comments_literals_and_restricted_functions_are_not_public_functions() {
    if !tool_present("python3", "--version") {
        return;
    }
    let source = r####"
//! pub fn module_example() {}
// pub fn comment() {}
/* nested /* pub fn nested() {} */ pub fn block() {} */
const EXAMPLE: &str = r###"pub fn raw_string() {}"###;
const TEXT: &str = "escaped \" pub fn string() {}";
pub(crate) fn internal() -> Result<(), E> { todo!() }
pub(super) fn parent() {}
fn private() {}
"####;
    assert_eq!(diagnostics(source).trim(), "");
    let source = format!("{source}\npub fn real() {{}}");
    assert!(diagnostics(&source).contains("real"));
}

#[test]
fn methods_and_qualified_functions_keep_their_own_docs() {
    if !tool_present("python3", "--version") {
        return;
    }
    let source = format!(
        "impl Example {{\n{SECTIONS}pub const fn complete() -> usize {{ 0 }}\npub async fn missing() {{}}\n}}"
    );
    let errors = diagnostics(&source);
    assert!(errors.contains("missing"));
    assert!(!errors.contains("complete"));
    assert_eq!(errors.lines().count(), 1);
    let source = format!("{SECTIONS}pub unsafe extern \"C\" fn foreign() {{}}");
    assert_eq!(diagnostics(&source).trim(), "");
}

#[test]
fn fenced_headings_and_docs_of_other_items_do_not_satisfy_sections() {
    if !tool_present("python3", "--version") {
        return;
    }
    let fenced =
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn missing() {}";
    assert!(diagnostics(fenced).contains("# Usage"));
    let detached = format!("{SECTIONS}pub struct Other;\npub fn missing() {{}}");
    assert!(diagnostics(&detached).contains("# Usage"));
}

#[test]
fn crate_passes_checker_and_gate_enforces_docs() {
    let gate = include_str!("../tools/gate.sh");
    assert!(gate.contains("python3 -I tools/lint/check_fn_docs.py"));
    assert!(gate.contains("RUSTDOCFLAGS=\"-D warnings\" cargo doc"));
    if !tool_present("python3", "--version") {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", CHECKER])
        .output()
        .expect("run documentation checker on crate");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn cli_rejects_missing_sections_in_nested_source_files() {
    if !tool_present("python3", "--version") {
        return;
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r"import pathlib, runpy, sys, tempfile
module = runpy.run_path(sys.argv[1])
with tempfile.TemporaryDirectory() as directory:
    root = pathlib.Path(directory)
    source = root / 'src' / 'nested' / 'probe.rs'
    source.parent.mkdir(parents=True)
    source.write_text('pub fn undocumented() {}', encoding='utf-8')
    module['main'].__globals__['ROOT'] = root
    sys.exit(module['main']())",
            CHECKER,
        ])
        .output()
        .expect("run checker CLI against nested source");
    assert_eq!(output.status.code(), Some(1));
    let errors = String::from_utf8(output.stdout).expect("UTF-8 diagnostics");
    assert!(errors.contains("src/nested/probe.rs:1: undocumented: missing # Usage"));
}
