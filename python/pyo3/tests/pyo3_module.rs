// Copyright (c) 2026 Kevin J. Rice
//! Tests of the pyo3 package: the root workspace exclude, the manifest settings, the import of
//! `pyrmfluidnetwork._native_pyo3` and its exception classes against `_errors.py`.
//!
//! The Python tests run `python3` on the built module. They need the C library of the root
//! workspace (`target/release`, built by the gate step "C library: release build") because the
//! package `pyrmfluidnetwork` loads it on import.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type Outcome = Result<(), String>;

fn package_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn root_dir() -> PathBuf {
    package_dir().join("..").join("..")
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The text from `[workspace.lints.rust]` to the end of a manifest.
fn lint_tables(text: &str) -> Result<&str, String> {
    text.find("[workspace.lints.rust]")
        .and_then(|start| text.get(start..))
        .ok_or_else(|| "no [workspace.lints.rust] table".to_owned())
}

/// The lines of the `[workspace]` table of a manifest.
fn workspace_table(text: &str) -> Vec<&str> {
    text.lines()
        .skip_while(|line| line.trim() != "[workspace]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

#[test]
fn pyo3_package_is_outside_the_root_workspace() -> Outcome {
    let root = read(&root_dir().join("Cargo.toml"))?;
    let table = workspace_table(&root);
    if !table.contains(&r#"exclude = ["python/pyo3"]"#) {
        return Err(format!(
            "root [workspace] has no exclude of python/pyo3: {table:?}"
        ));
    }
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--offline",
            "--no-deps",
            "--format-version",
            "1",
        ])
        .current_dir(root_dir())
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let json = String::from_utf8_lossy(&output.stdout);
    let members = json
        .split("\"workspace_members\":")
        .nth(1)
        .and_then(|rest| rest.split(']').next())
        .ok_or("no workspace_members in cargo metadata")?;
    if members.contains("pyo3") || !members.contains("capi") {
        return Err(format!("unexpected workspace members: {members}"));
    }
    Ok(())
}

#[test]
fn pyo3_manifest_settings() -> Outcome {
    let manifest = read(&package_dir().join("Cargo.toml"))?;
    let root = read(&root_dir().join("Cargo.toml"))?;
    if !manifest.lines().any(|l| l == r#"crate-type = ["cdylib"]"#) {
        return Err("crate-type is not [\"cdylib\"]".to_owned());
    }
    let pyo3 = manifest
        .lines()
        .find(|l| l.starts_with("pyo3 ="))
        .ok_or("no pyo3 dependency")?;
    let pinned = pyo3
        .split("version = \"=")
        .nth(1)
        .and_then(|v| v.split('"').next())
        .is_some_and(|v| {
            v.split('.').count() == 3 && v.split('.').all(|p| p.parse::<u32>().is_ok())
        });
    if !pinned || !pyo3.contains("\"abi3-py311\"") || !pyo3.contains("\"extension-module\"") {
        return Err(format!("pyo3 is not pinned with the features: {pyo3}"));
    }
    if lint_tables(&manifest)? != lint_tables(&root)? {
        return Err("the lint tables differ from the root lint tables".to_owned());
    }
    let lock = read(&package_dir().join("Cargo.lock"))?;
    if !lock.contains("name = \"pyo3\"") {
        return Err("python/pyo3/Cargo.lock has no pyo3".to_owned());
    }
    Ok(())
}

/// The built cdylib of this package: the nearest `lib_native_pyo3.so` in a folder above the test
/// executable (the profile folder, for the classic and the newer build-dir layouts).
fn built_module() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    exe.ancestors()
        .map(|dir| dir.join("lib_native_pyo3.so"))
        .find(|library| library.is_file())
        .ok_or_else(|| format!("lib_native_pyo3.so is not built above {}", exe.display()))
}

/// Lays out the package `pyrmfluidnetwork` with the built module (as a development install does)
/// and runs `python3 -I -c script` on it.
fn run_python(case: &str, script: &str) -> Result<String, String> {
    let site = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(case);
    let package = site.join("pyrmfluidnetwork");
    fs::create_dir_all(&package).map_err(|e| e.to_string())?;
    let source = root_dir().join("python").join("pyrmfluidnetwork");
    for entry in fs::read_dir(&source).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_some_and(|x| x == "py") {
            let name = path.file_name().ok_or("no file name")?;
            fs::copy(&path, package.join(name)).map_err(|e| e.to_string())?;
        }
    }
    fs::copy(built_module()?, package.join("_native_pyo3.abi3.so")).map_err(|e| e.to_string())?;
    let clib = root_dir()
        .join("target")
        .join("release")
        .join("libricemath_fluid_network_capi.so");
    let prelude = format!(
        "import sys; sys.path.insert(0, {:?})\n",
        site.display().to_string()
    );
    let output = Command::new("python3")
        .args(["-I", "-c", &(prelude + script)])
        .env("RICEMATH_FLUID_NETWORK_LIB", clib)
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).into_owned())
    }
}

#[test]
fn pyo3_module_imports() -> Outcome {
    let out = run_python(
        "imports",
        "import pyrmfluidnetwork._native_pyo3 as m\nprint(m.__name__)",
    )?;
    if out == "pyrmfluidnetwork._native_pyo3" {
        Ok(())
    } else {
        Err(format!("module __name__ is {out:?}"))
    }
}

/// Compares the classes of both layers; prints `ok` and the number of classes compared.
const COMPARE: &str = r#"
import types
from pyrmfluidnetwork import _errors as c
from pyrmfluidnetwork import _native_pyo3 as p
def bases(cls):
    return [b.__name__ for b in cls.__bases__]
assert bases(p.FluidNetworkError) == bases(c.FluidNetworkError) == ["Exception"]
assert p.FluidNetworkError.__name__ == c.FluidNetworkError.__name__
assert len(p.ERRORS) == len(c.ERRORS)
detail = types.SimpleNamespace(field=b"x", reason=b"test", set=0, expected=0, found=0,
                               index=0, expected_value=0.0, found_value=0.0)
for status, (pc, cc) in enumerate(zip(p.ERRORS, c.ERRORS), start=1):
    assert pc.__name__ == cc.__name__, (pc, cc)
    assert bases(pc) == bases(cc), (pc, cc)
    assert issubclass(pc, p.FluidNetworkError)
    assert getattr(p, pc.__name__) is pc
    try:
        p.raise_status(status)
    except p.FluidNetworkError as e:
        perr = e
    cerr = cc(status, detail)
    assert sorted(vars(perr)) == sorted(vars(cerr)) == sorted(p.FIELDS), (vars(perr), vars(cerr))
    assert perr.status == cerr.status == status
    assert (perr.kind, perr.kind_name, perr.position) == (cerr.kind, cerr.kind_name, cerr.position)
print("ok", len(p.ERRORS))
"#;

#[test]
fn error_classes_match_the_ctypes_layer() -> Outcome {
    let out = run_python("classes", COMPARE)?;
    if out == "ok 8" {
        Ok(())
    } else {
        Err(format!("comparison printed {out:?}"))
    }
}

/// For each C status, the class that `_errors.check` raises and the class that the pyo3 module
/// raises have the same name; prints the statuses that were compared.
const MAPPING: &str = r#"
import types
from pyrmfluidnetwork import _errors as c
from pyrmfluidnetwork import _native_pyo3 as p
detail = types.SimpleNamespace(field=b"x", reason=b"test", set=0, expected=0, found=0,
                               index=0, expected_value=0.0, found_value=0.0)
done = []
for status in list(range(1, 10)) + [256 + 1, 2 * 256 + 5]:
    try:
        c.check(status, detail)
    except c.FluidNetworkError as e:
        cname = type(e).__name__
    try:
        p.raise_status(status)
    except p.FluidNetworkError as e:
        assert type(e).__name__ == cname, (status, type(e), cname)
        assert type(e) is getattr(p, cname)
        assert e.status == status and e.kind == status & 255
        done.append(status)
print(done)
"#;

#[test]
fn rust_errors_map_to_the_ctypes_error_classes() -> Outcome {
    let out = run_python("mapping", MAPPING)?;
    if out == "[1, 2, 3, 4, 5, 6, 7, 8, 9, 257, 517]" {
        Ok(())
    } else {
        Err(format!("mapping printed {out:?}"))
    }
}
