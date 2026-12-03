# Copyright (c) 2026 Kevin J. Rice
"""Part 2: method, overlap-add, auto, stream and deconvolution bindings."""

from __future__ import annotations

import array
import ast
import inspect
import struct
from pathlib import Path

import pytest

import ricemath_conv as rc

X, K = [0.5, 1.0, 1.5, 2.0], [0.5, 0.25]
LINEAR = ("oaconvolve", "oacorrelate", "convolve_auto", "correlate_auto")
CASES = {
    "method_cost": ((0, 4, 2, False), (2, 100, 9, True)),
    "choose_method": ((4, 2, False, True), (4096, 256, True, True)),
    **{n: ((X, K, 0, 5, 20), (X, K, 2, 3, 20)) for n in LINEAR},
    **{
        n: ((X, [2, 2], K, 0, 6, 20), (X, [1, 3], K, 1, 4, 20))
        for n in ("convolve_batch", "correlate_batch")
    },
    **{
        n: ((X, [2, 2], 0, K, 0, 6, 20, 5), (X, [2, 2], 1, K, 1, 4, 20, 0))
        for n in ("convolve_axis", "correlate_axis")
    },
    "overlap_save": ((X, K, 2, 5, 20, 1), (X, [1.0], 3, 4, 20, 0)),
    "direct_fir": ((X, K, 4, 1), (X, [1.0], 4, 0)),
    "wiener_deconvolve": ((X, K, 4.0, 4, 20), (X, [1.0], 1.0, 4, 20)),
    "wiener_deconvolve_nsr": ((X, K, [0.25] * 4, 4, 20), (X, [1.0], [1.0] * 4, 4, 20)),
    "tikhonov_gcv": ((X, K, 0.25, 20), (X, [1.0], 1.0, 20)),
    "richardson_lucy": ((X, K, 2, 4, 16), (X, [1.0], 0, 4, 16)),
}
# Expected hex from one run of the Rust core through the C exports, independent
# of the Python factory; f32 uses struct.pack("<f", v), f64 struct.pack("<d", v).
EXPECTED = {}


def bits(values: object, *, single: bool) -> str:
    """Encode little-endian IEEE values."""
    return b"".join(struct.pack("<f" if single else "<d", v) for v in values).hex()


def arguments(name: str, args: tuple, *, single: bool) -> dict:
    """Allocate caller-owned buffers, retaining their visible names."""
    result = dict(zip(inspect.signature(getattr(rc, name)).parameters, args, strict=True))
    for param in ("out", "scratch", "history", "lane"):
        if param in result:
            count = result[param]
            if param == "scratch" and name != "richardson_lucy":
                count *= 2
            result[param] = array.array("f" if single else "d", [0.0] * count)
    return result


def run(name: str, args: tuple, *, single: bool) -> str:
    """Return the result and output/history bits, excluding workspace contents."""
    kwargs = arguments(name, args, single=single)
    result = getattr(rc, name + ("_f32" if single else ""))(**kwargs)
    value = bits([result], single=single) if name == "tikhonov_gcv" else str(result)
    return (
        value
        + ":"
        + ":".join(bits(kwargs[p], single=single) for p in ("out", "history") if p in kwargs)
    )


@pytest.mark.parametrize("name", list(CASES))
@pytest.mark.parametrize("index", [0, 1])
@pytest.mark.parametrize("single", [False, True])
def test_core_bits(name: str, index: int, *, single: bool) -> None:
    """Given two valid inputs, each binding returns the recorded Rust core bits."""
    got = run(name, CASES[name][index], single=single)
    assert got == EXPECTED[f"{name}:{index}:{'f' if single else 'd'}"]


ERRORS = (
    ("method_cost", (9, 4, 2, False), 257, "method", "must be 0, 1 or 2", 0),
    ("oaconvolve", ([], K, 0, 5, 20), 257, "x", "must not be empty", 0),
    ("convolve_auto", ([], K, 0, 5, 20), 257, "x", "must not be empty", 0),
    ("direct_fir", (X, [], 4, 0), 769, "k", "must not be empty", 2),
    (
        "wiener_deconvolve",
        (X, K, 0.0, 4, 20),
        1281,
        "snr",
        "must be finite and greater than zero",
        4,
    ),
)


@pytest.mark.parametrize(("name", "args", "status", "field", "reason", "position"), ERRORS)
@pytest.mark.parametrize("single", [False, True])
def test_error_detail(
    name: str,
    args: tuple,
    status: int,
    field: str,
    reason: str,
    position: int,
    *,
    single: bool,
) -> None:
    """Given an invalid input, preserve the C error class, code and detail."""
    with pytest.raises(rc.InvalidInputError) as caught:
        run(name, args, single=single)
    err = caught.value
    assert (err.status, err.name, err.reason, err.position) == (status, field, reason, position)


def test_signatures() -> None:
    """Given the stubs, every new export has the same public parameters."""
    stub = Path(rc.__file__).with_suffix(".pyi")
    tree = ast.parse(stub.read_text())
    signatures = {
        n.name: [a.arg for a in n.args.args] for n in tree.body if isinstance(n, ast.FunctionDef)
    }
    for base in CASES:
        for suffix in ("", "_f32"):
            name = base + suffix
            assert name in rc.__all__
            assert list(inspect.signature(getattr(rc, name)).parameters) == signatures[name]
