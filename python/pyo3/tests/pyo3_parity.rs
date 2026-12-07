// Copyright (c) 2026 Kevin J. Rice
//! Parity of the pyo3 module `pyrmfluidnetwork._native_pyo3` with the ctypes layer: public names,
//! signatures, error classes and fields, the stubs, the import switch of `__init__.py`, and the
//! package rules (no numpy crate, no `unsafe`).
//!
//! The Python tests run `python3` on the built module and need the C library of the root
//! workspace (`target/release`), as the tests of `pyo3_module.rs` do.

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

/// The built cdylib of this package: the nearest `lib_native_pyo3.so` in a folder above the test
/// executable (the profile folder, for the classic and the newer build-dir layouts).
fn built_module() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    exe.ancestors()
        .map(|dir| dir.join("lib_native_pyo3.so"))
        .find(|library| library.is_file())
        .ok_or_else(|| format!("lib_native_pyo3.so is not built above {}", exe.display()))
}

/// Lays out the package `pyrmfluidnetwork` with the built module and its stub, and runs
/// `python3 -I -c script` on it.
fn run_python(case: &str, script: &str) -> Result<String, String> {
    let site = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("parity-{case}"));
    let package = site.join("pyrmfluidnetwork");
    fs::create_dir_all(&package).map_err(|e| e.to_string())?;
    let source = root_dir().join("python").join("pyrmfluidnetwork");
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

/// Runs a script and expects its last printed line.
fn expect(case: &str, script: &str, last: &str) -> Outcome {
    let out = run_python(case, script)?;
    if out.lines().last() == Some(last) {
        Ok(())
    } else {
        Err(format!("{case} printed {out:?}"))
    }
}

/// Shared Python prelude: the ctypes table, the pyo3 module and the functions it binds.
const COMMON: &str = r#"
import inspect, math
from pyrmfluidnetwork._functions import FUNCTIONS
from pyrmfluidnetwork import _native_pyo3 as p
BOUND = sorted(n for n in FUNCTIONS if hasattr(p, n))
"#;

/// The source modules that the pyo3 module binds so far; the continuation task binds the rest.
const NAMES: &str = r#"
extra = [n for n in dir(p) if callable(getattr(p, n)) and not n[0].isupper()
         and not n.startswith("_") and n != "raise_status" and n not in FUNCTIONS]
assert not extra, extra
done = {"emitter_flow", "pressure_demand", "reynolds", "darcy_friction_factor",
        "darcy_weisbach_loss", "colebrook_friction_factor", "churchill_friction_factor",
        "haaland_friction_factor", "hazen_williams_resistance", "hazen_williams_loss",
        "manning_loss", "minor_loss", "work_len"}
assert BOUND == sorted(n + s for n in done for s in ("", "_f32")), BOUND
print("ok", len(BOUND))
"#;

#[test]
fn bound_ctypes_public_names_exist_in_pyo3() -> Outcome {
    expect("names", &(COMMON.to_owned() + NAMES), "ok 26")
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
    expect("signatures", &(COMMON.to_owned() + SIGNATURES), "ok 26")
}

/// Calls both layers with the same inputs: each parameter in turn set to NaN, to a negative and
/// to zero, the others at one or at a large value. Both layers return the same value or raise the
/// same class with the same fields and message.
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
                args = [1.0] * count
                args[i] = bad
                cases.append(args)
    for args in cases:
        c, r = outcome(FUNCTIONS[name], args), outcome(getattr(p, name), args)
        assert c == r, (name, args, c, r)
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
names = [n for n in dir(p) if not n.startswith("_")]
for n in names:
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

/// With a module that binds every public name, `import pyrmfluidnetwork` takes the functions and
/// error classes from it; with the import blocked, or with the partial module, from ctypes.
const SWITCH_PRESENT: &str = r#"
import sys, types
from pyrmfluidnetwork._functions import FUNCTIONS
from pyrmfluidnetwork._errors import ERRORS
fake = types.ModuleType("pyrmfluidnetwork._native_pyo3")
for n in [*FUNCTIONS, "FluidNetworkError", *(e.__name__ for e in ERRORS)]:
    setattr(fake, n, object())
sys.modules["pyrmfluidnetwork._native_pyo3"] = fake
import pyrmfluidnetwork as r
assert all(getattr(r, n) is getattr(fake, n) for n in FUNCTIONS)
assert r.InvalidInputError is fake.InvalidInputError
print("ok")
"#;

const SWITCH_ABSENT: &str = r#"
import sys
sys.modules["pyrmfluidnetwork._native_pyo3"] = None
import pyrmfluidnetwork as r
from pyrmfluidnetwork._functions import FUNCTIONS
from pyrmfluidnetwork._errors import ERRORS
assert all(getattr(r, n) is FUNCTIONS[n] for n in FUNCTIONS)
assert r.InvalidInputError is ERRORS[0]
print("ok")
"#;

const SWITCH_PARTIAL: &str = r#"
import pyrmfluidnetwork as r
from pyrmfluidnetwork._functions import FUNCTIONS
from pyrmfluidnetwork._errors import ERRORS
complete = all(hasattr(r._native_pyo3, n) for n in FUNCTIONS)
source = "pyo3" if r.emitter_flow is r._native_pyo3.emitter_flow else "ctypes"
assert source == ("pyo3" if complete else "ctypes"), source
assert (r.InvalidInputError is ERRORS[0]) == (source == "ctypes")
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
fn functions_and_errors_come_from_one_layer() -> Outcome {
    expect("switch-partial", SWITCH_PARTIAL, "ok")
}

#[test]
fn no_numpy_crate_and_no_unsafe() -> Outcome {
    let manifest = read(&package_dir().join("Cargo.toml"))?;
    if manifest.contains("numpy") {
        return Err("python/pyo3/Cargo.toml names numpy".to_owned());
    }
    let unsafe_word = ["un", "safe"].concat();
    for entry in fs::read_dir(package_dir().join("src")).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let text = read(&path)?;
        let found = text
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .any(|word| word == unsafe_word);
        if found {
            return Err(format!("{} has the keyword", path.display()));
        }
    }
    Ok(())
}
