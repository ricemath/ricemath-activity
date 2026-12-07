# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it in the platform wheel of pyrmactivity."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
HEADER = ROOT / "capi/include/ricemath_activity.h"


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_activity_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_activity_capi.dylib"
    return "libricemath_activity_capi.so"


class CargoBuildPy(build_py):
    """Run cargo in the repository root and copy the library and header into _lib/."""

    def run(self) -> None:
        """Build the Python files, then add the release C library of this platform."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is not installed; it is needed to build the C library"
            raise RuntimeError(message)
        # The manifest path makes cargo build the repository workspace from any directory.
        manifest = str(ROOT / "Cargo.toml")
        package = ["-p", "ricemath-activity-capi", "--manifest-path", manifest]
        self.spawn([cargo, "build", "--release", "--locked", *package])
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target/release"
        library = release / library_name()
        if not library.is_file():
            message = f"cargo did not build {library}"
            raise RuntimeError(message)
        destination = Path(self.build_lib) / "pyrmactivity" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(library, destination / library.name)
        shutil.copy2(HEADER, destination / HEADER.name)


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: one wheel per platform for every Python 3."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; the ctypes library has no CPython ABI."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """Report a binary part so that the wheel is never tagged -any."""

    def has_ext_modules(self) -> bool:
        """Return True: the wheel holds a native library."""
        return True


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": CargoBuildPy, "bdist_wheel": PlatformWheel},
)
