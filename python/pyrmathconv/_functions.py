# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table by one factory."""

from __future__ import annotations

import ctypes
import dataclasses
import enum
import inspect
from typing import TYPE_CHECKING

from pyrmathconv import _native
from pyrmathconv._errors import check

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
    "method_cost": ("method", "nx", "nk", "complex"),
    "choose_method": ("nx", "nk", "complex", "finite"),
    "oaconvolve": ("x", "k", "mode", "out", "scratch"),
    "oacorrelate": ("x", "k", "mode", "out", "scratch"),
    "convolve_auto": ("x", "k", "mode", "out", "scratch"),
    "correlate_auto": ("x", "k", "mode", "out", "scratch"),
    "convolve_batch": ("x", "lens", "k", "mode", "out", "scratch"),
    "correlate_batch": ("x", "lens", "k", "mode", "out", "scratch"),
    "convolve_axis": ("x", "shape", "axis", "k", "mode", "out", "scratch", "lane"),
    "correlate_axis": ("x", "shape", "axis", "k", "mode", "out", "scratch", "lane"),
    "overlap_save": ("x", "k", "block", "out", "scratch", "history"),
    "direct_fir": ("x", "k", "out", "history"),
    "wiener_deconvolve": ("y", "k", "snr", "out", "scratch"),
    "wiener_deconvolve_nsr": ("y", "k", "nsr", "out", "scratch"),
    "tikhonov_gcv": ("y", "k", "lambda_", "scratch"),
    "richardson_lucy": ("y", "k", "iterations", "out", "scratch"),
}

FUNCTIONS.update(
    {
        "u_work_len": ("nx", "nk", "mode"),
        "output_len_3d": ("shape", "k_shape", "mode"),
        "u3_work_len": ("shape", "k_shape", "mode"),
        "convolve_3d": ("x", "shape", "k", "k_shape", "mode", "out"),
        "circular_convolve_3d": ("x", "shape", "k", "k_shape", "out"),
        "tikhonov_lcurve": ("y", "k", "out", "scratch"),
    }
)
for _base in (
    "convolve",
    "correlate",
    "fftconvolve",
    "fftcorrelate",
    "oaconvolve",
    "oacorrelate",
    "circular_convolve",
    "circular_correlate",
    "convolve_3d",
):
    _params = list(FUNCTIONS[_base])
    _at = _params.index("mode") if "mode" in _params else _params.index("out")
    _params[_at:_at] = ["std_dev", "std_dev_k"]
    _at = _params.index("out")
    _params[_at:_at] = ["out_std", "work"]
    FUNCTIONS[_base + "_u"] = tuple(_params)
for _base in ("wiener_deconvolve", "wiener_deconvolve_nsr", "tikhonov_lcurve"):
    _params = list(FUNCTIONS[_base])
    _at = _params.index("out")
    _params[_at:_at] = ["std_dev", "out_std", "work"]
    FUNCTIONS[_base + "_u"] = tuple(_params)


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


def _argument(
    kind: str, value: object, *, single: bool, keep: list[object]
) -> list[object]:
    """Return the C arguments of one Python argument; `keep` holds the arrays alive."""
    sample, cplx = _native.sample_types(single=single)
    if kind in "vus":
        item = ctypes.c_size_t if kind in "us" else sample
        arr = (item * len(value))(*value)  # type: ignore[arg-type,misc]
    elif kind in "bc":
        item = sample if kind == "b" else cplx
        count = memoryview(value).nbytes // ctypes.sizeof(item)  # type: ignore[arg-type]
        arr = (item * count).from_buffer(value)  # type: ignore[call-overload]
    elif kind == "f":
        return [sample(value)]
    elif kind == "n":
        return [ctypes.c_size_t(value)]  # type: ignore[call-overload]
    else:
        return [ctypes.c_int32(int(value))]  # type: ignore[call-overload]
    keep.append(arr)
    if kind == "s":
        if len(arr) != 3:
            msg = "shape must contain exactly three dimensions"
            raise ValueError(msg)
        return [arr]
    return [arr, len(arr)]


def _make(
    name: str, params: tuple[str, ...], *, single: bool
) -> Callable[..., int | float]:
    """Make one public function over `rm_conv_<name>` (with `_f32` when `single`)."""
    public = name + ("_f32" if single else "")
    c_name = f"rm_conv_{name}" + ("_f32" if single else "")
    kinds = _native.PROTOTYPES[name][:-1]
    c_params = list(params)
    # C takes the output last, after scratch, lane or history when present.
    if "out" in c_params:
        c_params.remove("out")
        c_params.append("out")
    if len(kinds) != len(params):
        raise ValueError(public)

    def call(*args: object, **named: object) -> int | float:
        bound = signature.bind(*args, **named)
        detail = _native.Detail()
        keep: list[object] = []
        c_args: list[object] = []
        for kind, param in zip(kinds, c_params, strict=True):
            value = bound.arguments[param]
            if param in {"std_dev", "std_dev_k"}:
                from pyrmathconv._transforms import _sd

                signal = bound.arguments.get("x", bound.arguments.get("y"))
                count = len(bound.arguments["k"] if param == "std_dev_k" else signal)
                value = _sd(value, count, param, single)
            if param == "shape" and kind == "u" and len(value) != 2:  # type: ignore[arg-type]
                msg = "shape must contain exactly two dimensions"
                raise ValueError(msg)
            converted = _argument(kind, value, single=single, keep=keep)
            c_args += converted[:1] if param == "shape" else converted
        sample, _ = _native.sample_types(single=single)
        result_type = {"r": ctypes.c_size_t, "q": ctypes.c_int32, "g": sample}
        result = result_type[_native.PROTOTYPES[name][-1]]()
        c_args += [ctypes.byref(result), ctypes.byref(detail)]
        function = getattr(_native.load(), c_name)
        if "shape" in params and "s" not in kinds:
            # The C shape pointer always has two entries and has no length argument.
            types = _native.argtypes(_native.PROTOTYPES[name], single=single)
            del types[3]
            function.argtypes = types
        check(function(*c_args), detail)
        return result.value

    signature = inspect.Signature(
        [inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD) for p in params],
    )
    call.__name__ = public
    call.__doc__ = (
        f"Call `{c_name}`; return its scalar result. Use lambda_ for Rust lambda."
    )
    call.__signature__ = signature  # type: ignore[attr-defined]
    return call


PUBLIC: dict[str, Callable[..., int | float]] = {
    name + suffix: _make(name, params, single=bool(suffix))
    for name, params in FUNCTIONS.items()
    for suffix in ("", "_f32")
}
