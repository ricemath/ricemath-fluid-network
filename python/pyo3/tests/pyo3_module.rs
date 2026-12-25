// Copyright (c) 2026 Kevin J. Rice
//! Tests of the pyo3 package: the root workspace exclude, the manifest settings, the import of
//! `pyrmathfluidnetwork._native_pyo3` and its exception classes against `_errors.py`, and the parity
//! of the module with the ctypes layer: public names, signatures, error classes and fields, the
//! stubs, the import switch of `__init__.py`, and the package rules (no numpy crate, no `unsafe`).
//!
//! The Python tests run `python3` on the built module. They need the C library of the root
//! workspace (`target/release`, built by the gate step "C library: release build") because the
//! package `pyrmathfluidnetwork` loads it on import.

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
        .map(|tail| tail.split("\n[[").next().unwrap_or(tail))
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
    if !pinned
        || !manifest.contains("abi3 = [\"pyo3/abi3-py311\"]")
        || !pyo3.contains("\"extension-module\"")
    {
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

/// Lays out the package `pyrmathfluidnetwork` with the built module (as a development install does)
/// and runs `python3 -I -c script` on it.
fn run_python(case: &str, script: &str) -> Result<String, String> {
    let site = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(case);
    let package = site.join("pyrmathfluidnetwork");
    fs::create_dir_all(&package).map_err(|e| e.to_string())?;
    let source = root_dir().join("python").join("pyrmathfluidnetwork");
    for entry in fs::read_dir(&source).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_some_and(|x| x == "py" || x == "pyi") {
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
        "import pyrmathfluidnetwork._native_pyo3 as m\nprint(m.__name__)",
    )?;
    if out == "pyrmathfluidnetwork._native_pyo3" {
        Ok(())
    } else {
        Err(format!("module __name__ is {out:?}"))
    }
}

/// Compares the classes of both layers; prints `ok` and the number of classes compared.
const COMPARE: &str = r#"
import types
from pyrmathfluidnetwork import _errors as c
from pyrmathfluidnetwork import _native_pyo3 as p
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
from pyrmathfluidnetwork import _errors as c
from pyrmathfluidnetwork import _native_pyo3 as p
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

/// Runs a script and expects its last printed line.
fn expect(case: &str, script: &str, last: &str) -> Outcome {
    let out = run_python(&format!("parity-{case}"), script)?;
    if out.lines().last() == Some(last) {
        Ok(())
    } else {
        Err(format!("{case} printed {out:?}"))
    }
}

/// Shared Python prelude: the ctypes table, the pyo3 module and the functions it binds.
const COMMON: &str = r"
import inspect, math
import pyrmathfluidnetwork as r
from pyrmathfluidnetwork._functions import FUNCTIONS
from pyrmathfluidnetwork import _native_pyo3 as p
BOUND = sorted(n for n in FUNCTIONS if hasattr(p, n))
";

/// The source modules that the pyo3 module binds so far (the continuation task binds the rest);
/// while the module is partial, `import pyrmathfluidnetwork` keeps every name from the ctypes layer.
const NAMES: &str = r#"
extra = [n for n in dir(p) if callable(getattr(p, n)) and not n[0].isupper()
         and not n.startswith("_") and n != "raise_status" and n not in FUNCTIONS]
assert not extra, extra
done = {"emitter_flow", "pressure_demand", "reynolds", "darcy_friction_factor",
        "darcy_weisbach_loss", "colebrook_friction_factor", "churchill_friction_factor",
        "haaland_friction_factor", "hazen_williams_resistance", "hazen_williams_loss",
        "manning_loss", "minor_loss", "work_len",
        "hazen_williams_loss_rhw", "darcy_weisbach_loss_cw"}
assert BOUND == sorted(n + s for n in done for s in ("", "_f32")), BOUND
complete = len(BOUND) == len(FUNCTIONS)
assert (r.emitter_flow is p.emitter_flow) == (r.InvalidInputError is p.InvalidInputError) == complete
print("ok", len(BOUND))
"#;

#[test]
fn bound_ctypes_public_names_exist_in_pyo3() -> Outcome {
    expect("names", &(COMMON.to_owned() + NAMES), "ok 30")
}

const SIGNATURES: &str = r#"
for name in BOUND:
    a, b = inspect.signature(FUNCTIONS[name]), inspect.signature(getattr(p, name))
    pa = [(q.name, q.kind, q.default) for q in a.parameters.values()]
    pb = [(q.name, q.kind, q.default) for q in b.parameters.values()]
    assert pa == pb, (name, pa, pb)
    assert getattr(p, name).__name__ == FUNCTIONS[name].__name__ == name
print("ok", len(BOUND))
"#;

#[test]
fn signatures_are_equal() -> Outcome {
    expect("signatures", &(COMMON.to_owned() + SIGNATURES), "ok 30")
}

/// Calls both layers with the same inputs: each parameter in turn set to NaN, a negative, zero and
/// infinity, the others at one. Both return the same value or raise the same class, fields, message.
const ERRORS: &str = r#"
def outcome(f, args):
    try:
        return ("value", repr(f(*args)))
    except Exception as e:
        return (type(e).__name__, str(e), sorted(vars(e).items()))
raised = 0
for name in BOUND:
    count = len(inspect.signature(FUNCTIONS[name]).parameters)
    if name.startswith("work_len"):
        cases = [[1] * count, [0] * count, [3] * count]
    else:
        cases = [[base] * count for base in (1.0, 5000.0)]
        for i in range(count):
            for bad in (math.nan, -1.0, 0.0, math.inf):
                cases.append([bad if j == i else 1.0 for j in range(count)])
    for args in cases:
        c, o = outcome(FUNCTIONS[name], args), outcome(getattr(p, name), args)
        assert c == o, (name, args, c, o)
        raised += c[0] != "value"
assert raised > len(BOUND)
print("ok")
"#;

#[test]
fn error_classes_are_equal() -> Outcome {
    expect("errors", &(COMMON.to_owned() + ERRORS), "ok")
}

/// Each public function of the module has a stub with the same parameter names.
const STUBS: &str = r#"
import ast, pathlib
tree = ast.parse(pathlib.Path(p.__file__).with_name("_native_pyo3.pyi").read_text())
stubs = {d.name: [a.arg for a in d.args.args] for d in tree.body if isinstance(d, ast.FunctionDef)}
classes = {d.name for d in tree.body if isinstance(d, ast.ClassDef)}
for n in (n for n in dir(p) if not n.startswith("_")):
    value = getattr(p, n)
    if isinstance(value, type):
        assert n in classes, n
    elif callable(value):
        assert stubs.get(n) == list(inspect.signature(value).parameters), (n, stubs.get(n))
print("ok")
"#;

#[test]
fn stubs_match_the_module() -> Outcome {
    expect("stubs", &(COMMON.to_owned() + STUBS), "ok")
}

/// With a module that binds every public name, `import pyrmathfluidnetwork` takes the functions and
/// error classes from it.
const SWITCH_PRESENT: &str = r#"
import sys, types
fake = types.ModuleType("pyrmathfluidnetwork._native_pyo3")
made = {}
fake.__getattr__ = lambda n: made.setdefault(n, object())
sys.modules["pyrmathfluidnetwork._native_pyo3"] = fake
import pyrmathfluidnetwork as r
from pyrmathfluidnetwork._functions import FUNCTIONS
assert all(getattr(r, n) is getattr(fake, n) for n in FUNCTIONS)
assert r.InvalidInputError is fake.InvalidInputError
print("ok")
"#;

/// With the import of the pyo3 module blocked, every name comes from the ctypes layer.
const SWITCH_ABSENT: &str = r#"
import sys
sys.modules["pyrmathfluidnetwork._native_pyo3"] = None
import pyrmathfluidnetwork as r
from pyrmathfluidnetwork._functions import FUNCTIONS
from pyrmathfluidnetwork._errors import ERRORS
assert all(getattr(r, n) is FUNCTIONS[n] for n in FUNCTIONS)
assert r.InvalidInputError is ERRORS[0]
print("ok")
"#;

#[test]
fn pyo3_is_used_when_present() -> Outcome {
    expect("switch-present", SWITCH_PRESENT, "ok")
}

#[test]
fn ctypes_is_used_when_pyo3_is_absent() -> Outcome {
    expect("switch-absent", SWITCH_ABSENT, "ok")
}

#[test]
fn no_numpy_crate_and_no_unsafe() -> Outcome {
    if read(&package_dir().join("Cargo.toml"))?.contains("numpy") {
        return Err("python/pyo3/Cargo.toml names numpy".to_owned());
    }
    let unsafe_word = ["un", "safe"].concat();
    for entry in fs::read_dir(package_dir().join("src")).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let text = read(&path)?;
        if text
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .any(|w| w == unsafe_word)
        {
            return Err(format!("{} has the keyword", path.display()));
        }
    }
    Ok(())
}

/// The ctypes sparse PCG solve returns the iteration count and a solution whose residual is small,
/// in both precisions, and rejects a work slice that is too short.
const PCG: &str = r#"
import pyrmathfluidnetwork as r
rp, col = [0, 2, 5, 7], [0, 1, 0, 1, 2, 1, 2]
val, b = [4.0, 1.0, 1.0, 3.0, 1.0, 1.0, 2.0], [1.0, 2.0, 3.0]
for f, tol in ((r.sparse_pcg_solve, 1e-10), (r.sparse_pcg_solve_f32, 1e-4)):
    x, w = [0.0] * 3, [0.0] * 12
    it = f(rp, col, val, b, x, w, 1e-6, 50)
    assert 0 < it <= 50, it
    for i in range(3):
        row = sum(val[k] * x[col[k]] for k in range(rp[i], rp[i + 1]))
        assert abs(row - b[i]) < 1e-3, (row, b[i])
    try:
        f(rp, col, val, b, [0.0] * 3, [0.0] * 3, 1e-6, 50)
    except r.InvalidInputError:
        pass
    else:
        raise AssertionError("short work accepted")
print("ok")
"#;

#[test]
fn sparse_pcg_solve_runs_through_ctypes() -> Outcome {
    expect("pcg", PCG, "ok")
}
