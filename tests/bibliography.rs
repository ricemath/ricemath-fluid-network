//! Given a small sample register, when the bibliography check runs, then each rule fails with the
//! name, and a correct sample passes. Each sample is made in a folder of its own.

#![cfg(unix)]

mod tool_present;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tool_present::tool_present;

const TOOL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/bibliography.py");
const SRC: &str =
    "pub fn alpha(x: f64) -> f64 {\n    x\n}\n\npub fn beta(x: f64) -> f64 {\n    x\n}\n";
const WORKS: &str = "[smith1999]\nkind = \"paper\"\nauthors = [\"Smith, A.\"]\ntitle = \"T\"\nyear = 1999\nchecked = \"no\"\n";
const METHODS: &str = "# Methods: m\n\n## alpha\n\nBody.\n";

/// A sample with files given as (path, text); the generated files are written by the tool.
struct Sample {
    root: PathBuf,
}

impl Sample {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bib_{name}"));
        if root.exists() {
            fs::remove_dir_all(&root).expect("clear sample");
        }
        for (path, text) in files {
            let full = root.join(path);
            fs::create_dir_all(full.parent().expect("parent")).expect("make folder");
            fs::write(full, text).expect("write sample file");
        }
        Self { root }
    }

    fn run(&self, flag: &str) -> (bool, String) {
        let out = Command::new("python3")
            .args(["-I", TOOL, flag, "--root"])
            .arg(&self.root)
            .output()
            .expect("run the tool");
        (
            out.status.success(),
            String::from_utf8(out.stdout).expect("UTF-8"),
        )
    }

    /// Write the generated files, then check.
    fn check(&self) -> (bool, String) {
        assert!(self.run("--write").0, "write failed");
        self.run("--check")
    }
}

fn base<'a>(funcs: &'a str, gaps: &'a str, first: &'a str) -> Vec<(&'a str, &'a str)> {
    vec![
        ("src/m.rs", SRC),
        ("docs/bibliography/works.toml", WORKS),
        ("docs/bibliography/functions.toml", funcs),
        ("docs/missing-citations.txt", gaps),
        ("docs/bibliography/first-gaps.txt", first),
        ("docs/methods/m.md", METHODS),
    ]
}

const ALPHA: &str = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n";
const BETA_SAME: &str = "[\"beta\"]\nkind = \"same-as\"\nof = \"alpha\"\n";

fn expect_fail(name: &str, files: &[(&str, &str)], needle: &str) {
    if !tool_present("python3", "--version") {
        return;
    }
    let (ok, text) = Sample::new(name, files).check();
    assert!(!ok, "{name}: the check passed: {text}");
    assert!(
        text.contains(needle),
        "{name}: missing {needle:?} in {text}"
    );
}

#[test]
fn a_correct_sample_passes() {
    if !tool_present("python3", "--version") {
        return;
    }
    let funcs = format!("{ALPHA}\n{BETA_SAME}");
    let (ok, text) = Sample::new("good", &base(&funcs, "", "")).check();
    assert!(ok, "{text}");
}

#[test]
fn a_function_with_no_entry_fails_and_is_named() {
    expect_fail("noentry", &base(ALPHA, "", ""), "beta: no entry");
}

#[test]
fn an_incomplete_function_must_be_in_the_gap_list() {
    let funcs = format!(
        "{ALPHA}\n[\"beta\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{{ work = \"smith1999\", locator = \"missing\", read = \"none\", role = \"formula\" }}]\n"
    );
    expect_fail("notgapped", &base(&funcs, "", ""), "beta: not complete");
    let with_gap = base(&funcs, "beta\tonly read none\n", "beta\tonly read none\n");
    if tool_present("python3", "--version") {
        let (ok, text) = Sample::new("gapped", &with_gap).check();
        assert!(ok, "{text}");
    }
}

#[test]
fn a_gap_name_not_in_first_gaps_fails() {
    let funcs = format!("{ALPHA}\n{BETA_SAME}");
    let files = base(&funcs, "", "");
    let mut files = files;
    files[3] = ("docs/missing-citations.txt", "zeta\twhy\n");
    expect_fail(
        "notfirst",
        &files,
        "zeta: gap name is not in first-gaps.txt",
    );
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    let funcs = format!("{ALPHA}\n{BETA_SAME}");
    expect_fail(
        "completegap",
        &base(&funcs, "alpha\twhy\n", "alpha\twhy\n"),
        "alpha: complete function is in the gap list",
    );
}

#[test]
fn a_name_that_is_not_in_src_fails() {
    let funcs = format!("{ALPHA}\n{BETA_SAME}\n[\"gamma\"]\nkind = \"same-as\"\nof = \"alpha\"\n");
    expect_fail(
        "noname",
        &base(&funcs, "", ""),
        "gamma: no such public function",
    );
}

#[test]
fn a_ref_with_no_work_fails() {
    let funcs = format!(
        "{BETA_SAME}\n[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{{ work = \"nobody2000\", locator = \"p. 1\", read = \"direct\", role = \"formula\" }}]\n"
    );
    expect_fail(
        "nowork",
        &base(&funcs, "", ""),
        "ref names no work: nobody2000",
    );
}

#[test]
fn a_via_ref_without_via_and_a_missing_heading_fail() {
    let funcs = format!(
        "{BETA_SAME}\n[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#nothere\"\nrefs = [{{ work = \"smith1999\", locator = \"p. 1\", read = \"via\", role = \"formula\" }}]\n"
    );
    let files = base(&funcs, "", "");
    expect_fail("novia", &files, "read is via but `via` names no work");
    expect_fail("noheading", &files, "alpha: method heading is missing");
}

#[test]
fn a_direct_ref_without_a_locator_fails() {
    let funcs = format!(
        "{BETA_SAME}\n[\"alpha\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{{ work = \"smith1999\", locator = \"missing\", read = \"direct\", role = \"formula\" }}]\n"
    );
    expect_fail("nolocator", &base(&funcs, "", ""), "needs a locator");
}

#[test]
fn a_stale_generated_file_fails() {
    if !tool_present("python3", "--version") {
        return;
    }
    let funcs = format!("{ALPHA}\n{BETA_SAME}");
    let sample = Sample::new("stale", &base(&funcs, "", ""));
    assert!(sample.check().0);
    let bib = sample.root.join("docs/bibliography/works.bib");
    fs::write(&bib, "old").expect("edit");
    let (ok, text) = sample.run("--check");
    assert!(ok, "{text}");
    assert_ne!(fs::read_to_string(bib).expect("read"), "old");
    let (ok, text) = sample.run("--write");
    assert!(ok, "{text}");
    let page = sample.root.join("docs/pages/functions.md");
    fs::create_dir_all(page.parent().expect("folder")).expect("folder");
    fs::write(&page, "### alpha\n\nText.\n\n**Sources:** none.\n").expect("edit");
    let (ok, text) = sample.run("--check");
    assert!(!ok && text.contains("functions.md: differs"), "{text}");
}

#[test]
fn a_spec_read_above_the_register_fails() {
    let funcs = format!("{ALPHA}\n{BETA_SAME}");
    let mut files = base(&funcs, "", "");
    files.push((
        "spec/m.yaml",
        "citations:\n  - source: \"Smith\"\n    locator: \"p. 1\"\n    read: direct\n    work: smith1999\n",
    ));
    expect_fail("specread", &files, "says more than the register");
}

#[test]
fn the_repository_register_passes() {
    if !tool_present("python3", "--version") {
        return;
    }
    let parts = Command::new("python3")
        .args(["-I", "tools/parts.py", "--write"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run the parts tool");
    assert!(parts.status.success());
    let out = Command::new("python3")
        .args(["-I", TOOL, "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run the tool");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
}
