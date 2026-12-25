//! The gate check of the scope page against the C header: it passes on the files of the
//! repository and fails when a form is removed.

#![cfg(unix)]

mod tool_present;

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run(page: &str, header: &str) -> (bool, String) {
    let o = Command::new("python3")
        .args(["-I", "tools/check_uncertain_scope.py", page, header])
        .current_dir(root())
        .output()
        .unwrap();
    (
        o.status.success(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn passes_on_the_repository_files_and_fails_when_a_form_is_removed() {
    if !tool_present("python3", "--version") {
        return;
    }
    let page = root().join("docs/uncertainty-scope.md");
    let header = root().join("capi/include/ricemath_fluid_network_uncertain.h");
    let (ok, err) = run(page.to_str().unwrap(), header.to_str().unwrap());
    assert!(ok, "{err}");
    let text = fs::read_to_string(&header).unwrap();
    let cut: String = text
        .lines()
        .filter(|l| !l.contains("rm_fluidnetwork_pump_gain_propagate_f32("))
        .collect::<Vec<_>>()
        .join("\n");
    let dir = root().join("target/scope_gate");
    fs::create_dir_all(&dir).unwrap();
    let bad = dir.join("header.h");
    fs::write(&bad, cut).unwrap();
    let (ok, err) = run(page.to_str().unwrap(), bad.to_str().unwrap());
    assert!(!ok);
    assert!(err.contains("pump_gain"), "{err}");
}
