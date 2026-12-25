# Copyright (c) 2026 Kevin J. Rice
"""Baseline correction and peaks over the C library.

Buffers are made here, results are Python values.
"""

from __future__ import annotations

import ctypes
import dataclasses
import inspect
import math
from typing import TYPE_CHECKING, Any

from pyrmathconv import _native, _signal
from pyrmathconv._errors import check
from pyrmathconv._signal import _o, _sample, _z

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

MAX_PEAKS = 512


def _array(values: Sequence[float], single: bool) -> ctypes.Array[Any]:
    return _signal._array(values, single=single)


def _buf(count: int, single: bool) -> ctypes.Array[Any]:
    return _signal._buf(count, single=single)


def _num(value: float, single: bool) -> ctypes.c_float | ctypes.c_double:
    return _signal._num(value, single=single)


def _v(values: Sequence[float], single: bool) -> list[Any]:
    return _signal._v(values, single=single)


# Field name and kind ("i" index in samples, "r" real) of one peak;
# positions and widths are in x units,
# heights in y units. The record class and the C struct are both made from this table.
_PEAK_TABLE = (
    ("index", "i"),
    ("position", "r"),
    ("height", "r"),
    ("fit_height", "r"),
    ("prominence", "r"),
    ("left_base", "i"),
    ("right_base", "i"),
    ("width", "r"),
    ("left_x", "r"),
    ("right_x", "r"),
)

Peak = dataclasses.make_dataclass(
    "Peak",
    [(name, int if kind == "i" else float) for name, kind in _PEAK_TABLE],
    frozen=True,
    namespace={
        "__doc__": (
            "One peak: positions and widths in x units, heights in y units, "
            "indices in samples."
        )
    },
)
_PEAK_FIELDS = tuple(name for name, _ in _PEAK_TABLE)


def _struct(single: bool) -> Any:
    real = _sample(single=single)
    fields = [(n, ctypes.c_size_t if k == "i" else real) for n, k in _PEAK_TABLE]
    return type("RmConvPeak", (ctypes.Structure,), {"_fields_": fields})


_STRUCTS = {False: _struct(single=False), True: _struct(single=True)}


def _to_c(peak: Any, single: bool) -> Any:
    return _STRUCTS[single](*dataclasses.astuple(peak))


def _from_c(item: Any) -> Any:
    return Peak(*(getattr(item, name) for name in _PEAK_FIELDS))


def _name(base: str, single: bool) -> str:
    return f"rm_conv_{base}" + ("_f32" if single else "")


def _run(base: str, single: bool, args: list[Any], *, tail: list[Any]) -> None:
    """Call one export; `tail` holds the result pointers before the error detail."""
    function = getattr(_native.load(), _name(base, single))
    detail = _native.Detail()
    check(function(*args, *tail, ctypes.byref(detail)), detail)


def _written(base: str, single: bool, args: list[Any]) -> int:
    count = ctypes.c_size_t()
    _run(base, single, args, tail=[ctypes.byref(count)])
    return count.value


def _values(base: str, single: bool, args: list[Any], count: int) -> list[float]:
    slots = [_sample(single=single)() for _ in range(count)]
    _run(base, single, args, tail=[ctypes.byref(s) for s in slots])
    return [s.value for s in slots]


def baseline_asls_work_len_impl(single: bool, n: int) -> int:
    """Length of the work buffer of `baseline_asls`, in `double` values."""
    return _written("baseline_asls_work_len", single, [*_z(n)])


def find_peaks_work_len_impl(single: bool, n: int) -> int:
    """Length of the work buffer of `find_peaks`, in `size_t` words."""
    return _written("find_peaks_work_len", single, [*_z(n)])


def baseline_two_ranges_impl(
    single: bool,
    x: Sequence[float],
    y: Sequence[float],
    left: Sequence[float],
    right: Sequence[float],
) -> tuple[list[float], list[float]]:
    """Baseline from a line through the means of two x ranges.

    Each range is `[low, high]`; returns (baseline, corrected).
    """
    n = len(x)
    b, c = _buf(n, single), _buf(n, single)
    count = _written(
        "baseline_two_ranges",
        single,
        [
            *_v(x, single),
            *_v(y, single),
            _array(left, single),
            _array(right, single),
            *_o(b, n),
            *_o(c, n),
        ],
    )
    return list(b)[:count], list(c)[:count]


def baseline_polynomial_impl(
    single: bool, x: Sequence[float], y: Sequence[float], degree: int, clips: int = 0
) -> tuple[list[float], list[float]]:
    """Polynomial baseline of degree 0 to 8 with `clips` rounds of clipping.

    Returns (baseline, corrected).
    """
    n = len(x)
    b, c = _buf(n, single), _buf(n, single)
    count = _written(
        "baseline_polynomial",
        single,
        [*_v(x, single), *_v(y, single), *_z(degree, clips), *_o(b, n), *_o(c, n)],
    )
    return list(b)[:count], list(c)[:count]


def baseline_asls_impl(
    single: bool,
    y: Sequence[float],
    lam: float,
    p: float,
    max_iter: int = 20,
    tol: float = 1e-6,
) -> tuple[list[float], list[float], int]:
    """Asymmetric least squares baseline; returns (baseline, corrected, number of solves)."""
    n = len(y)
    b, c = _buf(n, single), _buf(n, single)
    work_n = baseline_asls_work_len_impl(single, n)
    work = (ctypes.c_double * work_n)()
    solves = _written(
        "baseline_asls",
        single,
        [
            *_v(y, single),
            _num(lam, single),
            _num(p, single),
            *_z(max_iter),
            _num(tol, single),
            *_o(b, n),
            *_o(c, n),
            *_o(work, work_n),
        ],
    )
    return list(b), list(c), solves


def baseline_blank_impl(
    single: bool, y: Sequence[float], blank: Sequence[float], scale: float = 1.0
) -> tuple[list[float], list[float]]:
    """Baseline `scale * blank`; returns (baseline, corrected)."""
    n = len(y)
    b, c = _buf(n, single), _buf(n, single)
    count = _written(
        "baseline_blank",
        single,
        [*_v(y, single), *_v(blank, single), _num(scale, single), *_o(b, n), *_o(c, n)],
    )
    return list(b)[:count], list(c)[:count]


def baseline_blank_u_impl(
    single: bool,
    y: Sequence[float],
    blank: Sequence[float],
    scale: float,
    std_y: Sequence[float],
    std_blank: Sequence[float],
) -> tuple[list[float], list[float], list[float]]:
    """As `baseline_blank`, with the standard uncertainty of each corrected value."""
    n = len(y)
    b, c, s = _buf(n, single), _buf(n, single), _buf(n, single)
    count = _written(
        "baseline_blank_u",
        single,
        [
            *_v(y, single),
            *_v(blank, single),
            _num(scale, single),
            *_v(std_y, single),
            *_v(std_blank, single),
            *_o(b, n),
            *_o(c, n),
            *_o(s, n),
        ],
    )
    return list(b)[:count], list(c)[:count], list(s)[:count]


def find_peaks_impl(
    single: bool,
    x: Sequence[float],
    y: Sequence[float],
    min_height: float | None = None,
    min_prominence: float | None = None,
    min_distance: float | None = None,
    min_width: float | None = None,
    width_fraction: float = 0.5,
) -> list[Any]:
    """Find peaks; a limit of None means no limit. At most 512 peaks."""
    limits = [
        math.nan if v is None else v
        for v in (min_height, min_prominence, min_distance, min_width, width_fraction)
    ]
    work_n = find_peaks_work_len_impl(single, len(y))
    work = (ctypes.c_size_t * work_n)()
    peaks = (_STRUCTS[single] * MAX_PEAKS)()
    count = _written(
        "find_peaks",
        single,
        [
            *_v(x, single),
            *_v(y, single),
            _array(limits, single),
            peaks,
            ctypes.c_size_t(MAX_PEAKS),
            *_o(work, work_n),
        ],
    )
    return [_from_c(peaks[i]) for i in range(count)]


def _area(
    base: str,
    single: bool,
    x: Sequence[float],
    y: Sequence[float],
    lo: float,
    hi: float,
) -> float:
    args = [*_v(x, single), *_v(y, single), _num(lo, single), _num(hi, single)]
    return _values(base, single, args, 1)[0]


def _area_u(
    base: str,
    single: bool,
    x: Sequence[float],
    y: Sequence[float],
    std_y: Sequence[float],
    lo: float,
    hi: float,
) -> tuple[float, float]:
    a = [
        *_v(x, single),
        *_v(y, single),
        *_v(std_y, single),
        _num(lo, single),
        _num(hi, single),
    ]
    v = _values(base, single, a, 2)
    return v[0], v[1]


def peak_area_impl(
    single: bool, x: Sequence[float], y: Sequence[float], lo: float, hi: float
) -> float:
    """Area of the curve between `lo` and `hi`."""
    return _area("peak_area", single, x, y, lo, hi)


def peak_area_baseline_impl(
    single: bool, x: Sequence[float], y: Sequence[float], lo: float, hi: float
) -> float:
    """Area above the chord between the curve values at `lo` and `hi`."""
    return _area("peak_area_baseline", single, x, y, lo, hi)


def peak_area_u_impl(
    single: bool,
    x: Sequence[float],
    y: Sequence[float],
    std_y: Sequence[float],
    lo: float,
    hi: float,
) -> tuple[float, float]:
    """Area and its standard uncertainty."""
    return _area_u("peak_area_u", single, x, y, std_y, lo, hi)


def peak_area_baseline_u_impl(
    single: bool,
    x: Sequence[float],
    y: Sequence[float],
    std_y: Sequence[float],
    lo: float,
    hi: float,
) -> tuple[float, float]:
    """Baseline area and its standard uncertainty."""
    return _area_u("peak_area_baseline_u", single, x, y, std_y, lo, hi)


def peak_resolution_impl(single: bool, a: Any, b: Any) -> float:
    """Resolution of two peaks."""
    args = [ctypes.byref(_to_c(a, single)), ctypes.byref(_to_c(b, single))]
    return _values("peak_resolution", single, args, 1)[0]


def peak_resolution_u_impl(
    single: bool,
    a: Any,
    b: Any,
    std_position: Sequence[float],
    std_width: Sequence[float],
) -> tuple[float, float]:
    """Resolution and its standard uncertainty; each list holds two values."""
    args = [
        ctypes.byref(_to_c(a, single)),
        ctypes.byref(_to_c(b, single)),
        _array(std_position, single),
        _array(std_width, single),
    ]
    v = _values("peak_resolution_u", single, args, 2)
    return v[0], v[1]


def noise_std_impl(single: bool, y: Sequence[float]) -> float:
    """Noise standard deviation of a curve without a peak."""
    return _values("noise_std", single, [*_v(y, single)], 1)[0]


def peak_snr_impl(single: bool, peak: Any, noise: float) -> float:
    """Prominence divided by `noise`."""
    return _values(
        "peak_snr", single, [ctypes.byref(_to_c(peak, single)), _num(noise, single)], 1
    )[0]


def peak_snr_u_impl(
    single: bool, peak: Any, noise: float, std_prominence: float, std_noise: float
) -> tuple[float, float]:
    """Ratio and its standard uncertainty."""
    args = [
        ctypes.byref(_to_c(peak, single)),
        _num(noise, single),
        _num(std_prominence, single),
        _num(std_noise, single),
    ]
    v = _values("peak_snr_u", single, args, 2)
    return v[0], v[1]


_IMPLS = (
    baseline_asls_impl,
    baseline_asls_work_len_impl,
    baseline_blank_impl,
    baseline_blank_u_impl,
    baseline_polynomial_impl,
    baseline_two_ranges_impl,
    find_peaks_impl,
    find_peaks_work_len_impl,
    noise_std_impl,
    peak_area_baseline_impl,
    peak_area_baseline_u_impl,
    peak_area_impl,
    peak_area_u_impl,
    peak_resolution_impl,
    peak_resolution_u_impl,
    peak_snr_impl,
    peak_snr_u_impl,
)

def _pair(impl: Callable[..., Any], *, single: bool) -> Callable[..., Any]:
    """Drop the leading `single` argument of an implementation and fix it."""
    name = impl.__name__.removesuffix("_impl") + ("_f32" if single else "")

    def call(*args: object, **named: object) -> object:
        return impl(single, *args, **named)

    sig = inspect.signature(impl)
    call.__dict__["__signature__"] = sig.replace(
        parameters=[v for k, v in sig.parameters.items() if k != "single"]
    )
    call.__name__ = name
    call.__doc__ = impl.__doc__
    return call


BASELINE: dict[str, Callable[..., Any]] = {}
for _impl in _IMPLS:
    for _single in (False, True):
        _made = _pair(_impl, single=_single)
        BASELINE[_made.__name__] = _made
