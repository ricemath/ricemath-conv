# Copyright (c) 2026 Kevin J. Rice
"""Resampling and smoothing over the C library: buffers are made here, results are lists."""

from __future__ import annotations

import ctypes
from typing import TYPE_CHECKING, Any

from pyrmathconv import _native
from pyrmathconv._errors import check
from pyrmathconv._packed import Args, packed, pair

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

EDGES = {"reflect": 0, "nearest": 1, "constant": 2, "periodic": 3, "polynomial": 4}


def _sample(*, single: bool) -> type[ctypes.c_float | ctypes.c_double]:
    return ctypes.c_float if single else ctypes.c_double


def _array(values: Sequence[float], *, single: bool) -> ctypes.Array[Any]:
    return (_sample(single=single) * len(values))(*values)


def _sizes(values: Sequence[int]) -> ctypes.Array[ctypes.c_size_t]:
    return (ctypes.c_size_t * len(values))(*values)


def _edge(edge: str | int) -> int:
    if isinstance(edge, str) and edge not in EDGES:
        msg = f"edge must be one of {sorted(EDGES)}"
        raise ValueError(msg)
    return EDGES[edge] if isinstance(edge, str) else int(edge)


def _std(values: float | Sequence[float]) -> list[float]:
    return [float(values)] if isinstance(values, (int, float)) else list(values)


def _call(base: str, *, single: bool, args: list[Any]) -> int:
    function = getattr(_native.load(), f"rm_conv_{base}" + ("_f32" if single else ""))
    written = ctypes.c_size_t()
    detail = _native.Detail()
    check(function(*args, ctypes.byref(written), ctypes.byref(detail)), detail)
    return written.value


def _num(value: float, *, single: bool) -> ctypes.c_float | ctypes.c_double:
    return _sample(single=single)(value)


def _v(values: Sequence[float], *, single: bool) -> list[Any]:
    return [_array(values, single=single), ctypes.c_size_t(len(values))]


def _o(buf: ctypes.Array[Any], count: int) -> list[Any]:
    return [buf, ctypes.c_size_t(count)]


def _z(*values: int) -> list[Any]:
    return [ctypes.c_size_t(value) for value in values]


def _buf(count: int, *, single: bool) -> ctypes.Array[Any]:
    return (_sample(single=single) * count)()


def upfirdn_len_impl(nx: int, nh: int, up: int, down: int, *, single: bool) -> int:
    """Length of the upfirdn output."""
    return _call("upfirdn_len", single=single, args=[*_z(nx, nh, up, down)])


def upfirdn_impl(
    x: Sequence[float],
    h: Sequence[float],
    up: int,
    down: int,
    *,
    single: bool,
) -> list[float]:
    """Upsample, filter and downsample; the filter delay stays."""
    count = upfirdn_len_impl(len(x), len(h), up, down, single=single)
    out = _buf(count, single=single)
    written = _call(
        "upfirdn",
        single=single,
        args=[*_v(x, single=single), *_v(h, single=single), *_z(up, down), *_o(out, count)],
    )
    return list(out)[:written]


@packed(
    "x: Sequence[float], h: Sequence[float], up: int, down: int, std_dev: float | Sequence[float]"
)
def upfirdn_u_impl(a: Args, *, single: bool) -> tuple[list[float], list[float]]:
    """As `upfirdn`, with the standard uncertainty of each output."""
    x, h, up, down, std_dev = a.x, a.h, a.up, a.down, a.std_dev
    count = upfirdn_len_impl(len(x), len(h), up, down, single=single)
    out, out_std = _buf(count, single=single), _buf(count, single=single)
    written = _call(
        "upfirdn_u",
        single=single,
        args=[
            *_v(x, single=single),
            *_v(h, single=single),
            *_z(up, down),
            *_v(_std(std_dev), single=single),
            *_o(out, count),
            *_o(out_std, count),
        ],
    )
    return list(out)[:written], list(out_std)[:written]


def resample_poly_len_impl(nx: int, up: int, down: int, *, single: bool) -> int:
    """Length of the resampled signal."""
    return _call("resample_poly_len", single=single, args=[*_z(nx, up, down)])


def kaiser_filter_len_impl(up: int, down: int, half_width: int, *, single: bool) -> int:
    """Length of the Kaiser filter."""
    return _call("kaiser_filter_len", single=single, args=[*_z(up, down, half_width)])


def kaiser_lowpass_impl(
    up: int,
    down: int,
    half_width: int,
    beta: float,
    *,
    single: bool,
) -> list[float]:
    """Design the Kaiser low-pass filter."""
    count = kaiser_filter_len_impl(up, down, half_width, single=single)
    h = _buf(count, single=single)
    args = [*_z(up, down, half_width), _num(beta, single=single), *_o(h, count)]
    written = _call("kaiser_lowpass", single=single, args=args)
    return list(h)[:written]


def resample_poly_impl(
    x: Sequence[float],
    up: int,
    down: int,
    h: Sequence[float],
    *,
    single: bool,
) -> list[float]:
    """Resample by up / down with a filter you give."""
    count = resample_poly_len_impl(len(x), up, down, single=single)
    out = _buf(count, single=single)
    args = [*_v(x, single=single), *_z(up, down), *_v(h, single=single), *_o(out, count)]
    written = _call("resample_poly", single=single, args=args)
    return list(out)[:written]


@packed(
    "x: Sequence[float], up: int, down: int, h: Sequence[float], std_dev: float | Sequence[float]"
)
def resample_poly_u_impl(a: Args, *, single: bool) -> tuple[list[float], list[float]]:
    """As `resample_poly`, with the standard uncertainty of each output."""
    x, up, down, h, std_dev = a.x, a.up, a.down, a.h, a.std_dev
    count = resample_poly_len_impl(len(x), up, down, single=single)
    out, out_std = _buf(count, single=single), _buf(count, single=single)
    written = _call(
        "resample_poly_u",
        single=single,
        args=[
            *_v(x, single=single),
            *_z(up, down),
            *_v(h, single=single),
            *_v(_std(std_dev), single=single),
            *_o(out, count),
            *_o(out_std, count),
        ],
    )
    return list(out)[:written], list(out_std)[:written]


@packed("x: Sequence[float], up: int, down: int, half_width: int, beta: float")
def resample_poly_kaiser_impl(a: Args, *, single: bool) -> tuple[list[float], list[float]]:
    """Resample with a Kaiser filter; return the signal and the filter."""
    x, up, down, half_width, beta = a.x, a.up, a.down, a.half_width, a.beta
    count = resample_poly_len_impl(len(x), up, down, single=single)
    flen = kaiser_filter_len_impl(up, down, half_width, single=single)
    out, filt = _buf(count, single=single), _buf(flen, single=single)
    written = _call(
        "resample_poly_kaiser",
        single=single,
        args=[
            *_v(x, single=single),
            *_z(up, down, half_width),
            _num(beta, single=single),
            *_o(out, count),
            *_o(filt, flen),
        ],
    )
    return list(out)[:written], list(filt)


def resample_fourier_impl(x: Sequence[float], nout: int, *, single: bool) -> list[float]:
    """Resample a periodic signal to `nout` samples."""
    out = _buf(nout, single=single)
    args = [*_v(x, single=single), *_o(out, nout)]
    written = _call("resample_fourier", single=single, args=args)
    return list(out)[:written]


def resample_fourier_u_impl(
    x: Sequence[float],
    std_dev: float | Sequence[float],
    nout: int,
    *,
    single: bool,
) -> tuple[list[float], list[float]]:
    """As `resample_fourier`, with the standard uncertainty of each output."""
    out, out_std = _buf(nout, single=single), _buf(nout, single=single)
    args = [*_v(x, single=single), *_v(_std(std_dev), single=single), *_o(out, nout)]
    written = _call("resample_fourier_u", single=single, args=[*args, *_o(out_std, nout)])
    return list(out)[:written], list(out_std)[:written]


def savgol_coeffs_work_len_impl(window: int, degree: int, *, single: bool) -> int:
    """Work size, in doubles, for `savgol_coeffs`."""
    return _call("savgol_coeffs_work_len", single=single, args=[*_z(window, degree)])


def savgol_filter_work_len_impl(window: int, degree: int, *, single: bool) -> int:
    """Work size, in doubles, for `savgol_filter`."""
    return _call("savgol_filter_work_len", single=single, args=[*_z(window, degree)])


def savgol_coeffs_impl(
    window: int,
    degree: int,
    deriv: int = 0,
    delta: float = 1.0,
    *,
    single: bool,
) -> list[float]:
    """Return the Savitzky-Golay weights."""
    nwork = savgol_coeffs_work_len_impl(window, degree, single=single)
    coeffs, work = _buf(window, single=single), (ctypes.c_double * nwork)()
    written = _call(
        "savgol_coeffs",
        single=single,
        args=[
            *_z(window, degree, deriv),
            _num(delta, single=single),
            *_o(coeffs, window),
            *_o(work, nwork),
        ],
    )
    return list(coeffs)[:written]


@packed(
    "x: Sequence[float], window: int, degree: int, deriv: int = 0, "
    "delta: float = 1.0, edge: str | int = 'reflect', cval: float = 0.0"
)
def savgol_filter_impl(a: Args, *, single: bool) -> list[float]:
    """Smooth, or differentiate, a signal."""
    x, window, degree, deriv, delta, edge, cval = (
        a.x,
        a.window,
        a.degree,
        a.deriv,
        a.delta,
        a.edge,
        a.cval,
    )
    nwork = savgol_filter_work_len_impl(window, degree, single=single)
    out, work = _buf(len(x), single=single), (ctypes.c_double * nwork)()
    written = _call(
        "savgol_filter",
        single=single,
        args=[
            *_v(x, single=single),
            *_z(window, degree, deriv),
            _num(delta, single=single),
            ctypes.c_int32(_edge(edge)),
            _num(cval, single=single),
            *_o(out, len(x)),
            *_o(work, nwork),
        ],
    )
    return list(out)[:written]


@packed(
    "x: Sequence[float], window: int, degree: int, std_dev: float | Sequence[float], "
    "deriv: int = 0, delta: float = 1.0, edge: str | int = 'reflect', "
    "cval: float = 0.0"
)
def savgol_filter_u_impl(a: Args, *, single: bool) -> tuple[list[float], list[float]]:
    """As `savgol_filter`, with the standard uncertainty of each output."""
    x, window, degree, std_dev, deriv, delta, edge, cval = (
        a.x,
        a.window,
        a.degree,
        a.std_dev,
        a.deriv,
        a.delta,
        a.edge,
        a.cval,
    )
    nwork = savgol_filter_work_len_impl(window, degree, single=single)
    out, out_std = _buf(len(x), single=single), _buf(len(x), single=single)
    work = (ctypes.c_double * nwork)()
    written = _call(
        "savgol_filter_u",
        single=single,
        args=[
            *_v(x, single=single),
            *_z(window, degree, deriv),
            _num(delta, single=single),
            ctypes.c_int32(_edge(edge)),
            _num(cval, single=single),
            *_v(_std(std_dev), single=single),
            *_o(out, len(x)),
            *_o(out_std, len(x)),
            *_o(work, nwork),
        ],
    )
    return list(out)[:written], list(out_std)[:written]


def gaussian_kernel_len_impl(sigma: float, truncate: float = 4.0, *, single: bool) -> int:
    """Length of the Gaussian kernel."""
    args = [_num(sigma, single=single), _num(truncate, single=single)]
    return _call("gaussian_kernel_len", single=single, args=args)


def gaussian_kernel_impl(
    sigma: float,
    order: int = 0,
    truncate: float = 4.0,
    *,
    single: bool,
) -> list[float]:
    """Return the sampled Gaussian kernel, or its derivative of `order`."""
    count = gaussian_kernel_len_impl(sigma, truncate, single=single)
    kernel = _buf(count, single=single)
    written = _call(
        "gaussian_kernel",
        single=single,
        args=[
            _num(sigma, single=single),
            *_z(order),
            _num(truncate, single=single),
            *_o(kernel, count),
        ],
    )
    return list(kernel)[:written]


@packed(
    "x: Sequence[float], sigma: float, order: int = 0, truncate: float = 4.0, "
    "edge: str | int = 'reflect', cval: float = 0.0"
)
def gaussian_filter_1d_impl(a: Args, *, single: bool) -> list[float]:
    """Smooth a signal with a Gaussian."""
    x, sigma, order, truncate, edge, cval = a.x, a.sigma, a.order, a.truncate, a.edge, a.cval
    klen = gaussian_kernel_len_impl(sigma, truncate, single=single)
    kernel, out = _buf(klen, single=single), _buf(len(x), single=single)
    written = _call(
        "gaussian_filter_1d",
        single=single,
        args=[
            *_v(x, single=single),
            _num(sigma, single=single),
            *_z(order),
            _num(truncate, single=single),
            ctypes.c_int32(_edge(edge)),
            _num(cval, single=single),
            *_o(kernel, klen),
            *_o(out, len(x)),
        ],
    )
    return list(out)[:written]


@packed(
    "x: Sequence[float], sigma: float, std_dev: float | Sequence[float], "
    "order: int = 0, truncate: float = 4.0, edge: str | int = 'reflect', "
    "cval: float = 0.0"
)
def gaussian_filter_1d_u_impl(a: Args, *, single: bool) -> tuple[list[float], list[float]]:
    """As `gaussian_filter_1d`, with the standard uncertainty of each output."""
    x, sigma, std_dev, order, truncate, edge, cval = (
        a.x,
        a.sigma,
        a.std_dev,
        a.order,
        a.truncate,
        a.edge,
        a.cval,
    )
    klen = gaussian_kernel_len_impl(sigma, truncate, single=single)
    kernel = _buf(klen, single=single)
    out, out_std = _buf(len(x), single=single), _buf(len(x), single=single)
    written = _call(
        "gaussian_filter_1d_u",
        single=single,
        args=[
            *_v(x, single=single),
            _num(sigma, single=single),
            *_z(order),
            _num(truncate, single=single),
            ctypes.c_int32(_edge(edge)),
            _num(cval, single=single),
            *_v(_std(std_dev), single=single),
            *_o(kernel, klen),
            *_o(out, len(x)),
            *_o(out_std, len(x)),
        ],
    )
    return list(out)[:written], list(out_std)[:written]


def _gaussian_nd(base: str, a: Args, *, single: bool) -> list[float]:
    """Separable Gaussian over 2 or 3 axes; the kernel is as long as the widest axis."""
    x, shape, sigma, order = a.x, a.shape, a.sigma, a.order
    truncate, edge, cval = a.truncate, a.edge, a.cval
    order = [0] * len(shape) if order is None else list(order)
    klen = max((gaussian_kernel_len_impl(s, truncate, single=single) for s in sigma), default=1)
    kernel, work = _buf(klen, single=single), _buf(len(x), single=single)
    out = _buf(len(x), single=single)
    written = _call(
        base,
        single=single,
        args=[
            *_v(x, single=single),
            _sizes(shape),
            _array(sigma, single=single),
            _sizes(order),
            _num(truncate, single=single),
            ctypes.c_int32(_edge(edge)),
            _num(cval, single=single),
            *_o(kernel, klen),
            *_o(work, len(x)),
            *_o(out, len(x)),
        ],
    )
    return list(out)[:written]


@packed(
    "x: Sequence[float], shape: Sequence[int], sigma: Sequence[float], "
    "order: Sequence[int] | None = None, truncate: float = 4.0, "
    "edge: str | int = 'reflect', cval: float = 0.0"
)
def gaussian_filter_2d_impl(a: Args, *, single: bool) -> list[float]:
    """Smooth a row-major 2-D array with a Gaussian."""
    return _gaussian_nd("gaussian_filter_2d", a, single=single)


@packed(
    "x: Sequence[float], shape: Sequence[int], sigma: Sequence[float], "
    "order: Sequence[int] | None = None, truncate: float = 4.0, "
    "edge: str | int = 'reflect', cval: float = 0.0"
)
def gaussian_filter_3d_impl(a: Args, *, single: bool) -> list[float]:
    """Smooth a row-major 3-D array with a Gaussian."""
    return _gaussian_nd("gaussian_filter_3d", a, single=single)


_IMPLS = (
    gaussian_filter_1d_impl,
    gaussian_filter_1d_u_impl,
    gaussian_filter_2d_impl,
    gaussian_filter_3d_impl,
    gaussian_kernel_impl,
    gaussian_kernel_len_impl,
    kaiser_filter_len_impl,
    kaiser_lowpass_impl,
    resample_fourier_impl,
    resample_fourier_u_impl,
    resample_poly_impl,
    resample_poly_kaiser_impl,
    resample_poly_len_impl,
    resample_poly_u_impl,
    savgol_coeffs_impl,
    savgol_coeffs_work_len_impl,
    savgol_filter_impl,
    savgol_filter_u_impl,
    savgol_filter_work_len_impl,
    upfirdn_impl,
    upfirdn_len_impl,
    upfirdn_u_impl,
)


SIGNAL: dict[str, Callable[..., Any]] = {}
for _impl in _IMPLS:
    for _single in (False, True):
        _made = pair(_impl, single=_single)
        SIGNAL[_made.__name__] = _made
