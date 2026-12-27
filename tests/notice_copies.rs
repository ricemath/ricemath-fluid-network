//! Licence-notice copies: every compiled package (wheel, npm package, C archive) ships NOTICE
//! with LICENSE-MIT and LICENSE-APACHE, the NOTICE has the licence text section, and the gate
//! runs the notice tool in --check mode.

use std::fs;
use std::path::PathBuf;

fn read(relative: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {relative}: {e}"))
}

#[test]
fn notice_has_the_compiled_crate_licence_section() {
    let notice = read("NOTICE");
    assert!(
        notice.contains("==== Licence texts of the code that compiled packages contain ===="),
        "NOTICE lacks the licence-text section"
    );
    assert!(
        notice.contains("---- libm 0.2.16 (MIT) ----"),
        "NOTICE lacks the libm text"
    );
}

#[test]
fn libm_is_listed_as_mit_only_in_the_first_part() {
    let notice = read("NOTICE");
    let first = notice
        .split("==== Licence texts of the code that compiled packages contain ====")
        .next()
        .unwrap();
    let line = first
        .lines()
        .find(|l| l.contains("libm (Rust crate)"))
        .expect("NOTICE first part names libm");
    assert!(line.contains(", MIT;"), "libm must be MIT only: {line}");
    assert!(
        !line.contains("Apache"),
        "libm must not name Apache: {line}"
    );
}

#[test]
fn gate_runs_the_notice_tool_in_check_mode() {
    let gate = read("tools/gate.sh");
    assert!(
        gate.contains("python3 -I tools/third_party_notices.py --check"),
        "gate.sh lacks the NOTICE check step"
    );
}

#[test]
fn npm_package_ships_notice_with_the_licence_files() {
    let build = read("wasm/build-npm.sh");
    assert!(build.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/"));
    assert!(build.contains("cmp NOTICE wasm/js/NOTICE"));
    let package = read("wasm/js/package.json");
    assert!(
        package.contains("\"NOTICE\""),
        "package.json files lacks NOTICE"
    );
    assert!(package.contains("\"LICENSE-MIT\"") && package.contains("\"LICENSE-APACHE\""));
}

#[test]
fn c_archive_ships_the_same_notice() {
    let release = read(".github/workflows/c-release.yml");
    assert!(release.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE \"$package/\""));
    assert!(release.contains("cmp NOTICE \"$package/NOTICE\""));
}

#[test]
fn every_wheel_copy_step_carries_notice() {
    let wheels = read(".github/workflows/wheels.yml");
    let copies: Vec<&str> = wheels
        .lines()
        .filter(|l| l.contains("cp LICENSE-MIT"))
        .collect();
    assert!(!copies.is_empty(), "wheels.yml has no licence copy step");
    for line in copies {
        assert!(
            line.contains("NOTICE python/"),
            "copy step lacks NOTICE: {line}"
        );
    }
}

#[test]
fn python_project_names_notice_in_license_files() {
    let pyproject = read("python/pyproject.toml");
    assert!(
        pyproject.contains("license-files = [\"LICENSE-MIT\", \"LICENSE-APACHE\", \"NOTICE\"]"),
        "python/pyproject.toml license-files lacks NOTICE"
    );
}

#[test]
fn python_licence_copies_are_git_ignored() {
    let ignore = read(".gitignore");
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        assert!(
            ignore.contains(&format!("/python/{name}")),
            "python/{name} is not ignored"
        );
    }
}
