# Copyright (c) 2026 Kevin J. Rice
"""Pure-Python ctypes bindings over the ricemath-conv C library."""

from __future__ import annotations

from pyrmconv import _native
from pyrmconv._errors import (
    ConvError as ConvError,
)
from pyrmconv._errors import (
    InvalidInputError as InvalidInputError,
)
from pyrmconv._errors import (
    NoValueError as NoValueError,
)
from pyrmconv._errors import (
    NullPointerError as NullPointerError,
)
from pyrmconv._errors import (
    PanicError as PanicError,
)
from pyrmconv._errors import (
    UnknownConvError as UnknownConvError,
)
from pyrmconv._functions import PUBLIC
from pyrmconv._functions import Complex as Complex
from pyrmconv._functions import Method as Method
from pyrmconv._functions import Mode as Mode
from pyrmconv._native import LibraryNotFoundError as LibraryNotFoundError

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
