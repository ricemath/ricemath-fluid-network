# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and place it in the platform wheel."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1 keeps the command in the wheel package
    from wheel.bdist_wheel import bdist_wheel

ROOT = Path(__file__).resolve().parent.parent
PACKAGE = "pyrmfluidnetwork"
CARGO = ["cargo", "build", "--release", "--locked", "-p", "ricemath-fluid-network-capi"]
# The manifest path selects the repository root workspace from the path of this file.
MANIFEST = ["--manifest-path", str(ROOT / "Cargo.toml")]


def library_name() -> str:
    """Return the shared library file name that cargo writes on this platform."""
    if sys.platform == "win32":
        return "ricemath_fluid_network_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_fluid_network_capi.dylib"
    return "libricemath_fluid_network_capi.so"


class BuildWithLibrary(build_py):
    """Run the release build of the C library and copy it into the build copy of the package."""

    def run(self) -> None:
        """Build the Python files, then add the shared library under `_lib/`."""
        super().run()
        self.spawn([*CARGO, *MANIFEST])
        target = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / target / "release" if target else ROOT / "target" / "release"
        destination = Path(self.build_lib) / PACKAGE / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(release / library_name(), destination / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes loads the library, so no Python ABI applies."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and replace the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class PlatformDistribution(Distribution):
    """Mark the distribution as platform specific so the wheel tag is never `any`."""

    def has_ext_modules(self) -> bool:
        """Report native content: the wheel holds a shared library."""
        return True


setup(
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=PlatformDistribution,
)
