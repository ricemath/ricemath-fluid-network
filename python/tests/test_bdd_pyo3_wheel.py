# Copyright (c) 2026 Kevin J. Rice
"""Check the installed maturin wheel: the pyo3 module, the ctypes layer and the build settings.

Plain pytest (this project has no pytest-bdd). tools/gate.sh runs this file against the wheel that
it installed in a fresh virtual environment. PYRMATHFLUIDNETWORK_WHEEL names the wheel file;
PYRMATHFLUIDNETWORK_ROOT names the repository checkout.
"""

import importlib
import importlib.machinery
import inspect
import os
import sys
import tomllib
import zipfile
from pathlib import Path

import pyrmathfluidnetwork as api
import yaml
from pyrmathfluidnetwork import _errors, _functions

# The compiled extension has a stub but no Python source, so load it by name.
native_pyo3 = importlib.import_module("pyrmathfluidnetwork._native_pyo3")

PLATFORMS = [
    ("linux-x86_64", "ubuntu-24.04"),
    ("linux-aarch64", "ubuntu-24.04-arm"),
    ("linux-i686", "ubuntu-24.04"),
    ("musllinux-x86_64", "ubuntu-24.04"),
    ("musllinux-aarch64", "ubuntu-24.04-arm"),
    ("macos-x86_64", "macos-15-intel"),
    ("macos-arm64", "macos-15"),
    ("windows-x64", "windows-2025"),
    ("windows-arm64", "windows-11-arm"),
]


def root() -> Path:
    """Return the repository checkout that the gate names."""
    path = os.environ.get("PYRMATHFLUIDNETWORK_ROOT")
    assert path, "PYRMATHFLUIDNETWORK_ROOT must name the repository checkout"
    return Path(path)


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when imported, then _native_pyo3 is the compiled abi3 module."""
    assert sys.modules["pyrmathfluidnetwork._native_pyo3"] is native_pyo3
    assert vars(api)["_native_pyo3"] is native_pyo3
    native_file = native_pyo3.__file__
    package_file = api.__file__
    assert native_file is not None, "the pyo3 module must be loaded from a file"
    assert package_file is not None, "pyrmathfluidnetwork must be loaded from a file"
    origin = Path(native_file)
    assert origin.parent == Path(package_file).parent, (
        "loaded from the installed package"
    )
    assert origin.name.endswith(".abi3.so") or origin.suffix == ".pyd", origin
    assert any(
        origin.name.endswith(s) for s in importlib.machinery.EXTENSION_SUFFIXES
    ), origin


def has_native_module(names: set[str]) -> bool:
    """Return True when the file list holds an _native_pyo3 extension module for any platform.

    Linux and macOS abi3 builds name it _native_pyo3.abi3.so; Windows abi3 builds name it
    _native_pyo3.pyd, with no abi3 part. Both are accepted.
    """
    prefix = "pyrmathfluidnetwork/_native_pyo3."
    return any(
        n.startswith(prefix) and (".abi3." in n or n.endswith(".pyd")) for n in names
    )


def has_c_library(names: set[str]) -> bool:
    """Return True when the file list holds the C library under _lib/ for any platform.

    Linux names it libricemath_fluid_network_capi.so, macOS libricemath_fluid_network_capi.dylib;
    Windows has no lib prefix: ricemath_fluid_network_capi.dll. All three are accepted.
    """
    accepted = {
        "pyrmathfluidnetwork/_lib/libricemath_fluid_network_capi.so",
        "pyrmathfluidnetwork/_lib/libricemath_fluid_network_capi.dylib",
        "pyrmathfluidnetwork/_lib/ricemath_fluid_network_capi.dll",
    }
    return any(n in accepted for n in names)


def test_c_library_names() -> None:
    """Given each C library name, when checked, then it passes and other lists fail."""
    assert has_c_library({"pyrmathfluidnetwork/_lib/libricemath_fluid_network_capi.so"})
    assert has_c_library(
        {"pyrmathfluidnetwork/_lib/libricemath_fluid_network_capi.dylib"}
    )
    assert has_c_library({"pyrmathfluidnetwork/_lib/ricemath_fluid_network_capi.dll"})
    assert not has_c_library(set())
    assert not has_c_library({"pyrmathfluidnetwork/_lib/other.dll"})
    assert not has_c_library({"pyrmathfluidnetwork/libricemath_fluid_network_capi.so"})


def test_native_module_names() -> None:
    """Given extension names, when checked, then only a missing abi3 module fails."""
    base = "pyrmathfluidnetwork/"
    layer = {
        f"{base}{n}"
        for n in (
            "__init__.py",
            "_errors.py",
            "_functions.py",
            "_native.py",
            "py.typed",
        )
    }
    assert not has_native_module(
        layer | {f"{base}_native_pyo3.cpython-311-x86_64-linux-gnu.so"}
    )
    assert has_native_module(layer | {f"{base}_native_pyo3.abi3.so"})
    assert has_native_module(layer | {f"{base}_native_pyo3.pyd"})
    assert has_native_module(
        layer | {f"{base}_native_pyo3.abi3.so", f"{base}_native_pyo3.pyd"}
    )
    assert not has_native_module(layer)


def test_windows_wheel_file_list_is_accepted(tmp_path: Path) -> None:
    """Given Windows wheel files, when checked, then only a missing module fails."""
    layer = [
        f"pyrmathfluidnetwork/{n}"
        for n in (
            "__init__.py",
            "_errors.py",
            "_functions.py",
            "_native.py",
            "py.typed",
        )
    ]
    wheel_name = "pyrmathfluidnetwork-0.0.0-cp311-abi3-win_amd64.whl"
    with_pyd = tmp_path / wheel_name
    with zipfile.ZipFile(with_pyd, "w") as z:
        for n in (*layer, "pyrmathfluidnetwork/_native_pyo3.pyd"):
            z.writestr(n, b"")
    assert "-cp311-abi3-" in with_pyd.name
    assert has_native_module(set(zipfile.ZipFile(with_pyd).namelist()))
    without = tmp_path / ("no-" + wheel_name)
    with zipfile.ZipFile(without, "w") as z:
        for n in layer:
            z.writestr(n, b"")
    assert not has_native_module(set(zipfile.ZipFile(without).namelist()))


def test_wheel_holds_both_layers() -> None:
    """Given the built wheel, when its file list is read, then both layers are in it."""
    wheel = os.environ.get("PYRMATHFLUIDNETWORK_WHEEL")
    assert wheel, "PYRMATHFLUIDNETWORK_WHEEL must name the built wheel"
    assert "-cp311-abi3-" in Path(wheel).name
    names = set(zipfile.ZipFile(wheel).namelist())
    assert has_native_module(names), "the wheel needs an _native_pyo3 extension module"
    for layer in (
        "__init__.py",
        "_errors.py",
        "_functions.py",
        "_native.py",
        "py.typed",
    ):
        assert f"pyrmathfluidnetwork/{layer}" in names, layer
    assert has_c_library(names), (
        "the wheel needs the C library under pyrmathfluidnetwork/_lib/"
    )


def test_maturin_settings() -> None:
    """Given python/pyproject.toml, when parsed, then maturin builds the abi3 pyo3 module."""
    project = tomllib.loads((root() / "python" / "pyproject.toml").read_text())
    assert project["build-system"]["build-backend"] == "maturin"
    maturin = project["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmathfluidnetwork._native_pyo3"
    assert "features" not in maturin
    cargo = tomllib.loads((root() / "python" / "pyo3" / "Cargo.toml").read_text())
    assert cargo["features"]["default"] == ["abi3"]
    assert cargo["features"]["abi3"] == ["pyo3/abi3-py311"]
    assert cargo["features"]["free-threaded"] == []


def test_workflow_builds_without_publish() -> None:
    """Given wheels.yml, when parsed, then every platform builds before publish."""
    text = (root() / ".github" / "workflows" / "wheels.yml").read_text()
    workflow = yaml.safe_load(text)
    assert "secrets" not in text
    job = workflow["jobs"]["wheels"]
    matrix = [(i["name"], i["os"]) for i in job["strategy"]["matrix"]["include"]]
    assert matrix == PLATFORMS
    assert "maturin" in text
    assert not any("publish" in str(step).lower() for step in job["steps"])
    assert set(workflow["jobs"]) == {"wheels", "sdist", "freethreaded", "publish"}
    assert workflow["jobs"]["publish"]["needs"] == "wheels"


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, when read, then it names the pyo3 module and the overhead note."""
    text = (root() / "docs" / "python.md").read_text()
    assert "pyrmathfluidnetwork._native_pyo3" in text
    assert "call overhead" in text.lower()
    assert "maturin" in text


def test_shared_names_match() -> None:
    """Given both layers, when the pyo3 names are compared, then signatures and errors agree."""
    bound = [name for name in _functions.FUNCTIONS if hasattr(native_pyo3, name)]
    assert bound, "the pyo3 module binds functions"
    for name in bound:
        ctypes_signature = inspect.signature(_functions.FUNCTIONS[name])
        pyo3_signature = inspect.signature(getattr(native_pyo3, name))
        assert list(ctypes_signature.parameters) == list(pyo3_signature.parameters), (
            name
        )
    for error in (*_errors.ERRORS, _errors.FluidNetworkError):
        twin = getattr(native_pyo3, error.__name__)
        assert [b.__name__ for b in twin.__mro__] == [b.__name__ for b in error.__mro__]
