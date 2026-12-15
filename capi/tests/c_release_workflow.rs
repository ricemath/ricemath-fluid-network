//! Checks the text of the C release workflow and of its documentation.

use std::fs;

fn read(path: &str) -> String {
    let full = format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), path);
    fs::read_to_string(&full).unwrap_or_default()
}

fn is_sha(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn check_workflow(w: &str) -> Result<(), String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
        if !w.contains(t) {
            return Err(format!("missing trigger {t}"));
        }
    }
    for line in w.lines().filter(|l| l.trim_start().contains("uses:")) {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec
            .split('@')
            .nth(1)
            .and_then(|r| r.split_whitespace().next())
            .unwrap_or("");
        if !is_sha(sha) {
            return Err(format!("unpinned: {line}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !w.contains(t) {
            return Err(format!("missing target {t}"));
        }
    }
    if !w.contains("SHA256SUMS.txt") {
        return Err("no SHA256SUMS.txt".into());
    }
    let start = w.find("\n  release:\n").ok_or("no release job")?;
    let rel = &w[start..];
    let cond = rel
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release has no if")?;
    if !cond.contains("github.event_name == 'push'") {
        return Err("release not gated on push".into());
    }
    Ok(())
}

#[test]
fn workflow_passes() {
    let w = read(".github/workflows/c-release.yml");
    assert_eq!(check_workflow(&w), Ok(()));
}

#[test]
fn macos_targets_use_supported_native_runners() {
    let w = read(".github/workflows/c-release.yml");
    for (target, runner) in [
        ("x86_64-apple-darwin", "macos-15-intel"),
        ("aarch64-apple-darwin", "macos-15"),
    ] {
        let entry = format!("- target: {target}\n            os: {runner}\n");
        assert!(w.contains(&entry), "{target} must use {runner}");
    }
}

#[test]
fn removed_pin_fails() {
    let w = read(".github/workflows/c-release.yml");
    let bad = w.replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
    );
    assert!(check_workflow(&bad).is_err());
}

#[test]
fn dispatch_release_fails() {
    let w = read(".github/workflows/c-release.yml");
    let bad = w.replace("github.event_name == 'push' && ", "");
    assert!(check_workflow(&bad).is_err());
}

#[test]
fn docs_have_prebuilt_section() {
    let d = read("docs/c-api.md");
    assert!(d.contains("## Prebuilt archives"));
    assert!(d.contains("https://github.com/ricemath/ricemath-fluid-network/releases"));
    assert!(d.contains("ricemath-fluid-network-capi-<version>-<target>"));
    assert!(d.contains("sha256sum -c SHA256SUMS.txt"));
}
