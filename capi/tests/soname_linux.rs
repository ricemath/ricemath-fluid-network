//! Checks on Linux that the shared C library has the SONAME lib<name>.so, and that a program
//! linked with its full path records only the short name (no build folder).

#![cfg(target_os = "linux")]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const SHORT_NAME: &str = "libricemath_fluid_network_capi.so";

fn shared_library() -> PathBuf {
    let target = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target");
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let path = target.join(profile).join(SHORT_NAME);
    if !path.exists() {
        let status = Command::new(env!("CARGO"))
            .args([
                "build",
                "--offline",
                "--locked",
                "-p",
                "ricemath-fluid-network-capi",
            ])
            .status()
            .expect("cargo must start");
        assert!(status.success(), "the C library must build");
    }
    assert!(path.exists(), "missing {}", path.display());
    path
}

fn readelf_dynamic(file: &PathBuf) -> String {
    let output = Command::new("readelf")
        .arg("-d")
        .arg(file)
        .output()
        .expect("readelf must start");
    assert!(output.status.success(), "readelf -d must succeed");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// The names in the NEEDED lines of a `readelf -d` listing.
fn needed_names(listing: &str) -> Vec<String> {
    listing
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| {
            let start = l.find('[')? + 1;
            let end = l.rfind(']')?;
            Some(l[start..end].to_string())
        })
        .collect()
}

#[test]
fn given_linux_build_when_read_then_soname_is_short_name() {
    let library = shared_library();
    let listing = readelf_dynamic(&library);
    let soname = listing
        .lines()
        .find_map(|l| {
            let start = l.find("Library soname: [")? + "Library soname: [".len();
            let end = l[start..].find(']')? + start;
            Some(l[start..end].to_string())
        })
        .unwrap_or_default();
    assert_eq!(soname, SHORT_NAME, "the SONAME must be the short name");
}

#[test]
fn given_program_linked_with_full_path_when_read_then_needed_is_short_name() {
    let library = shared_library();
    let dir = std::env::temp_dir().join(format!("capi-soname-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp folder");
    let source = dir.join("main.c");
    fs::write(&source, "int main(void) { return 0; }\n").expect("write source");
    let program = dir.join("linked-by-full-path");
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg(&source)
        .arg("-Wl,--no-as-needed")
        .arg(&library)
        .arg("-o")
        .arg(&program)
        .status()
        .expect("cc must start");
    assert!(status.success(), "the program must link");
    let needed = needed_names(&readelf_dynamic(&program));
    let _ = fs::remove_dir_all(&dir);
    assert!(
        needed.iter().any(|n| n == SHORT_NAME),
        "NEEDED must hold {SHORT_NAME}, got {needed:?}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED must not hold a folder, got {needed:?}"
    );
}
