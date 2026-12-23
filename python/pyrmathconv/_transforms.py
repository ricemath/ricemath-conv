# Copyright (c) 2026 Kevin J. Rice
"""Optional uncertainty and exact integer adapters over the C ABI."""

from __future__ import annotations

import array
import ctypes
import functools
import inspect
import math
from dataclasses import dataclass

from pyrmathconv import _native
from pyrmathconv._errors import ConvError, check

LINEAR = (
    "convolve",
    "correlate",
    "fftconvolve",
    "fftcorrelate",
    "oaconvolve",
    "oacorrelate",
    "circular_convolve",
    "circular_correlate",
    "convolve_3d",
)
NONLINEAR = (
    "wiener_deconvolve",
    "wiener_deconvolve_nsr",
    "tikhonov_gcv",
    "tikhonov_lcurve",
)


def _sd(value: object, n: object, name: object, single: object) -> object:
    sample, _ = _native.sample_types(single=single)
    try:
        values = [value] if isinstance(value, (int, float)) else list(value)
        values = [sample(v).value for v in values]
    except (TypeError, ValueError, OverflowError) as error:
        message = f"{name}: real standard uncertainties required"
        raise ValueError(message) from error
    if len(values) not in (1, n) or any(not math.isfinite(v) or v < 0 for v in values):
        message = f"{name}: finite nonnegative scalar or one value per sample required"
        raise ValueError(message)
    return values


def _buffer(n: object, single: object) -> object:
    return array.array("f" if single else "d", [0]) * n


def exact_scratch_len(nx: object, nk: object) -> object:
    """Return the checked number of uint64 workspace words for exact convolution."""
    fn = _native.load().rm_conv_exact_scratch_len
    fn.argtypes = [
        ctypes.c_size_t,
        ctypes.c_size_t,
        ctypes.POINTER(ctypes.c_size_t),
        ctypes.POINTER(_native.Detail),
    ]
    fn.restype = ctypes.c_int32
    result, detail = ctypes.c_size_t(), _native.Detail()
    check(fn(nx, nk, ctypes.byref(result), ctypes.byref(detail)), detail)
    return result.value


def convolve_exact(x: object, k: object) -> object:
    """Return exact Python integers for signed i64 inputs, without floating conversion."""
    if any(not isinstance(v, int) or not -(1 << 63) <= v < (1 << 63) for v in (*x, *k)):
        message = "x and k must contain signed i64 integers"
        raise ValueError(message)
    size = ctypes.c_size_t
    i64, u64 = ctypes.c_int64, ctypes.c_uint64
    n = max(0, len(x) + len(k) - 1)
    scratch = (u64 * exact_scratch_len(len(x), len(k)))()
    low, high = (u64 * n)(), (i64 * n)()
    fn = _native.load().rm_conv_convolve_exact
    fn.argtypes = [
        ctypes.POINTER(i64),
        size,
        ctypes.POINTER(i64),
        size,
        ctypes.POINTER(u64),
        size,
        ctypes.POINTER(u64),
        ctypes.POINTER(i64),
        size,
        ctypes.POINTER(size),
        ctypes.POINTER(_native.Detail),
    ]
    fn.restype = ctypes.c_int32
    written, detail = size(), _native.Detail()
    check(
        fn(
            (i64 * len(x))(*x),
            len(x),
            (i64 * len(k))(*k),
            len(k),
            scratch,
            len(scratch),
            low,
            high,
            n,
            ctypes.byref(written),
            ctypes.byref(detail),
        ),
        detail,
    )
    return [(high[i] << 64) + low[i] for i in range(written.value)]


def _gcv_u(data: object, *, single: object = False) -> object:
    y, k, lambda_, std_dev, work, scratch = (
        data[p] for p in ("y", "k", "lambda_", "std_dev", "work", "scratch")
    )
    sample, cplx = _native.sample_types(single=single)
    size = ctypes.c_size_t
    ptr = ctypes.POINTER(sample)
    fn = getattr(_native.load(), "rm_conv_tikhonov_gcv_u" + ("_f32" if single else ""))
    fn.argtypes = [
        ptr,
        size,
        ptr,
        size,
        sample,
        ptr,
        size,
        ptr,
        size,
        ctypes.POINTER(cplx),
        size,
        ptr,
        ptr,
        ctypes.POINTER(_native.Detail),
    ]
    fn.restype = ctypes.c_int32
    sy = _sd(std_dev, len(y), "std_dev", single)
    arrays = [(sample * len(v))(*v) for v in (y, k, sy)]
    w = (sample * len(work)).from_buffer(work)
    c = (cplx * (memoryview(scratch).nbytes // ctypes.sizeof(cplx))).from_buffer(
        scratch
    )
    score, sd, detail = sample(), sample(), _native.Detail()
    check(
        fn(
            arrays[0],
            len(y),
            arrays[1],
            len(k),
            lambda_,
            arrays[2],
            len(sy),
            w,
            len(w),
            c,
            len(c),
            ctypes.byref(score),
            ctypes.byref(sd),
            ctypes.byref(detail),
        ),
        detail,
    )
    return score.value, sd.value


@dataclass(frozen=True)
class ComplexUncertainty:
    """Component standard deviations and covariance, one entry per output sample."""

    real: list[float]
    imag: list[float]
    covariance: list[float]

    def amplitude_phase(self, values: object) -> object:
        """Return amplitude and phase uncertainties; reject unresolved amplitudes."""
        if len(values) != len(self.real):
            message = "values must match the uncertainty length"
            raise ValueError(message)
        amplitude, phase = [], []
        for z, sr, si, cov in zip(
            values, self.real, self.imag, self.covariance, strict=True
        ):
            r2 = z.real * z.real + z.imag * z.imag
            if r2 <= sr * sr + si * si:
                message = "amplitude indistinguishable from zero; phase undefined"
                raise ValueError(message)
            cross = 2 * z.real * z.imag * cov
            amplitude.append(
                math.sqrt(max(0, (z.real**2 * sr**2 + z.imag**2 * si**2 + cross) / r2))
            )
            phase.append(
                math.sqrt(
                    max(0, (z.imag**2 * sr**2 + z.real**2 * si**2 - cross) / r2**2)
                )
            )
        return amplitude, phase


def _complex_call(
    base: object, ordinary: object, args: object, uncertainties: object, single: object
) -> object:
    sd, sdk = uncertainties
    x, k = args["x"], args["k"]
    x = [complex(v.re, v.im) if hasattr(v, "re") else complex(v) for v in x]
    k = [complex(v.re, v.im) if hasattr(v, "re") else complex(v) for v in k]
    capacity = memoryview(args["out"]).nbytes // (8 if single else 16)

    def op(a: object, b: object) -> object:
        out = _buffer(capacity, single)
        call = dict(args, x=a, k=b, out=out)
        n = ordinary(**call)
        return list(out[:n])

    xr, xi = [z.real for z in x], [z.imag for z in x]
    kr, ki = [z.real for z in k], [z.imag for z in k]
    sign = -1 if "correlate" in base else 1
    rr, ii, ri, ir = op(xr, kr), op(xi, ki), op(xr, ki), op(xi, kr)
    values = [
        complex(a - sign * b, sign * c + d)
        for a, b, c, d in zip(rr, ii, ri, ir, strict=True)
    ]
    if sd is not None or sdk is not None:

        def components(s: object, n: object, name: object) -> object:
            if isinstance(s, dict):
                if set(s) != {"real", "imag"}:
                    message = f"{name}: real and imag components required"
                    raise ValueError(message)
                a, b = s["real"], s["imag"]
            else:
                a = b = 0 if s is None else s
            return [(_sd(v, n, name, single) * n)[:n] for v in (a, b)]

        sxr, sxi = components(sd, len(x), "std_dev")
        skr, ski = components(sdk, len(k), "std_dev_k")
        vxr, vxi, vkr, vki = [[v * v for v in s] for s in (sxr, sxi, skr, ski)]

        def sq(v: object) -> object:
            return [a * a for a in v]

        def add(a: object, b: object) -> object:
            return [p + q for p, q in zip(a, b, strict=True)]

        vr = add(
            add(op(vxr, add(sq(kr), vkr)), op(vxi, add(sq(ki), vki))),
            add(op(sq(xr), vkr), op(sq(xi), vki)),
        )
        vi = add(
            add(op(vxr, add(sq(ki), vki)), op(vxi, add(sq(kr), vkr))),
            add(op(sq(xr), vki), op(sq(xi), vkr)),
        )
        covariance = add(
            op(
                [sign * (a - b) for a, b in zip(vxr, vxi, strict=True)],
                [a * b for a, b in zip(kr, ki, strict=True)],
            ),
            op(
                [a * b for a, b in zip(xr, xi, strict=True)],
                [a - b for a, b in zip(vkr, vki, strict=True)],
            ),
        )
        uncertainty = ComplexUncertainty(
            [math.sqrt(max(0, v)) for v in vr],
            [math.sqrt(max(0, v)) for v in vi],
            covariance,
        )
    flat = [component for z in values for component in (z.real, z.imag)]
    target = memoryview(args["out"]).cast("B").cast("f" if single else "d")
    target[: len(flat)] = (
        _buffer(0, single) if not flat else array.array("f" if single else "d", flat)
    )
    return len(values) if sd is None and sdk is None else (len(values), uncertainty)


def _optional(
    base: object, ordinary: object, raw: object, public: object, single: object
) -> object:
    signature = inspect.signature(raw[public])

    def call(
        *args: object,
        std_dev: object = None,
        std_dev_k: object = None,
        **kwargs: object,
    ) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        if base in LINEAR and any(
            isinstance(v, complex) or hasattr(v, "im")
            for v in (*bound["x"], *bound["k"])
        ):
            return _complex_call(base, ordinary, bound, (std_dev, std_dev_k), single)
        if std_dev is None and std_dev_k is None:
            return ordinary(*args, **kwargs)
        signal = bound.get("x", bound.get("y"))
        sy = _sd(0 if std_dev is None else std_dev, len(signal), "std_dev", single)
        n = (
            len(signal)
            if base == "tikhonov_lcurve"
            else (len(bound["out"]) if "out" in bound else 1)
        )
        extra = dict(bound, std_dev=sy)
        if base in LINEAR:
            extra["std_dev_k"] = _sd(
                0 if std_dev_k is None else std_dev_k,
                len(bound["k"]),
                "std_dev_k",
                single,
            )
            helper = "u3_work_len" if base == "convolve_3d" else "u_work_len"
            lengths = (
                (bound["shape"], bound["k_shape"])
                if base == "convolve_3d"
                else (len(signal), len(bound["k"]))
            )
            mode = bound.get("mode", 0)
            work_len = raw[helper](*lengths, mode)
        else:
            if std_dev_k is not None:
                message = "std_dev_k: kernel and regularisation are fixed"
                raise ValueError(message)
            work_len = 4 * len(signal)
        extra["work"] = _buffer(work_len, single)
        suffix = "_f32" if single else ""
        if base == "tikhonov_gcv":
            return _gcv_u(extra, single=single)
        out_std = _buffer(n, single)
        result = raw[base + "_u" + suffix](**extra, out_std=out_std)
        return result, list(out_std[: n if base == "tikhonov_lcurve" else int(result)])

    call.__name__ = public
    call.__wrapped__ = ordinary
    call.__signature__ = signature.replace(
        parameters=[
            *signature.parameters.values(),
            inspect.Parameter("std_dev", inspect.Parameter.KEYWORD_ONLY, default=None),
            inspect.Parameter(
                "std_dev_k", inspect.Parameter.KEYWORD_ONLY, default=None
            ),
        ]
    )
    call.__doc__ = ordinary.__doc__
    return call


def install(public: object, raw: object) -> object:
    """Extend existing backend calls with optional uncertainty; retain legacy call behavior."""
    for base in (*LINEAR, *NONLINEAR):
        for suffix in ("", "_f32"):
            name = base + suffix
            public[name] = _optional(base, public[name], raw, name, bool(suffix))
    public.update(
        exact_scratch_len=exact_scratch_len,
        convolve_exact=convolve_exact,
        ComplexUncertainty=ComplexUncertainty,
    )
    for single in (False, True):
        suffix = "_f32" if single else ""

        def gcv(*args: object, _single: object = single, **kwargs: object) -> object:
            signature = inspect.Signature(
                [
                    inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD)
                    for p in ("y", "k", "lambda_", "std_dev", "work", "scratch")
                ]
            )
            return _gcv_u(signature.bind(*args, **kwargs).arguments, single=_single)

        gcv.__signature__ = inspect.Signature(
            [
                inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD)
                for p in ("y", "k", "lambda_", "std_dev", "work", "scratch")
            ]
        )
        public["tikhonov_gcv_u" + suffix] = gcv


def translate(function: object, backend: object) -> object:
    """Keep C adapter errors in the active compiled backend's public exception hierarchy."""

    @functools.wraps(function)
    def call(*args: object, **kwargs: object) -> object:
        try:
            return function(*args, **kwargs)
        except ConvError as error:
            converted = getattr(backend, type(error).__name__)(str(error))
            converted.__dict__.update(error.__dict__)
            raise converted from error

    return call
