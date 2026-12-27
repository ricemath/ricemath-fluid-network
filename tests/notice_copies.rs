//! Licence-notice copies: every compiled package (wheel, npm package, C archive) ships NOTICE
//! with LICENSE-MIT and LICENSE-APACHE, the NOTICE has the licence text section, and the gate
//! runs the notice tool in --check mode.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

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

#[test]
fn sdist_script_builds_with_copies_and_restores_them() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let names = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];
    let original: Vec<_> = names
        .iter()
        .map(|name| fs::read(root.join(name)).unwrap())
        .collect();
    let python = root.join("python");
    let before: Vec<_> = names
        .iter()
        .map(|name| fs::read(python.join(name)).ok())
        .collect();
    for (name, bytes) in names.iter().zip(&original) {
        fs::write(python.join(name), bytes).unwrap();
    }

    let temp = std::env::temp_dir().join(format!("fnet-sdist-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp);
    fs::create_dir_all(temp.join("bin")).unwrap();
    let fake = temp.join("bin/maturin");
    fs::write(
        &fake,
        "#!/bin/sh\npython3 - \"$3\" <<'PY'\nimport tarfile, sys\nout = sys.argv[1] + '/probe.tar.gz'\nwith tarfile.open(out, 'w:gz') as archive:\n    for name in ('LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'):\n        archive.add('../' + name, arcname='package/' + name)\nPY\n",
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let output = temp.join("out");
    let result = Command::new("bash")
        .arg(root.join("tools/python/build_sdist.sh"))
        .arg(&output)
        .env("MATURIN", &fake)
        .status()
        .unwrap();
    assert!(result.success(), "sdist script failed");
    for (name, expected) in names.iter().zip(&original) {
        assert_eq!(
            fs::read(python.join(name)).unwrap(),
            *expected,
            "{name} was not restored"
        );
    }
    let archive = Command::new("python3")
        .arg("-c")
        .arg("import sys,tarfile; t=tarfile.open(sys.argv[1]); n=t.getnames(); expected=['package/LICENSE-MIT','package/LICENSE-APACHE','package/NOTICE']; assert all(n.count(x)==1 for x in expected), n")
        .arg(output.join("probe.tar.gz"))
        .status()
        .unwrap();
    assert!(
        archive.success(),
        "archive did not contain each root licence once"
    );
    for (name, prior) in names.iter().zip(before) {
        if prior.is_none() {
            fs::remove_file(python.join(name)).unwrap();
        }
    }
    fs::remove_dir_all(temp).unwrap();
}

#[test]
fn sdist_workflows_use_the_wrapper() {
    let workflows = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    for entry in fs::read_dir(workflows).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "yml") {
            let text = fs::read_to_string(&path).unwrap();
            assert!(
                !text.contains("maturin sdist"),
                "{} runs maturin sdist directly",
                path.display()
            );
        }
    }
}
