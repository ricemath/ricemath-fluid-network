//! Given assistant metadata, verify checks and package resources through Python.

use std::process::Command;

#[test]
fn assistant_catalog_and_package_resource() {
    let output = Command::new("python3")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("PYTHONPATH", "python")
        .args(["tools/check_assistant.py", "pyrmathfluidnetwork", "--self-test"])
        .output()
        .expect("run assistant checker");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}
