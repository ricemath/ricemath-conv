# Copyright (c) 2026 Kevin J. Rice
"""Pure-Python ctypes bindings over the ricemath-conv C library."""

from __future__ import annotations

from pyrmconv import _native
from pyrmconv._errors import (
    ConvError,
    InvalidInputError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownConvError,
)
from pyrmconv._functions import PUBLIC, Complex, Method, Mode
from pyrmconv._native import LibraryNotFoundError

globals().update(PUBLIC)
__version__ = (_native.load().rm_conv_version() or b"").decode()
# The functions are bound at run time; __init__.pyi declares them and the literal __all__.
globals()["__all__"] = [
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
