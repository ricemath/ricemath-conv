# Copyright (c) 2026 Kevin J. Rice
"""Baseline correction and peaks over the C library: buffers are made here, results are Python values."""

from __future__ import annotations

import ctypes
import dataclasses
import math
from typing import TYPE_CHECKING, Any

from pyrmathconv import _native
from pyrmathconv._errors import check
from pyrmathconv._signal import _array, _buf, _num, _o, _pair, _sample, _v, _z

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

MAX_PEAKS = 512


@dataclasses.dataclass(frozen=True)
class Peak:
    """One peak: positions and widths in x units, heights in y units, indices in samples."""

    index: int
    position: float
    height: float
    fit_height: float
    prominence: float
    left_base: int
    right_base: int
    width: float
    left_x: float
    right_x: float


_PEAK_FIELDS = tuple(f.name for f in dataclasses.fields(Peak))


def _struct(single: bool) -> Any:
    real = _sample(single=single)
    fields = [
        ("index", ctypes.c_size_t),
        ("position", real),
        ("height", real),
        ("fit_height", real),
        ("prominence", real),
        ("left_base", ctypes.c_size_t),
        ("right_base", ctypes.c_size_t),
        ("width", real),
        ("left_x", real),
        ("right_x", real),
    ]
    return type("RmConvPeak", (ctypes.Structure,), {"_fields_": fields})


_STRUCTS = {False: _struct(single=False), True: _struct(single=True)}


def _to_c(peak: Peak, single: bool) -> Any:
    return _STRUCTS[single](*dataclasses.astuple(peak))


def _from_c(item: Any) -> Peak:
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
    """Baseline from a line through the means of two x ranges, each `[low, high]`; returns (baseline, corrected)."""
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
    """Polynomial baseline of degree 0 to 8 with `clips` rounds of clipping; returns (baseline, corrected)."""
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
) -> list[Peak]:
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


def peak_resolution_impl(single: bool, a: Peak, b: Peak) -> float:
    """Resolution of two peaks."""
    args = [ctypes.byref(_to_c(a, single)), ctypes.byref(_to_c(b, single))]
    return _values("peak_resolution", single, args, 1)[0]


def peak_resolution_u_impl(
    single: bool,
    a: Peak,
    b: Peak,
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


def peak_snr_impl(single: bool, peak: Peak, noise: float) -> float:
    """Prominence divided by `noise`."""
    return _values(
        "peak_snr", single, [ctypes.byref(_to_c(peak, single)), _num(noise, single)], 1
    )[0]


def peak_snr_u_impl(
    single: bool, peak: Peak, noise: float, std_prominence: float, std_noise: float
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

BASELINE: dict[str, Callable[..., Any]] = {}
for _impl in _IMPLS:
    for _single in (False, True):
        _made = _pair(_impl, single=_single)
        BASELINE[_made.__name__] = _made
