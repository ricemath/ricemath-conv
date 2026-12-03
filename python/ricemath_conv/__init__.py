"""Pure-Python ctypes bindings over the ricemath-conv C library."""

from __future__ import annotations

from ricemath_conv import _errors, _functions, _native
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
__all__ = [
    *PUBLIC,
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
_ = (_errors, _functions)
