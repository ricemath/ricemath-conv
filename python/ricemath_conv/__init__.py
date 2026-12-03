# Copyright (c) 2026 Kevin J. Rice
"""Pure-Python ctypes bindings over the ricemath-conv C library."""

from __future__ import annotations

from ricemath_conv import _native
from ricemath_conv._errors import (
    ConvError,
    InvalidInputError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownConvError,
)
from ricemath_conv._functions import PUBLIC, Complex, Method, Mode
from ricemath_conv._native import LibraryNotFoundError

globals().update(PUBLIC)
__version__ = (_native.load().rm_conv_version() or b"").decode()
__all__ = list(PUBLIC)
__all__ += [
    "Complex",
    "ConvError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "Method",
    "Mode",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownConvError",
    "__version__",
]
