//! Builds and runs the C99 propagation test against the release static library.

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;
#[cfg(all(unix, not(target_env = "musl")))]
use tool_present::tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
fn root() -> String {
    format!("{}/..", env!("CARGO_MANIFEST_DIR"))
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn c99_propagation_checks_pass() {
    if !tool_present("cc", "--version") {
        return;
    }
    let build = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--release",
            "-p",
            "ricemath-fluid-network-capi",
        ])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(build.status.success());
    let dir = format!("{}/target/capi-propagate-test", root());
    std::fs::create_dir_all(&dir).unwrap();
    let exe = format!("{dir}/propagate");
    let cc = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg(format!("-I{}/capi/include", root()))
        .arg(format!("{}/capi/tests/propagate.c", root()))
        .arg(format!(
            "{}/target/release/libricemath_fluid_network_capi.a",
            root()
        ))
        .args(["-ldl", "-lpthread", "-lm", "-o", &exe])
        .output()
        .unwrap();
    assert!(
        cc.status.success(),
        "{}",
        String::from_utf8_lossy(&cc.stderr)
    );
    let run = Command::new(&exe)
        .arg(format!("{}/tests/data/uncertain_reference.tsv", root()))
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stdout)
    );
}
