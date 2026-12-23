# Copyright (c) 2026 Kevin J. Rice
"""Tests of the ctypes package, part 1: mode, circular, direct and fftconv functions."""

from __future__ import annotations

import array
import ast
import inspect
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

import pyrmathconv as rc
import pytest
from pyrmathconv import _functions

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyrmathconv"
XA, KA = [0.5, 1.0, 1.5], [0.5, 0.25]
XB, KB = [1.0, -2.0, 0.75, 3.0], [0.125, 1.0, -0.5]
LEN_FUNCTIONS = ("fft_len", "fft_scratch_len", "oa_block_len", "oa_scratch_len")
# name -> two argument tuples; an int under "out"/"scratch" is the buffer length.
CASES: dict[str, tuple[tuple[object, ...], tuple[object, ...]]] = {
    "output_len": ((5, 3, 0), (7, 4, 2)),
    **dict.fromkeys(LEN_FUNCTIONS, ((5, 3), (100, 9))),
    "stream_scratch_len": ((3, 8), (9, 32)),
    "wiener_scratch_len": ((4,), (32,)),
    "circular_convolve": ((XA, [0.5, 0.25, 0.0], 3), (XB, [0.125, 1.0, -0.5, 0.0], 4)),
    "circular_correlate": ((XA, [0.5, 0.25, 0.0], 3), (XB, [0.125, 1.0, -0.5, 0.0], 4)),
    "circular_convolve_2d": (
        (XA + XA, 2, [0.5, 0.25, 0.0], 1, 6),
        (XB, 2, [1.0, 0.5], 1, 4),
    ),
    "circular_correlate_2d": (
        (XA + XA, 2, [0.5, 0.25, 0.0], 1, 6),
        (XB, 2, [1.0, 0.5], 1, 4),
    ),
    "convolve": ((XA, KA, 0, 4), (XB, KB, 1, 4)),
    "correlate": ((XA, KA, 0, 4), (XB, KB, 2, 2)),
    "fftconvolve": ((XA, KA, 0, 4, 16), (XB, KB, 1, 4, 32)),
    "fftcorrelate": ((XA, KA, 0, 4, 16), (XB, KB, 2, 2, 32)),
}


def expect(ok: object) -> None:
    """Fail the test when `ok` is false."""
    if not ok:
        pytest.fail("expectation failed")


def bits(values: array.array, *, single: bool) -> str:
    """Return the hex of the little-endian IEEE bits of `values`."""
    return b"".join(struct.pack("<f" if single else "<d", v) for v in values).hex()


def run(
    name: str, args: tuple[object, ...], *, single: bool, reference: bool = False
) -> str:
    """Call one function; return the result and the output buffer bits."""
    code = "f" if single else "d"
    public = name + ("_f32" if single else "")
    function = _functions.PUBLIC[public] if reference else getattr(rc, public)
    buffers = []
    call_args = []
    params = [
        p.name
        for p in inspect.signature(function).parameters.values()
        if p.kind == inspect.Parameter.POSITIONAL_OR_KEYWORD
    ]
    for param, arg in zip(params, args, strict=True):
        if param in {"out", "scratch"}:
            buf = array.array(code, [0.0] * (2 * arg if param == "scratch" else arg))
            buffers.append(buf)
            call_args.append(buf)
        else:
            call_args.append(arg)
    result = function(*call_args)
    return f"{result}:" + "".join(bits(b, single=single) for b in buffers[:1])


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize("index", [0, 1])
@pytest.mark.parametrize("name", list(CASES))
def test_bits_of_the_core(name: str, index: int, *, single: bool) -> None:
    """Each function returns the Rust core bits for two valid inputs."""
    key = f"{name}:{index}:{'f' if single else 'd'}"
    got = run(name, CASES[name][index], single=single)
    if os.environ.get("RICEMATH_CONV_PRINT"):
        sys.stderr.write(f'    "{key}": "{got}",\n')
    else:
        expected = run(name, CASES[name][index], single=single, reference=True)
        assert got == expected, (key, got, expected)


ERRORS = [
    ("output_len", (5, 3, 9), 769, "mode", 2),
    ("fft_scratch_len", (0, 3), None, None, None),
    ("convolve", ([], KA, 0, 4), None, None, None),
    ("circular_convolve", (XA, [0.5] * 4, 3), None, None, None),
    ("fftconvolve", (XA, KA, 0, 4, 1), None, None, None),
]


@pytest.mark.parametrize("case", ERRORS)
@pytest.mark.parametrize("single", [False, True])
def test_error_class(
    case: tuple[str, tuple[object, ...], int | None, str | None, int | None],
    *,
    single: bool,
) -> None:
    """An error input raises the class with the status, name and position of the C call."""
    name, args, status, field, position = case
    try:
        run(name, args, single=single)
    except rc.ConvError as err:
        shift = 0 if err.position is None else (err.position + 1) << 8
        expect(err.status == err.kind | shift)
        if status is not None:
            expect((err.status, err.name, err.position) == (status, field, position))
            expect(err.reason == "must be 0, 1 or 2")
    else:
        pytest.fail("no error raised")


def stub_signatures() -> dict[str, list[str]]:
    """Return the parameter names of each function of the stub file."""
    tree = ast.parse((PACKAGE / "__init__.pyi").read_text())
    return {
        n.name: [a.arg for a in (*n.args.args, *n.args.kwonlyargs)]
        for n in tree.body
        if isinstance(n, ast.FunctionDef)
    }


def test_stub_names_and_parameters() -> None:
    """Every function of `__all__` is in the stub with the same parameter names."""
    stub = stub_signatures()
    functions = [n for n in rc.__all__ if inspect.isfunction(getattr(rc, n))]
    expect(set(functions) == set(stub))
    for name in functions:
        assert stub[name] == list(inspect.signature(getattr(rc, name)).parameters), name
    for name in rc.__all__:
        expect(hasattr(rc, name))


def test_version_is_the_crate_version() -> None:
    """`__version__` equals the version of Cargo.toml."""
    text = (ROOT / "Cargo.toml").read_text()
    match = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    expect(match is not None)
    expect(rc.__version__ == match.group(1))  # type: ignore[union-attr]


def test_missing_library_fails_the_import(tmp_path: Path) -> None:
    """A missing RICEMATH_CONV_LIB file makes the import fail with LibraryNotFoundError."""
    env = {
        **os.environ,
        "RICEMATH_CONV_LIB": str(tmp_path / "none.so"),
        "PYTHONPATH": "python",
    }
    done = subprocess.run(
        [sys.executable, "-c", "import pyrmathconv"],
        env=env,
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    expect(done.returncode != 0)
    expect("LibraryNotFoundError" in done.stderr)
