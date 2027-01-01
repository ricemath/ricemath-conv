# Copyright (c) 2026 Kevin J. Rice
"""Shared checked conversions for generated number forms; numpy is never imported here."""

from __future__ import annotations

import ctypes
import dataclasses
import functools
import inspect
import struct
import sys
from fractions import Fraction
from typing import TYPE_CHECKING, Any, SupportsFloat, SupportsIndex

from pyrmathconv import _native
from pyrmathconv._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable


class _Ratio(ctypes.Structure):
    """The C ABI's signed 64-bit rational input."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


def _is_float32(value: object) -> bool:
    """Recognize numpy's scalar only when numpy is already loaded by the caller."""
    numpy = sys.modules.get("numpy")
    scalar = getattr(numpy, "float32", ())
    return isinstance(value, scalar)


def _checked_float(value: object) -> float:
    """Reject bool and integers whose conversion would lose a bit."""
    if isinstance(value, (bool, str, bytes, bytearray)):
        message = "expected a real number, not bool or text"
        raise TypeError(message)
    if isinstance(value, int) and int(float(value)) != value:
        message = "integer is not exactly representable as float"
        raise ValueError(message)
    if isinstance(value, Fraction):
        _checked_float(value.numerator)
        _checked_float(value.denominator)
    if not isinstance(value, (SupportsFloat, SupportsIndex)):
        message = "expected a real number"
        raise TypeError(message)
    return float(value)


def _ratio_call(name: str, values: list[Any]) -> int:
    """Call the generated C ratio export with checked, bounded rational fields."""
    inputs = []
    for value in values:
        ratio = Fraction(value)
        if not -(2**63) <= ratio.numerator < 2**63 or ratio.denominator >= 2**63:
            message = "ratio fields are outside the signed 64-bit range"
            raise OverflowError(message)
        inputs.append(_Ratio(ratio.numerator, ratio.denominator))
    function = getattr(_native.load(), f"rm_conv_{name}_ratio")
    function.argtypes = [_Ratio] * len(inputs) + [
        ctypes.POINTER(ctypes.c_size_t), ctypes.POINTER(_native.Detail),
    ]
    function.restype = ctypes.c_int32
    out, detail = ctypes.c_size_t(), _native.Detail()
    check(function(*inputs, ctypes.byref(out), ctypes.byref(detail)), detail)
    return out.value


def _values(arguments: dict[str, Any], real: dict[str, str]) -> list[Any]:
    """Flatten only the real parameters, leaving integer controls alone."""
    values = []
    for name, kind in real.items():
        if name in arguments and arguments[name] is not None:
            value = arguments[name]
            if kind == "peak":
                values.extend(getattr(value, f.name) for f in dataclasses.fields(value)
                              if f.name not in {"index", "left_base", "right_base"})
            else:
                values.extend(value if kind == "list" else [value])
    return values


def _convert(arguments: dict[str, Any], real: dict[str, str], *, single: bool) -> None:
    """Check and convert real inputs without changing plain float bits."""
    def number(value: object) -> float:
        result = _checked_float(value)
        if single:
            struct.pack("f", result)  # Raises OverflowError for finite values outside f32.
        return result

    for name, kind in real.items():
        if name in arguments and arguments[name] is not None:
            value = arguments[name]
            if kind == "peak":
                arguments[name] = dataclasses.replace(value, **{
                    f.name: number(getattr(value, f.name)) for f in dataclasses.fields(value)
                    if f.name not in {"index", "left_base", "right_base"}
                })
            else:
                arguments[name] = [number(v) for v in value] if kind == "list" else number(value)


def _wrapper(
    name: str, plain: Callable[..., Any], single_fn: Callable[..., Any], form: dict[str, Any],
    *, force_single: bool = False,
) -> Callable[..., Any]:
    """Keep the existing signature and delegate to the selected backend."""
    signature = inspect.signature(single_fn if force_single else plain)

    @functools.wraps(single_fn if force_single else plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = _values(bound.arguments, form["real"])
        for value in values:
            _checked_float(value)
        single = force_single or (
            form["f32"] and bool(values) and all(_is_float32(v) for v in values)
        )
        exact = any(isinstance(v, (int, Fraction)) for v in values)
        mixed = any(isinstance(v, float) and not _is_float32(v) for v in values)
        if exact and not mixed and form["ratio"] and not single:
            bound.apply_defaults()
            # All scalar defaults join the selected ratio form.
            return _ratio_call(name, _values(bound.arguments, form["real"]))
        if not form["ratio"] and any(isinstance(v, Fraction) for v in values) and not mixed:
            message = f"{name}: no ratio conversion workspace in the existing C ABI"
            raise TypeError(message)
        _convert(bound.arguments, form["real"], single=single)
        return (single_fn if single and form["f32"] else plain)(*bound.args, **bound.kwargs)

    return call


def _install_forms(
    namespace: dict[str, Any], forms: dict[str, Any], originals: dict[str, Any],
) -> None:
    """Wrap the active implementations once, preserving existing explicit f32 names."""
    for name, form in forms.items():
        plain = namespace[name]
        originals[name] = plain
        single_fn = namespace.get(name + "_f32", plain)
        wrapper = _wrapper(name, plain, single_fn, form)
        backend = namespace.get("_native_pyo3")
        namespace[name] = namespace["_translate"](wrapper, backend) if backend else wrapper
        if form["f32"]:
            namespace[name + "_f32"] = _wrapper(
                name, plain, single_fn, form, force_single=True,
            )
