//! Python forms are generated from the manifest and preserve the existing plain calls.

use std::process::Command;

#[test]
fn python_number_forms() {
    let output = Command::new("python3")
        .args(["python/tests/check_number_forms.py"])
        .current_dir(std::env::current_dir().expect("repository directory"))
        .output()
        .expect("run Python number forms checks");
    assert!(output.status.success(), "{output:?}");
}
