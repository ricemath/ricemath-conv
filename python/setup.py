# Copyright (c) 2026 Kevin J. Rice
"""Build the platform wheel of pyrmconv: compile the C library with cargo and put it in `_lib/`."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
LICENSES = ("LICENSE-MIT", "LICENSE-APACHE")


def library_name() -> str:
    """Return the file name of the C library on this platform."""
    if sys.platform == "darwin":
        return "libricemath_conv_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_conv_capi.dll"
    return "libricemath_conv_capi.so"


def cargo_command() -> list[str]:
    """Return the release build command of the C library in the repository root."""
    cargo = shutil.which("cargo")
    if cargo is None:
        msg = "cargo is not installed; it is needed to build the C library"
        raise RuntimeError(msg)
    manifest = str(REPO / "Cargo.toml")
    package = ["-p", "ricemath-conv-capi"]
    return [cargo, "build", "--release", "--locked", "--manifest-path", manifest, *package]


def built_library() -> Path:
    """Return the path of the library that the cargo build made."""
    release = REPO / "target"
    triple = os.environ.get("CARGO_BUILD_TARGET")
    if triple:
        release /= triple
    path = release / "release" / library_name()
    if not path.is_file():
        msg = f"the cargo build made no library at {path}"
        raise FileNotFoundError(msg)
    return path


class BuildPyWithLibrary(build_py):
    """Copy the pure Python files, then the C library into the build copy of `pyrmconv/_lib/`."""

    def run(self) -> None:
        """Run the standard step and add the library."""
        super().run()
        target = Path(self.build_lib) / "pyrmconv" / "_lib"
        target.mkdir(parents=True, exist_ok=True)
        subprocess.run(cargo_command(), cwd=REPO, check=True)
        shutil.copy2(built_library(), target / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: any Python 3, one platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with a native library, so the wheel is never `-any`."""

    def has_ext_modules(self) -> bool:
        """Report a native part."""
        return True


for name in LICENSES:
    if (REPO / name).is_file():
        shutil.copy2(REPO / name, HERE / name)

setup(
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=BinaryDistribution,
)
