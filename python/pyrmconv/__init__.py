# Copyright (c) 2026 Kevin J. Rice
"""Bindings over the ricemath-conv library: the pyo3 module when present, else ctypes."""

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

try:
    from pyrmconv import _native_pyo3
except ImportError:
    _native_pyo3 = None
if _native_pyo3 is None:
    globals().update(PUBLIC)
else:
    # The same names from the pyo3 module, with its exception classes, which it raises.
    globals().update({name: getattr(_native_pyo3, name) for name in PUBLIC})
    for _name in (
        "ConvError",
        "InvalidInputError",
        "NoValueError",
        "NullPointerError",
        "PanicError",
        "UnknownConvError",
    ):
        globals()[_name] = getattr(_native_pyo3, _name)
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
