#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Usage: sdist_install_check.sh <folder with the .tar.gz> <replay results file>
# Installs the source package in a new virtual environment with no built C library, then runs the replay.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <sdist folder> <results file>" >&2; exit 2; }
repo=$(cd "$(dirname "$0")/../.." && pwd)
archives=("$1"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] && [ -f "${archives[0]}" ] || { echo "expected one .tar.gz in $1" >&2; exit 1; }
archive=$(cd "$(dirname "${archives[0]}")" && pwd)/$(basename "${archives[0]}")
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
work=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
trap 'python3 -I -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$work"' EXIT
unset RICEMATH_FLUID_NETWORK_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python.exe"
if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "$archive"
else
  # maturin is only a program: unpack the archive, build the wheel offline, install that wheel.
  mkdir -p "$work/unpack"
  tar -xzf "$archive" -C "$work/unpack"
  src=("$work/unpack"/*/)
  # The [patch.crates-io] paths point to the checked copy of the shared number crate, which the
  # source package does not hold (maturin only packs path dependencies): put the same copy there.
  mkdir -p "${src[0]}vendor/generated"
  cp -R "$repo/vendor/generated/num-core" "${src[0]}vendor/generated/num-core"
  (cd "${src[0]}" && CARGO_TARGET_DIR="$work/target" maturin build --release --offline \
    --interpreter "$py" --out "$work/wheels")
  "$py" -m pip install --quiet --no-deps --no-index "$work"/wheels/*.whl
fi
cd "$work"
"$py" -I - <<'PY'
import importlib.util
from pathlib import Path

spec = importlib.util.find_spec("pyrmathfluidnetwork")
package = Path(spec.origin).parent
if (package / "_lib").exists():
    raise SystemExit(f"the install has a _lib folder: {package / '_lib'}")
import pyrmathfluidnetwork._native as native
from pyrmathfluidnetwork import _native_pyo3

loaded = native.LOADED[0].resolve()
module = Path(_native_pyo3.__file__).resolve()
if loaded != module:
    raise SystemExit(f"the ctypes layer loaded {loaded}, not the module file {module}")
print(f"ctypes layer loaded the module file {module}")
PY
mkdir -p "$work/replay"
cd "$work/replay"
RICEMATH_FLUID_NETWORK_RESULTS="$results" "$py" -m pytest -q -p no:cacheprovider \
  --import-mode=importlib --rootdir=. "$repo/python/tests/test_replay.py"
