//! Assistant checks run explicitly by the repository gate, outside the published crate tests.

use std::process::Command;

#[test]
fn catalog_and_package_resource() -> Result<(), Box<dyn std::error::Error>> {
    for mode in ["--self-test", ""] {
        let mut command = Command::new("python3");
        command
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .env("PYTHONPATH", "python")
            .args(["tools/check_assistant.py", "pyrmathfluidnetwork"]);
        if !mode.is_empty() {
            command.arg(mode);
        }
        let output = command.output()?;
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(())
}

#[test]
fn installed_wheel_resource_matches_documentation() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new(root.join("target/wheel-venv/bin/python"))
        .current_dir(root.join("target"))
        .args(["-I", "-c", "from importlib.resources import files; import sys; from pathlib import Path; assert files('pyrmathfluidnetwork').joinpath('assistant.json').read_bytes() == Path(sys.argv[1]).read_bytes()"])
        .arg(root.join("docs/assistant/functions.json"))
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}
