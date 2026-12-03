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
    "direct_fir": ((X, K, 5, 1), (X, [1.0], 4, 0)),
    "wiener_deconvolve": ((X, K, 4.0, 4, 20), (X, [1.0], 1.0, 4, 20)),
    "wiener_deconvolve_nsr": ((X, K, [0.25] * 4, 4, 20), (X, [1.0], [1.0] * 4, 4, 20)),
    "tikhonov_gcv": ((X, K, 0.25, 20), (X, [1.0], 1.0, 20)),
    "richardson_lucy": ((X, K, 2, 4, 16), (X, [1.0], 1, 4, 16)),
}
# Expected hex from one run of the Rust core through the C exports, independent
# of the Python factory; f32 uses struct.pack("<f", v), f64 struct.pack("<d", v).
EXPECTED = {
    "method_cost:0:d": "16:",
    "method_cost:0:f": "16:",
    "method_cost:1:d": "14208:",
    "method_cost:1:f": "14208:",
    "choose_method:0:d": "0:",
    "choose_method:0:f": "0:",
    "choose_method:1:d": "2:",
    "choose_method:1:f": "2:",
    "oaconvolve:0:d": "5:000000000000d03f000000000000e43f000000000000f03f000000000000f63f000000000000e03f",
    "oaconvolve:0:f": "5:0000803e0000203f0000803f0000b03f0000003f",
    "oaconvolve:1:d": "3:000000000000e43f000000000000f03f000000000000f63f",
    "oaconvolve:1:f": "3:0000203f0000803f0000b03f",
    "oacorrelate:0:d": "5:000000000000c03f000000000000e03f000000000000ec3f000000000000f43f000000000000f03f",
    "oacorrelate:0:f": "5:0000003effffff3e0000603f0000a03f0000803f",
    "oacorrelate:1:d": "3:000000000000e03f000000000000ec3f000000000000f43f",
    "oacorrelate:1:f": "3:ffffff3e0000603f0000a03f",
    "convolve_auto:0:d": "5:000000000000d03f000000000000e43f000000000000f03f000000000000f63f000000000000e03f",
    "convolve_auto:0:f": "5:0000803e0000203f0000803f0000b03f0000003f",
    "convolve_auto:1:d": "3:000000000000e43f000000000000f03f000000000000f63f",
    "convolve_auto:1:f": "3:0000203f0000803f0000b03f",
    "correlate_auto:0:d": "5:000000000000c03f000000000000e03f000000000000ec3f000000000000f43f000000000000f03f",
    "correlate_auto:0:f": "5:0000003e0000003f0000603f0000a03f0000803f",
    "correlate_auto:1:d": "3:000000000000e03f000000000000ec3f000000000000f43f",
    "correlate_auto:1:f": "3:0000003f0000603f0000a03f",
    "convolve_batch:0:d": "6:000000000000d03f000000000000e43f000000000000d03f000000000000e83f000000000000f63f000000000000e03f",
    "convolve_batch:0:f": "6:0000803e0000203f0000803e0000403f0000b03f0000003f",
    "convolve_batch:1:d": "4:000000000000d03f000000000000e03f000000000000f03f000000000000f63f",
    "convolve_batch:1:f": "4:0000803e0000003f0000803f0000b03f",
    "correlate_batch:0:d": "6:000000000000c03f000000000000e03f000000000000e03f000000000000d83f000000000000f43f000000000000f03f",
    "correlate_batch:0:f": "6:0000003e0000003f0000003f0000c03e0000a03f0000803f",
    "correlate_batch:1:d": "4:000000000000c03f000000000000d03f000000000000ec3f000000000000f43f",
    "correlate_batch:1:f": "4:0000003e0000803e0000603f0000a03f",
    "convolve_axis:0:d": "6:000000000000d03f000000000000e03f000000000000ec3f000000000000f43f000000000000d83f000000000000e03f",
    "convolve_axis:0:f": "6:0000803e0000003f0000603f0000a03f0000c03e0000003f",
    "convolve_axis:1:d": "4:000000000000d03f000000000000e43f000000000000e83f000000000000f63f",
    "convolve_axis:1:f": "4:0000803e0000203f0000403f0000b03f",
    "correlate_axis:0:d": "6:000000000000c03f000000000000d03f000000000000e43f000000000000f03f000000000000e83f000000000000f03f",
    "correlate_axis:0:f": "6:0000003e0000803e0000203f0000803f0000403f0000803f",
    "correlate_axis:1:d": "4:000000000000c03f000000000000e03f000000000000d83f000000000000f43f",
    "correlate_axis:1:f": "4:0000003e0000003f0000c03e0000a03f",
    "overlap_save:0:d": "5:000000000000d03f000000000000e43f000000000000f03f000000000000f63f000000000000e03f:0000000000000000",
    "overlap_save:0:f": "5:0000803e0000203f0000803f0000b03f0000003f:00000000",
    "overlap_save:1:d": "4:000000000000e03f000000000000f03f000000000000f83f0000000000000040:",
    "overlap_save:1:f": "4:0000003f0000803f0000c03f00000040:",
    "direct_fir:0:d": "5:000000000000d03f000000000000e43f000000000000f03f000000000000f63f000000000000e03f:0000000000000000",
    "direct_fir:0:f": "5:0000803e0000203f0000803f0000b03f0000003f:00000000",
    "direct_fir:1:d": "4:000000000000e03f000000000000f03f000000000000f83f0000000000000040:",
    "direct_fir:1:f": "4:0000003f0000803f0000c03f00000040:",
    "wiener_deconvolve:0:d": "4:182661122661d23fb2211bb2211bf23fda9eedd99eedf93f7a9337799337f93f",
    "wiener_deconvolve:0:f": "4:3009933e0ed9903ff76ccf3f9cbcc93f",
    "wiener_deconvolve:1:d": "4:000000000000d03f000000000000e03f000000000000e83f000000000000f03f",
    "wiener_deconvolve:1:f": "4:0000803e0000003f0000403f0000803f",
    "wiener_deconvolve_nsr:0:d": "4:182661122661d23fb2211bb2211bf23fda9eedd99eedf93f7a9337799337f93f",
    "wiener_deconvolve_nsr:0:f": "4:3009933e0ed9903ff76ccf3f9cbcc93f",
    "wiener_deconvolve_nsr:1:d": "4:000000000000d03f000000000000e03f000000000000e83f000000000000f03f",
    "wiener_deconvolve_nsr:1:f": "4:0000803e0000003f0000403f0000803f",
    "tikhonov_gcv:0:d": "17fa8a43e27aee3f:",
    "tikhonov_gcv:0:f": "13d7733f:",
    "tikhonov_gcv:1:d": "000000000000fe3f:",
    "tikhonov_gcv:1:f": "0000f03f:",
    "richardson_lucy:0:d": "4:aa92ae4d1bf2d13ff0ab21d8c715f43ff84806fccff1fb3f6e666c58e17bfb3f",
    "richardson_lucy:0:f": "4:db908f3e3eaea03f7f8edf3f0bdfdb3f",
    "richardson_lucy:1:d": "4:000000000000e03f000000000000f03f000000000000f83f0000000000000040",
    "richardson_lucy:1:f": "4:0000003f0000803f0000c03f00000040",
}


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
