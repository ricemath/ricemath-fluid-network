//! Checks that each job of release-ci.yml tests the unpacked crate package.

use std::fs;

fn workflow() -> String {
    let path = format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_to_string(path).unwrap_or_default()
}

/// The lines of one job: from its key line to the next job key.
fn job(text: &str, name: &str) -> String {
    let key = format!("  {name}:");
    let mut lines = text.lines().skip_while(|l| *l != key);
    let first = lines.next().unwrap_or_default();
    let is_key = |l: &&str| l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':');
    let body: Vec<&str> = lines.take_while(|l| !is_key(l)).collect();
    format!("{first}\n{}", body.join("\n"))
}

#[test]
fn given_release_ci_when_reading_each_job_then_it_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(!body.is_empty(), "job {name} missing");
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: no package step"
        );
        assert!(
            body.contains("tar -xzf"),
            "{name}: the package is not unpacked"
        );
        assert!(body.contains("unpacked"), "{name}: no unpacked folder");
    }
    assert!(job(&text, "emulated").contains("cross test --release --target"));
    assert!(job(&text, "emulated").contains("CROSS_CONFIG"));
}

#[test]
fn given_release_ci_when_reading_native_and_alpine_then_one_crate_file_is_checked() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}: no single-file check"
        );
    }
}

#[test]
fn given_release_ci_when_reading_native_then_the_windows_path_goes_through_cygpath() {
    let text = workflow();
    assert!(job(&text, "native").contains("cygpath -u"));
}
