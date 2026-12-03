# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table by one factory."""

from __future__ import annotations

import ctypes
import dataclasses
import enum
import inspect
from typing import TYPE_CHECKING

from ricemath_conv import _native
from ricemath_conv._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable

# name -> parameter names in the order of the Rust function (output buffer before scratch).
FUNCTIONS: dict[str, tuple[str, ...]] = {
    "output_len": ("nx", "nk", "mode"),
    "fft_len": ("nx", "nk"),
    "fft_scratch_len": ("nx", "nk"),
    "oa_block_len": ("nx", "nk"),
    "oa_scratch_len": ("nx", "nk"),
    "stream_scratch_len": ("nk", "block"),
    "wiener_scratch_len": ("ny",),
    "circular_convolve": ("x", "k", "out"),
    "circular_correlate": ("x", "k", "out"),
    "circular_convolve_2d": ("x", "rows", "k", "k_rows", "out"),
    "circular_correlate_2d": ("x", "rows", "k", "k_rows", "out"),
    "convolve": ("x", "k", "mode", "out"),
    "correlate": ("x", "k", "mode", "out"),
    "fftconvolve": ("x", "k", "mode", "out", "scratch"),
    "fftcorrelate": ("x", "k", "mode", "out", "scratch"),
}


class Mode(enum.IntEnum):
    """Output mode."""

    FULL = 0
    SAME = 1
    VALID = 2


class Method(enum.IntEnum):
    """Convolution method."""

    DIRECT = 0
    FFT = 1
    OVERLAP_ADD = 2


@dataclasses.dataclass(frozen=True)
class Complex:
    """A complex sample."""

    re: float
    im: float


def _argument(kind: str, value: object, *, single: bool, keep: list[object]) -> list[object]:
    """Return the C arguments of one Python argument; `keep` holds the arrays alive."""
    sample, cplx = _native.sample_types(single=single)
    if kind == "v":
        arr = (sample * len(value))(*value)  # type: ignore[arg-type,misc]
    elif kind in "bc":
        item = sample if kind == "b" else cplx
        count = memoryview(value).nbytes // ctypes.sizeof(item)  # type: ignore[arg-type]
        arr = (item * count).from_buffer(value)  # type: ignore[call-overload]
    elif kind == "n":
        return [ctypes.c_size_t(value)]  # type: ignore[call-overload]
    else:
        return [ctypes.c_int32(int(value))]  # type: ignore[call-overload]
    keep.append(arr)
    return [arr, len(arr)]


def _make(name: str, params: tuple[str, ...], *, single: bool) -> Callable[..., int]:
    """Make one public function over `rm_conv_<name>` (with `_f32` when `single`)."""
    public = name + ("_f32" if single else "")
    c_name = f"rm_conv_{name}" + ("_f32" if single else "")
    kinds = _native.PROTOTYPES[name][:-1]
    c_params = list(params)
    if "c" in kinds:  # C takes the scratch before the output
        at = kinds.index("c")
        c_params[at], c_params[at + 1] = c_params[at + 1], c_params[at]
    if len(kinds) != len(params):
        raise ValueError(public)

    def call(*args: object, **named: object) -> int:
        bound = signature.bind(*args, **named)
        detail = _native.Detail()
        keep: list[object] = []
        c_args: list[object] = []
        for kind, param in zip(kinds, c_params, strict=True):
            c_args += _argument(kind, bound.arguments[param], single=single, keep=keep)
        result = ctypes.c_size_t()
        c_args += [ctypes.byref(result), ctypes.byref(detail)]
        check(getattr(_native.load(), c_name)(*c_args), detail)
        return result.value

    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in params],
    )
    call.__name__ = call.__qualname__ = public
    call.__doc__ = f"Call `{c_name}`; return the written sample count or the length."
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


PUBLIC: dict[str, Callable[..., int]] = {
    name + suffix: _make(name, params, single=bool(suffix))
    for name, params in FUNCTIONS.items()
    for suffix in ("", "_f32")
}
