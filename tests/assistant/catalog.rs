//! Assistant checks run explicitly by the repository gate, outside the published crate tests.

use std::process::Command;

#[test]
fn catalog_and_package_resource() -> Result<(), Box<dyn std::error::Error>> {
    for mode in ["--self-test", ""] {
        let mut command = Command::new("python3");
        command.current_dir(env!("CARGO_MANIFEST_DIR")).env("PYTHONPATH", "python")
            .args(["tools/check_assistant.py", "pyrmathfluidnetwork"]);
        if !mode.is_empty() { command.arg(mode); }
        let output = command.output()?;
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    }
    Ok(())
}
