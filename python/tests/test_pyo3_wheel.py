# Copyright (c) 2026 Kevin J. Rice
"""Check the maturin wheel: its build settings, its contents, its workflow and the module in use."""

from __future__ import annotations

import array
import importlib
import inspect
import os
import re
import struct
import sysconfig
import tomllib
import zipfile
from pathlib import Path

import pyrmathconv as rc
from pyrmathconv import _functions

# The compiled module has only a .pyi stub in the source tree, so import it by name at run time.
_native_pyo3 = importlib.import_module("pyrmathconv._native_pyo3")
REPO = Path(__file__).resolve().parents[2]
WHEEL_VAR = "RICEMATH_CONV_WHEEL"
# The platforms of the pinned wheels template: (name, runner).
PLATFORMS = {
    ("linux-x86_64", "ubuntu-24.04"),
    ("linux-aarch64", "ubuntu-24.04-arm"),
    ("linux-i686", "ubuntu-24.04"),
    ("musllinux-x86_64", "ubuntu-24.04"),
    ("musllinux-aarch64", "ubuntu-24.04-arm"),
    ("macos-x86_64", "macos-15-intel"),
    ("macos-arm64", "macos-15"),
    ("windows-x64", "windows-2025"),
    ("windows-arm64", "windows-11-arm"),
}


def test_installed_wheel_uses_compiled_module() -> None:
    """Given the installed wheel, the compiled module is used.

    `import pyrmathconv` loads pyrmathconv._native_pyo3.
    """
    path = Path(_native_pyo3.__file__ or "")
    assert path.parent == Path(rc.__file__ or "").parent, path
    assert path.suffix == ".pyd" or ".abi3." in path.name, path
    assert path.suffix in {".so", ".pyd"}, path
    assert REPO / "python" not in path.parents, f"{path} is the source tree, not the wheel"
    assert _native_pyo3.__name__ == "pyrmathconv._native_pyo3"
    assert path.resolve().is_relative_to(Path(sysconfig.get_path("platlib")).resolve())
    for name in _functions.PUBLIC:
        assert inspect.unwrap(getattr(rc, name)) is inspect.unwrap(
            getattr(_native_pyo3, name),
        ), name
    x, k = array.array("d", [1.0, 2.0]), array.array("d", [1.0])
    public_out, compiled_out = array.array("d", [0.0, 0.0]), array.array("d", [0.0, 0.0])
    assert rc.convolve(x, k, rc.Mode.FULL, memoryview(public_out)) == (
        _native_pyo3.convolve(x, k, rc.Mode.FULL, memoryview(compiled_out))
    )
    assert struct.pack("2d", *public_out) == struct.pack("2d", *compiled_out)
    assert rc.ConvError is _native_pyo3.ConvError


def test_wheel_contents_and_abi3_tag() -> None:
    """Given the wheel, it holds the pyo3 module, the ctypes layer and the stubs (cp311-abi3)."""
    given = os.environ.get(WHEEL_VAR)
    assert given, f"{WHEEL_VAR} must name the built wheel"
    wheel = Path(given)
    pattern = r"pyrmathconv-0\.1\.2-cp311-abi3-[A-Za-z0-9_.]+\.whl"
    assert re.fullmatch(pattern, wheel.name), wheel.name
    with zipfile.ZipFile(wheel) as archive:
        names = set(archive.namelist())
        tags = archive.read("pyrmathconv-0.1.2.dist-info/WHEEL").decode()
    assert any(re.fullmatch(r"pyrmathconv/_native_pyo3\.(abi3\.so|pyd)", name) for name in names), (
        names
    )
    for name in (
        "pyrmathconv/__init__.py",
        "pyrmathconv/_native.py",
        "pyrmathconv/_functions.py",
        "pyrmathconv/_errors.py",
        "pyrmathconv/__init__.pyi",
        "pyrmathconv/_native_pyo3.pyi",
        "pyrmathconv/py.typed",
    ):
        assert name in names, name
    assert any(name.startswith("pyrmathconv/_lib/") for name in names), (
        "no C library for the ctypes layer"
    )
    assert "Tag: cp311-abi3-" in tags, tags


def test_pyproject_builds_with_maturin() -> None:
    """Given python/pyproject.toml, the backend is maturin with pyo3 bindings and module name."""
    data = tomllib.loads((REPO / "python" / "pyproject.toml").read_text(encoding="utf-8"))
    assert data["build-system"]["build-backend"] == "maturin"
    assert any(req.startswith("maturin") for req in data["build-system"]["requires"])
    maturin = data["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmathconv._native_pyo3"
    assert "setuptools" not in data.get("tool", {})
    manifest = (REPO / "python" / maturin["manifest-path"]).read_text(encoding="utf-8")
    assert 'features = ["extension-module"]' in manifest
    assert 'default = ["abi3"]' in manifest
    assert 'abi3 = ["pyo3/abi3-py311"]' in manifest
    assert "free-threaded = []" in manifest


def test_wheels_workflow_publishes_only_on_tag() -> None:
    """Given wheels.yml, it builds with maturin and uploads only in the tag-gated job."""
    text = (REPO / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    for action in ("actions/setup-python", "dtolnay/rust-toolchain"):
        assert re.search(rf"uses: {re.escape(action)}@[0-9a-f]{{40}} ", text)
    assert "cibuildwheel" not in text
    found = set(re.findall(r"- \{ name: ([\w.-]+), os: ([\w.-]+)", text))
    assert found == PLATFORMS, found
    assert set(re.findall(r'image: "([^"]+)"', text)) == {
        "quay.io/pypa/manylinux2014_x86_64",
        "quay.io/pypa/manylinux2014_aarch64",
        "quay.io/pypa/manylinux2014_i686",
        "quay.io/pypa/musllinux_1_2_x86_64",
        "quay.io/pypa/musllinux_1_2_aarch64",
    }
    assert set(re.findall(r"name: ([\w.-]+), os: [\w.-]+, arch: (\w+)", text)) == {
        ("macos-x86_64", "x64"),
        ("macos-arm64", "arm64"),
        ("windows-x64", "x64"),
        ("windows-arm64", "arm64"),
    }
    assert (
        '"$py/python" -m maturin build --release --locked --out ../wheelhouse' in text
    )
    assert "python -m maturin build --release --locked --out ../wheelhouse" in text
    assert "export RUSTUP_TOOLCHAIN=stable" in text
    assert "RUSTUP_TOOLCHAIN: stable" in text
    assert '\non:\n  push:\n    tags: ["py-v*"]\n  workflow_dispatch:\n\n' in text
    build, marker, publish = text.partition("\n  publish:\n")
    assert marker, "no publish job"
    assert "\n    needs: wheels\n" in publish
    assert "\n    if: startsWith(github.ref, 'refs/tags/py-v')\n" in publish
    assert publish.count("id-token: write") == 1
    for word in ("gh-action-pypi-publish", "id-token", "upload_url"):
        assert word not in build, word
    for word in ("secrets", "twine", "password:"):
        assert word not in text.lower(), word


def test_docs_name_the_compiled_module() -> None:
    """Given docs/python.md, it says the wheel uses the pyo3 module and notes the call overhead."""
    text = (REPO / "docs" / "python.md").read_text(encoding="utf-8")
    assert "pyrmathconv._native_pyo3" in text
    assert "maturin" in text
    assert re.search(r"call overhead", text, re.IGNORECASE)
    assert "ctypes" in text
