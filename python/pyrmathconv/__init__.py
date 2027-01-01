# Copyright (c) 2026 Kevin J. Rice
"""Bindings over the ricemath-conv library: the pyo3 module when present, else ctypes."""

from __future__ import annotations

import importlib

from pyrmathconv import _native
from pyrmathconv._baseline import BASELINE
from pyrmathconv._baseline import Peak as Peak
from pyrmathconv._errors import (
    ConvError as ConvError,
)
from pyrmathconv._errors import (
    InvalidInputError as InvalidInputError,
)
from pyrmathconv._errors import (
    NoValueError as NoValueError,
)
from pyrmathconv._errors import (
    NullPointerError as NullPointerError,
)
from pyrmathconv._errors import (
    PanicError as PanicError,
)
from pyrmathconv._errors import (
    UnknownConvError as UnknownConvError,
)
from pyrmathconv._functions import PUBLIC
from pyrmathconv._functions import Complex as Complex
from pyrmathconv._functions import Method as Method
from pyrmathconv._functions import Mode as Mode
from pyrmathconv._native import LibraryNotFoundError as LibraryNotFoundError
from pyrmathconv._signal import SIGNAL

try:
    # Imported by name at run time: the compiled module has no source for static checkers.
    _native_pyo3 = importlib.import_module("pyrmathconv._native_pyo3")
except ImportError:
    _native_pyo3 = None
if _native_pyo3 is None:
    globals().update(PUBLIC)
else:
    # The same names from the pyo3 module, with its exception classes, which it raises.
    globals().update(
        {name: getattr(_native_pyo3, name, fn) for name, fn in PUBLIC.items()}
    )
    for _name in (
        "ConvError",
        "InvalidInputError",
        "NoValueError",
        "NullPointerError",
        "PanicError",
        "UnknownConvError",
    ):
        globals()[_name] = getattr(_native_pyo3, _name)
from pyrmathconv._transforms import install as _install
from pyrmathconv._transforms import translate as _translate

_extended = {name: globals()[name] for name in PUBLIC}
_install(_extended, PUBLIC)
if _native_pyo3 is not None:
    _extended = {
        name: fn if isinstance(fn, type) else _translate(fn, _native_pyo3)
        for name, fn in _extended.items()
    }
globals().update(_extended)
if _native_pyo3 is not None:
    for _name, _function in _extended.items():
        setattr(_native_pyo3, _name, _function)
# Resampling and smoothing use the C library through ctypes in both builds.
globals().update(
    SIGNAL
    if _native_pyo3 is None
    else {name: _translate(fn, _native_pyo3) for name, fn in SIGNAL.items()}
)
globals().update(
    BASELINE
    if _native_pyo3 is None
    else {name: _translate(fn, _native_pyo3) for name, fn in BASELINE.items()}
)
__version__ = (_native.load().rm_conv_version() or b"").decode()
# The functions are bound at run time; __init__.pyi declares them and the literal __all__.
globals()["__all__"] = [
    *_extended,
    *SIGNAL,
    *BASELINE,
    "Peak",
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

from pyrmathconv._number_forms import install as _install_number_forms

_install_number_forms(globals())
