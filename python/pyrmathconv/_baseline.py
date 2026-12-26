# Copyright (c) 2026 Kevin J. Rice
"""Baseline correction and peaks over the C library.

Buffers are made here, results are Python values.
"""

from __future__ import annotations

import ctypes
import dataclasses
import inspect
import math
from typing import TYPE_CHECKING, Any, cast

from pyrmathconv import _native
from pyrmathconv._errors import check
from pyrmathconv._signal import _array, _buf, _num, _o, _sample, _v, _z

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

MAX_PEAKS = 512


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
            "One peak: positions and widths in x units, heights in y units, indices in samples."
        )
    },
)
_PEAK_FIELDS = tuple(name for name, _ in _PEAK_TABLE)


def _struct(*, single: bool) -> type[ctypes.Structure]:
    real = _sample(single=single)
    fields = [(n, ctypes.c_size_t if k == "i" else real) for n, k in _PEAK_TABLE]
    return type("RmConvPeak", (ctypes.Structure,), {"_fields_": fields})


_STRUCTS = {False: _struct(single=False), True: _struct(single=True)}


def _to_c(peak: object, *, single: bool) -> ctypes.Structure:
    return _STRUCTS[single](*dataclasses.astuple(cast("Any", peak)))


def _from_c(item: object) -> object:
    return Peak(*(getattr(item, name) for name in _PEAK_FIELDS))


def _name(base: str, *, single: bool) -> str:
    return f"rm_conv_{base}" + ("_f32" if single else "")


def _run(base: str, args: list[Any], *, single: bool, tail: list[Any]) -> None:
    """Call one export; `tail` holds the result pointers before the error detail."""
    function = getattr(_native.load(), _name(base, single=single))
    detail = _native.Detail()
    check(function(*args, *tail, ctypes.byref(detail)), detail)


def _written(base: str, args: list[Any], *, single: bool) -> int:
    count = ctypes.c_size_t()
    _run(base, args, single=single, tail=[ctypes.byref(count)])
    return count.value


def _values(base: str, args: list[Any], count: int, *, single: bool) -> list[float]:
    slots = [_sample(single=single)() for _ in range(count)]
    _run(base, args, single=single, tail=[ctypes.byref(s) for s in slots])
    return [s.value for s in slots]


def baseline_asls_work_len_impl(n: int, *, single: bool) -> int:
    """Length of the work buffer of `baseline_asls`, in `double` values."""
    return _written("baseline_asls_work_len", [*_z(n)], single=single)


def find_peaks_work_len_impl(n: int, *, single: bool) -> int:
    """Length of the work buffer of `find_peaks`, in `size_t` words."""
    return _written("find_peaks_work_len", [*_z(n)], single=single)


def baseline_two_ranges_impl(
    x: Sequence[float],
    y: Sequence[float],
    left: Sequence[float],
    right: Sequence[float],
    *,
    single: bool,
) -> tuple[list[float], list[float]]:
    """Baseline from a line through the means of two x ranges.

    Each range is `[low, high]`; returns (baseline, corrected).
    """
    n = len(x)
    b, c = _buf(n, single=single), _buf(n, single=single)
    count = _written(
        "baseline_two_ranges",
        [
            *_v(x, single=single),
            *_v(y, single=single),
            _array(left, single=single),
            _array(right, single=single),
            *_o(b, n),
            *_o(c, n),
        ],
        single=single,
    )
    return list(b)[:count], list(c)[:count]


def baseline_polynomial_impl(
    x: Sequence[float],
    y: Sequence[float],
    degree: int,
    clips: int = 0,
    *,
    single: bool,
) -> tuple[list[float], list[float]]:
    """Polynomial baseline of degree 0 to 8 with `clips` rounds of clipping.

    Returns (baseline, corrected).
    """
    n = len(x)
    b, c = _buf(n, single=single), _buf(n, single=single)
    count = _written(
        "baseline_polynomial",
        [*_v(x, single=single), *_v(y, single=single), *_z(degree, clips), *_o(b, n), *_o(c, n)],
        single=single,
    )
    return list(b)[:count], list(c)[:count]


def baseline_asls_impl(
    y: Sequence[float],
    lam: float,
    p: float,
    max_iter: int = 20,
    tol: float = 1e-6,
    *,
    single: bool,
) -> tuple[list[float], list[float], int]:
    """Asymmetric least squares baseline; returns (baseline, corrected, number of solves)."""
    n = len(y)
    b, c = _buf(n, single=single), _buf(n, single=single)
    work_n = baseline_asls_work_len_impl(n, single=single)
    work = (ctypes.c_double * work_n)()
    solves = _written(
        "baseline_asls",
        [
            *_v(y, single=single),
            _num(lam, single=single),
            _num(p, single=single),
            *_z(max_iter),
            _num(tol, single=single),
            *_o(b, n),
            *_o(c, n),
            *_o(work, work_n),
        ],
        single=single,
    )
    return list(b), list(c), solves


def baseline_blank_impl(
    y: Sequence[float],
    blank: Sequence[float],
    scale: float = 1.0,
    *,
    single: bool,
) -> tuple[list[float], list[float]]:
    """Baseline `scale * blank`; returns (baseline, corrected)."""
    n = len(y)
    b, c = _buf(n, single=single), _buf(n, single=single)
    count = _written(
        "baseline_blank",
        [
            *_v(y, single=single),
            *_v(blank, single=single),
            _num(scale, single=single),
            *_o(b, n),
            *_o(c, n),
        ],
        single=single,
    )
    return list(b)[:count], list(c)[:count]


def baseline_blank_u_impl(
    y: Sequence[float],
    blank: Sequence[float],
    scale: float,
    std_y: Sequence[float],
    std_blank: Sequence[float],
    *,
    single: bool,
) -> tuple[list[float], list[float], list[float]]:
    """As `baseline_blank`, with the standard uncertainty of each corrected value."""
    n = len(y)
    b, c, s = _buf(n, single=single), _buf(n, single=single), _buf(n, single=single)
    count = _written(
        "baseline_blank_u",
        [
            *_v(y, single=single),
            *_v(blank, single=single),
            _num(scale, single=single),
            *_v(std_y, single=single),
            *_v(std_blank, single=single),
            *_o(b, n),
            *_o(c, n),
            *_o(s, n),
        ],
        single=single,
    )
    return list(b)[:count], list(c)[:count], list(s)[:count]


def find_peaks_impl(
    x: Sequence[float],
    y: Sequence[float],
    min_height: float | None = None,
    min_prominence: float | None = None,
    min_distance: float | None = None,
    min_width: float | None = None,
    width_fraction: float = 0.5,
    *,
    single: bool,
) -> list[Any]:
    """Find peaks; a limit of None means no limit. At most 512 peaks."""
    limits = [
        math.nan if v is None else v
        for v in (min_height, min_prominence, min_distance, min_width, width_fraction)
    ]
    work_n = find_peaks_work_len_impl(len(y), single=single)
    work = (ctypes.c_size_t * work_n)()
    peaks = (_STRUCTS[single] * MAX_PEAKS)()
    count = _written(
        "find_peaks",
        [
            *_v(x, single=single),
            *_v(y, single=single),
            _array(limits, single=single),
            peaks,
            ctypes.c_size_t(MAX_PEAKS),
            *_o(work, work_n),
        ],
        single=single,
    )
    return [_from_c(peaks[i]) for i in range(count)]


def _area(
    base: str,
    x: Sequence[float],
    y: Sequence[float],
    lo: float,
    hi: float,
    *,
    single: bool,
) -> float:
    args = [
        *_v(x, single=single),
        *_v(y, single=single),
        _num(lo, single=single),
        _num(hi, single=single),
    ]
    return _values(base, args, 1, single=single)[0]


def _area_u(
    base: str,
    x: Sequence[float],
    y: Sequence[float],
    std_y: Sequence[float],
    lo: float,
    hi: float,
    *,
    single: bool,
) -> tuple[float, float]:
    a = [
        *_v(x, single=single),
        *_v(y, single=single),
        *_v(std_y, single=single),
        _num(lo, single=single),
        _num(hi, single=single),
    ]
    v = _values(base, a, 2, single=single)
    return v[0], v[1]


def peak_area_impl(
    x: Sequence[float],
    y: Sequence[float],
    lo: float,
    hi: float,
    *,
    single: bool,
) -> float:
    """Area of the curve between `lo` and `hi`."""
    return _area("peak_area", x, y, lo, hi, single=single)


def peak_area_baseline_impl(
    x: Sequence[float],
    y: Sequence[float],
    lo: float,
    hi: float,
    *,
    single: bool,
) -> float:
    """Area above the chord between the curve values at `lo` and `hi`."""
    return _area("peak_area_baseline", x, y, lo, hi, single=single)


def peak_area_u_impl(
    x: Sequence[float],
    y: Sequence[float],
    std_y: Sequence[float],
    lo: float,
    hi: float,
    *,
    single: bool,
) -> tuple[float, float]:
    """Area and its standard uncertainty."""
    return _area_u("peak_area_u", x, y, std_y, lo, hi, single=single)


def peak_area_baseline_u_impl(
    x: Sequence[float],
    y: Sequence[float],
    std_y: Sequence[float],
    lo: float,
    hi: float,
    *,
    single: bool,
) -> tuple[float, float]:
    """Baseline area and its standard uncertainty."""
    return _area_u("peak_area_baseline_u", x, y, std_y, lo, hi, single=single)


def peak_resolution_impl(a: object, b: object, *, single: bool) -> float:
    """Resolution of two peaks."""
    args = [ctypes.byref(_to_c(a, single=single)), ctypes.byref(_to_c(b, single=single))]
    return _values("peak_resolution", args, 1, single=single)[0]


def peak_resolution_u_impl(
    a: object,
    b: object,
    std_position: Sequence[float],
    std_width: Sequence[float],
    *,
    single: bool,
) -> tuple[float, float]:
    """Resolution and its standard uncertainty; each list holds two values."""
    args = [
        ctypes.byref(_to_c(a, single=single)),
        ctypes.byref(_to_c(b, single=single)),
        _array(std_position, single=single),
        _array(std_width, single=single),
    ]
    v = _values("peak_resolution_u", args, 2, single=single)
    return v[0], v[1]


def noise_std_impl(y: Sequence[float], *, single: bool) -> float:
    """Noise standard deviation of a curve without a peak."""
    return _values("noise_std", [*_v(y, single=single)], 1, single=single)[0]


def peak_snr_impl(peak: object, noise: float, *, single: bool) -> float:
    """Prominence divided by `noise`."""
    args = [ctypes.byref(_to_c(peak, single=single)), _num(noise, single=single)]
    return _values("peak_snr", args, 1, single=single)[0]


def peak_snr_u_impl(
    peak: object,
    noise: float,
    std_prominence: float,
    std_noise: float,
    *,
    single: bool,
) -> tuple[float, float]:
    """Ratio and its standard uncertainty."""
    args = [
        ctypes.byref(_to_c(peak, single=single)),
        _num(noise, single=single),
        _num(std_prominence, single=single),
        _num(std_noise, single=single),
    ]
    v = _values("peak_snr_u", args, 2, single=single)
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
    """Drop the `single` argument of an implementation and fix it."""
    name = impl.__name__.removesuffix("_impl") + ("_f32" if single else "")

    def call(*args: object, **named: object) -> object:
        return impl(*args, single=single, **named)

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
