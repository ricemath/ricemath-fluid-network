# pyrmathfluidnetwork wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel on each platform below.
It uses `PyO3/maturin-action`.
Each wheel is an abi3 wheel for Python 3.11 and later.
The Python tag is `cp311` and the ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `manylinux_*_x86_64` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux_*_aarch64` |
| macOS | x86_64 | `macos-15-intel` | `macosx_*_x86_64` |
| macOS | arm64 | `macos-15` | `macosx_*_arm64` |
| Windows | AMD64 | `windows-2022` | `win_amd64` |

The workflow sets `manylinux: auto` for the Linux wheels.
It builds no musllinux wheel.
It sets no minimum glibc version and no minimum macOS version.
A wheel with `py3-none` tags is not built.

## What is inside a wheel

A wheel built with the gate command holds these files:

- The compiled pyo3 module `pyrmathfluidnetwork/_native_pyo3.abi3.so` (a `.pyd` file on Windows).
- The C library in `pyrmathfluidnetwork/_lib/`.
- The ctypes layer: `_native.py`, `_functions.py` and `_errors.py`.
- `__init__.py` and the stub files `__init__.pyi` and `_native_pyo3.pyi`.
- The marker file `py.typed`.
- The files `LICENSE-MIT` and `LICENSE-APACHE`.
- A software bill of materials file in the `dist-info` folder.

The package functions come from the ctypes layer over the bundled C library.
The compiled module binds only a part of the functions.
The notes in [python-notes.md](python-notes.md) say how to see the layer in use.

## Dependencies

The package has no runtime dependency.
The `dependencies` list in `python/pyproject.toml` is empty.
The build needs `maturin` 1.9 or later and before 2.

## Source distribution

No workflow step builds a source distribution.
To build from source, see [python-install.md](python-install.md).

## How a release is made

The workflow `wheels.yml` starts on a tag that begins with `py-v` and on a manual start.
Each job builds the C library for the platform and builds the wheel.
Each job installs the wheel in a fresh virtual environment.
It runs `python/tests/test_replay.py` and `python/tests/test_bdd_pyo3_wheel.py` against it.
The job keeps the wheel as a workflow artifact.

A tag `py-v<version>` also starts the `publish` job.
It checks that the version in `python/pyproject.toml` equals the tag.
It checks that each file in `dist` starts with `pyrmathfluidnetwork-`.
It uploads the wheels to PyPI with trusted publishing.
It uses no token and no secret.
The steps of a release are in [python-release.md](python-release.md).
