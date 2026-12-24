# Copyright (c) 2026 Kevin J. Rice
"""Resampling and smoothing over the C library: buffers are made here, results are lists."""

from __future__ import annotations

import ctypes
import inspect
from typing import TYPE_CHECKING, Any

from pyrmathconv import _native
from pyrmathconv._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

EDGES = {"reflect": 0, "nearest": 1, "constant": 2, "periodic": 3, "polynomial": 4}


def _sample(*, single: bool) -> Any:
    return ctypes.c_float if single else ctypes.c_double


def _array(values: Sequence[float], *, single: bool) -> Any:
    """Copy a sequence into a C array of the sample type."""
    return (_sample(single=single) * len(values))(*values)


def _sizes(values: Sequence[int]) -> Any:
    return (ctypes.c_size_t * len(values))(*values)


def _edge(edge: str | int) -> int:
    if isinstance(edge, str):
        if edge not in EDGES:
            msg = f"edge must be one of {sorted(EDGES)}"
            raise ValueError(msg)
        return EDGES[edge]
    return int(edge)


def _std(values: float | Sequence[float]) -> list[float]:
    return [float(values)] if isinstance(values, (int, float)) else list(values)


def _call(base: str, *, single: bool, args: list[Any]) -> int:
    """Call `rm_conv_<base>` with the arguments and the written count and detail last."""
    function = getattr(_native.load(), f"rm_conv_{base}" + ("_f32" if single else ""))
    written = ctypes.c_size_t()
    detail = _native.Detail()
    check(function(*args, ctypes.byref(written), ctypes.byref(detail)), detail)
    return written.value


def _len(base: str, *, single: bool, args: list[Any]) -> int:
    return _call(base, single=single, args=args)


def _num(value: float, *, single: bool) -> Any:
    return _sample(single=single)(value)


def _n(value: int) -> Any:
    return ctypes.c_size_t(value)


def _buf(count: int, *, single: bool) -> Any:
    return (_sample(single=single) * count)()


def _work(count: int) -> Any:
    return (ctypes.c_double * count)()


def upfirdn_len_impl(single: bool, nx: int, nh: int, up: int, down: int) -> int:
    """Length of the upfirdn output."""
    return _len("upfirdn_len", single=single, args=[_n(nx), _n(nh), _n(up), _n(down)])


def upfirdn_impl(
    single: bool, x: Sequence[float], h: Sequence[float], up: int, down: int
) -> list[float]:
    """Upsample, filter and downsample; the filter delay stays."""
    count = upfirdn_len_impl(single, len(x), len(h), up, down)
    out = _buf(count, single=single)
    xs, hs = _array(x, single=single), _array(h, single=single)
    written = _call(
        "upfirdn",
        single=single,
        args=[xs, _n(len(x)), hs, _n(len(h)), _n(up), _n(down), out, _n(count)],
    )
    return list(out)[:written]


def upfirdn_u_impl(
    single: bool,
    x: Sequence[float],
    h: Sequence[float],
    up: int,
    down: int,
    std_dev: float | Sequence[float],
) -> tuple[list[float], list[float]]:
    """As `upfirdn`, with the standard uncertainty of each output."""
    count = upfirdn_len_impl(single, len(x), len(h), up, down)
    out, out_std = _buf(count, single=single), _buf(count, single=single)
    sd = _std(std_dev)
    written = _call(
        "upfirdn_u",
        single=single,
        args=[
            _array(x, single=single),
            _n(len(x)),
            _array(h, single=single),
            _n(len(h)),
            _n(up),
            _n(down),
            _array(sd, single=single),
            _n(len(sd)),
            out,
            _n(count),
            out_std,
            _n(count),
        ],
    )
    return list(out)[:written], list(out_std)[:written]


def resample_poly_len_impl(single: bool, nx: int, up: int, down: int) -> int:
    """Length of the resampled signal."""
    return _len("resample_poly_len", single=single, args=[_n(nx), _n(up), _n(down)])


def kaiser_filter_len_impl(single: bool, up: int, down: int, half_width: int) -> int:
    """Length of the Kaiser filter."""
    return _len(
        "kaiser_filter_len", single=single, args=[_n(up), _n(down), _n(half_width)]
    )


def kaiser_lowpass_impl(
    single: bool, up: int, down: int, half_width: int, beta: float
) -> list[float]:
    """Design the Kaiser low-pass filter."""
    count = kaiser_filter_len_impl(single, up, down, half_width)
    h = _buf(count, single=single)
    written = _call(
        "kaiser_lowpass",
        single=single,
        args=[
            _n(up),
            _n(down),
            _n(half_width),
            _num(beta, single=single),
            h,
            _n(count),
        ],
    )
    return list(h)[:written]


def resample_poly_impl(
    single: bool, x: Sequence[float], up: int, down: int, h: Sequence[float]
) -> list[float]:
    """Resample by up / down with a filter you give."""
    count = resample_poly_len_impl(single, len(x), up, down)
    out = _buf(count, single=single)
    written = _call(
        "resample_poly",
        single=single,
        args=[
            _array(x, single=single),
            _n(len(x)),
            _n(up),
            _n(down),
            _array(h, single=single),
            _n(len(h)),
            out,
            _n(count),
        ],
    )
    return list(out)[:written]


def resample_poly_u_impl(
    single: bool,
    x: Sequence[float],
    up: int,
    down: int,
    h: Sequence[float],
    std_dev: float | Sequence[float],
) -> tuple[list[float], list[float]]:
    """As `resample_poly`, with the standard uncertainty of each output."""
    count = resample_poly_len_impl(single, len(x), up, down)
    out, out_std = _buf(count, single=single), _buf(count, single=single)
    sd = _std(std_dev)
    written = _call(
        "resample_poly_u",
        single=single,
        args=[
            _array(x, single=single),
            _n(len(x)),
            _n(up),
            _n(down),
            _array(h, single=single),
            _n(len(h)),
            _array(sd, single=single),
            _n(len(sd)),
            out,
            _n(count),
            out_std,
            _n(count),
        ],
    )
    return list(out)[:written], list(out_std)[:written]


def resample_poly_kaiser_impl(
    single: bool, x: Sequence[float], up: int, down: int, half_width: int, beta: float
) -> tuple[list[float], list[float]]:
    """Resample with a Kaiser filter; return the signal and the filter."""
    count = resample_poly_len_impl(single, len(x), up, down)
    flen = kaiser_filter_len_impl(single, up, down, half_width)
    out, filt = _buf(count, single=single), _buf(flen, single=single)
    written = _call(
        "resample_poly_kaiser",
        single=single,
        args=[
            _array(x, single=single),
            _n(len(x)),
            _n(up),
            _n(down),
            _n(half_width),
            _num(beta, single=single),
            out,
            _n(count),
            filt,
            _n(flen),
        ],
    )
    return list(out)[:written], list(filt)


def resample_fourier_impl(single: bool, x: Sequence[float], nout: int) -> list[float]:
    """Resample a periodic signal to `nout` samples."""
    out = _buf(nout, single=single)
    written = _call(
        "resample_fourier",
        single=single,
        args=[_array(x, single=single), _n(len(x)), out, _n(nout)],
    )
    return list(out)[:written]


def resample_fourier_u_impl(
    single: bool, x: Sequence[float], std_dev: float | Sequence[float], nout: int
) -> tuple[list[float], list[float]]:
    """As `resample_fourier`, with the standard uncertainty of each output."""
    out, out_std = _buf(nout, single=single), _buf(nout, single=single)
    sd = _std(std_dev)
    written = _call(
        "resample_fourier_u",
        single=single,
        args=[
            _array(x, single=single),
            _n(len(x)),
            _array(sd, single=single),
            _n(len(sd)),
            out,
            _n(nout),
            out_std,
            _n(nout),
        ],
    )
    return list(out)[:written], list(out_std)[:written]


def savgol_coeffs_work_len_impl(single: bool, window: int, degree: int) -> int:
    """Work size, in doubles, for `savgol_coeffs`."""
    return _len("savgol_coeffs_work_len", single=single, args=[_n(window), _n(degree)])


def savgol_filter_work_len_impl(single: bool, window: int, degree: int) -> int:
    """Work size, in doubles, for `savgol_filter`."""
    return _len("savgol_filter_work_len", single=single, args=[_n(window), _n(degree)])


def savgol_coeffs_impl(
    single: bool, window: int, degree: int, deriv: int = 0, delta: float = 1.0
) -> list[float]:
    """The Savitzky-Golay weights."""
    nwork = savgol_coeffs_work_len_impl(single, window, degree)
    coeffs, work = _buf(window, single=single), _work(nwork)
    written = _call(
        "savgol_coeffs",
        single=single,
        args=[
            _n(window),
            _n(degree),
            _n(deriv),
            _num(delta, single=single),
            coeffs,
            _n(window),
            work,
            _n(nwork),
        ],
    )
    return list(coeffs)[:written]


def savgol_filter_impl(
    single: bool,
    x: Sequence[float],
    window: int,
    degree: int,
    deriv: int = 0,
    delta: float = 1.0,
    edge: str | int = "reflect",
    cval: float = 0.0,
) -> list[float]:
    """Smooth, or differentiate, a signal."""
    nwork = savgol_filter_work_len_impl(single, window, degree)
    out, work = _buf(len(x), single=single), _work(nwork)
    written = _call(
        "savgol_filter",
        single=single,
        args=[
            _array(x, single=single),
            _n(len(x)),
            _n(window),
            _n(degree),
            _n(deriv),
            _num(delta, single=single),
            ctypes.c_int32(_edge(edge)),
            _num(cval, single=single),
            out,
            _n(len(x)),
            work,
            _n(nwork),
        ],
    )
    return list(out)[:written]


def savgol_filter_u_impl(
    single: bool,
    x: Sequence[float],
    window: int,
    degree: int,
    std_dev: float | Sequence[float],
    deriv: int = 0,
    delta: float = 1.0,
    edge: str | int = "reflect",
    cval: float = 0.0,
) -> tuple[list[float], list[float]]:
    """As `savgol_filter`, with the standard uncertainty of each output."""
    nwork = savgol_filter_work_len_impl(single, window, degree)
    out, out_std = _buf(len(x), single=single), _buf(len(x), single=single)
    work, sd = _work(nwork), _std(std_dev)
    written = _call(
        "savgol_filter_u",
        single=single,
        args=[
            _array(x, single=single),
            _n(len(x)),
            _n(window),
            _n(degree),
            _n(deriv),
            _num(delta, single=single),
            ctypes.c_int32(_edge(edge)),
            _num(cval, single=single),
            _array(sd, single=single),
            _n(len(sd)),
            out,
            _n(len(x)),
            out_std,
            _n(len(x)),
            work,
            _n(nwork),
        ],
    )
    return list(out)[:written], list(out_std)[:written]


def gaussian_kernel_len_impl(single: bool, sigma: float, truncate: float = 4.0) -> int:
    """Length of the Gaussian kernel."""
    return _len(
        "gaussian_kernel_len",
        single=single,
        args=[_num(sigma, single=single), _num(truncate, single=single)],
    )


def gaussian_kernel_impl(
    single: bool, sigma: float, order: int = 0, truncate: float = 4.0
) -> list[float]:
    """The sampled Gaussian kernel, or its derivative of `order`."""
    count = gaussian_kernel_len_impl(single, sigma, truncate)
    kernel = _buf(count, single=single)
    written = _call(
        "gaussian_kernel",
        single=single,
        args=[
            _num(sigma, single=single),
            _n(order),
            _num(truncate, single=single),
            kernel,
            _n(count),
        ],
    )
    return list(kernel)[:written]


def gaussian_filter_1d_impl(
    single: bool,
    x: Sequence[float],
    sigma: float,
    order: int = 0,
    truncate: float = 4.0,
    edge: str | int = "reflect",
    cval: float = 0.0,
) -> list[float]:
    """Smooth a signal with a Gaussian."""
    klen = gaussian_kernel_len_impl(single, sigma, truncate)
    kernel, out = _buf(klen, single=single), _buf(len(x), single=single)
    written = _call(
        "gaussian_filter_1d",
        single=single,
        args=[
            _array(x, single=single),
            _n(len(x)),
            _num(sigma, single=single),
            _n(order),
            _num(truncate, single=single),
            ctypes.c_int32(_edge(edge)),
            _num(cval, single=single),
            kernel,
            _n(klen),
            out,
            _n(len(x)),
        ],
    )
    return list(out)[:written]


def gaussian_filter_1d_u_impl(
    single: bool,
    x: Sequence[float],
    sigma: float,
    std_dev: float | Sequence[float],
    order: int = 0,
    truncate: float = 4.0,
    edge: str | int = "reflect",
    cval: float = 0.0,
) -> tuple[list[float], list[float]]:
    """As `gaussian_filter_1d`, with the standard uncertainty of each output."""
    klen = gaussian_kernel_len_impl(single, sigma, truncate)
    kernel = _buf(klen, single=single)
    out, out_std = _buf(len(x), single=single), _buf(len(x), single=single)
    sd = _std(std_dev)
    written = _call(
        "gaussian_filter_1d_u",
        single=single,
        args=[
            _array(x, single=single),
            _n(len(x)),
            _num(sigma, single=single),
            _n(order),
            _num(truncate, single=single),
            ctypes.c_int32(_edge(edge)),
            _num(cval, single=single),
            _array(sd, single=single),
            _n(len(sd)),
            kernel,
            _n(klen),
            out,
            _n(len(x)),
            out_std,
            _n(len(x)),
        ],
    )
    return list(out)[:written], list(out_std)[:written]


def _gaussian_nd(
    base: str,
    single: bool,
    x: Sequence[float],
    shape: Sequence[int],
    sigma: Sequence[float],
    order: Sequence[int] | None,
    truncate: float,
    edge: str | int,
    cval: float,
) -> list[float]:
    """Separable Gaussian over 2 or 3 axes; the kernel is as long as the widest axis."""
    order = [0] * len(shape) if order is None else list(order)
    klen = max(
        (gaussian_kernel_len_impl(single, s, truncate) for s in sigma), default=1
    )
    kernel, work = _buf(klen, single=single), _buf(len(x), single=single)
    out = _buf(len(x), single=single)
    written = _call(
        base,
        single=single,
        args=[
            _array(x, single=single),
            _n(len(x)),
            _sizes(shape),
            _array(sigma, single=single),
            _sizes(order),
            _num(truncate, single=single),
            ctypes.c_int32(_edge(edge)),
            _num(cval, single=single),
            kernel,
            _n(klen),
            work,
            _n(len(x)),
            out,
            _n(len(x)),
        ],
    )
    return list(out)[:written]


def gaussian_filter_2d_impl(
    single: bool,
    x: Sequence[float],
    shape: Sequence[int],
    sigma: Sequence[float],
    order: Sequence[int] | None = None,
    truncate: float = 4.0,
    edge: str | int = "reflect",
    cval: float = 0.0,
) -> list[float]:
    """Smooth a row-major 2-D array with a Gaussian."""
    return _gaussian_nd(
        "gaussian_filter_2d", single, x, shape, sigma, order, truncate, edge, cval
    )


def gaussian_filter_3d_impl(
    single: bool,
    x: Sequence[float],
    shape: Sequence[int],
    sigma: Sequence[float],
    order: Sequence[int] | None = None,
    truncate: float = 4.0,
    edge: str | int = "reflect",
    cval: float = 0.0,
) -> list[float]:
    """Smooth a row-major 3-D array with a Gaussian."""
    return _gaussian_nd(
        "gaussian_filter_3d", single, x, shape, sigma, order, truncate, edge, cval
    )


_IMPLS = (
    upfirdn_impl,
    upfirdn_u_impl,
    resample_poly_len_impl,
    kaiser_filter_len_impl,
    kaiser_lowpass_impl,
    resample_poly_impl,
    resample_poly_u_impl,
    resample_poly_kaiser_impl,
    resample_fourier_impl,
    resample_fourier_u_impl,
    savgol_coeffs_work_len_impl,
    savgol_filter_work_len_impl,
    savgol_coeffs_impl,
    savgol_filter_impl,
    savgol_filter_u_impl,
    gaussian_kernel_len_impl,
    gaussian_kernel_impl,
    gaussian_filter_1d_impl,
    gaussian_filter_1d_u_impl,
    gaussian_filter_2d_impl,
    gaussian_filter_3d_impl,
    upfirdn_len_impl,
)


def _pair(impl: Callable[..., Any], *, single: bool) -> Callable[..., Any]:
    """Drop the `single` argument of an implementation and fix it."""
    name = impl.__name__.removesuffix("_impl") + ("_f32" if single else "")

    def call(*args: Any, **named: Any) -> Any:
        return impl(single, *args, **named)

    sig = inspect.signature(impl)
    new_sig = sig.replace(parameters=list(sig.parameters.values())[1:])
    for key, value in (
        ("__signature__", new_sig),
        ("__name__", name),
        ("__qualname__", name),
    ):
        setattr(call, key, value)
    call.__doc__ = impl.__doc__
    return call


SIGNAL: dict[str, Callable[..., Any]] = {}
for _impl in _IMPLS:
    for _single in (False, True):
        _made = _pair(_impl, single=_single)
        SIGNAL[_made.__name__] = _made
