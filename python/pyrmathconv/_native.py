# Copyright (c) 2026 Kevin J. Rice
"""Load the C library and mirror its structs, with one table of every C prototype."""

from __future__ import annotations

import ctypes
import functools
import importlib.util
import os
import sys
from pathlib import Path

ENV_VAR = "RICEMATH_CONV_LIB"
ROOT = Path(__file__).resolve().parents[2]

# Kind letters, one per Python-visible argument, in the C export order of capi/src/lib.rs.
#   v input samples (pointer, length)    b output samples (pointer, length)
#   c complex scratch (pointer, length)  u size_t array (pointer, length)
#   n size_t   i int32   f sample scalar
#   r size_t result   q int32 result   g sample result
# The detail pointer is always last and is not listed.
PROTOTYPES: dict[str, str] = {
    "fft_len": "nnr",
    "fft_scratch_len": "nnr",
    "oa_block_len": "nnr",
    "oa_scratch_len": "nnr",
    "stream_scratch_len": "nnr",
    "wiener_scratch_len": "nr",
    "circular_convolve": "vvbr",
    "circular_correlate": "vvbr",
    "circular_convolve_2d": "vnvnbr",
    "circular_correlate_2d": "vnvnbr",
    "convolve": "vvibr",
    "correlate": "vvibr",
    "fftconvolve": "vvicbr",
    "fftcorrelate": "vvicbr",
    "output_len": "nnir",
    "method_cost": "innir",
    "choose_method": "nniiq",
    "oaconvolve": "vvicbr",
    "oacorrelate": "vvicbr",
    "convolve_auto": "vvicbr",
    "correlate_auto": "vvicbr",
    "convolve_batch": "vuvicbr",
    "correlate_batch": "vuvicbr",
    "convolve_axis": "vunvicbbr",
    "correlate_axis": "vunvicbbr",
    "overlap_save": "vvncbbr",
    "direct_fir": "vvbbr",
    "wiener_deconvolve": "vvfcbr",
    "wiener_deconvolve_nsr": "vvvcbr",
    "tikhonov_gcv": "vvfcg",
    "richardson_lucy": "vvnbbr",
    "u_work_len": "nnir",
    "output_len_3d": "ssir",
    "u3_work_len": "ssir",
    "convolve_3d": "vsvsibr",
    "circular_convolve_3d": "vsvsbr",
    "tikhonov_lcurve": "vvcbg",
    "convolve_u": "vvvvibbbr",
    "correlate_u": "vvvvibbbr",
    "fftconvolve_u": "vvvvibbcbr",
    "fftcorrelate_u": "vvvvibbcbr",
    "oaconvolve_u": "vvvvibbcbr",
    "oacorrelate_u": "vvvvibbcbr",
    "circular_convolve_u": "vvvvbbbr",
    "circular_correlate_u": "vvvvbbbr",
    "wiener_deconvolve_u": "vvfvbbcbr",
    "wiener_deconvolve_nsr_u": "vvvvbbcbr",
    "tikhonov_lcurve_u": "vvvbbcbg",
    "convolve_3d_u": "vsvsvvibbbr",
}
# The fixed functions: name, argument types, result type (no detail argument).
FIXED = {
    "rm_conv_error_kind": ([ctypes.c_int32], ctypes.c_int32),
    "rm_conv_error_kind_name": ([ctypes.c_int32], ctypes.c_char_p),
    "rm_conv_version": ([], ctypes.c_char_p),
}


class LibraryNotFoundError(OSError):
    """The C library file is missing."""


class Detail(ctypes.Structure):
    """Mirror of `RmConvErrorDetail`."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


class Complex64(ctypes.Structure):
    """Mirror of `RmConvComplex`."""

    _fields_ = (("re", ctypes.c_double), ("im", ctypes.c_double))


class Complex32(ctypes.Structure):
    """Mirror of `RmConvComplex_f32`."""

    _fields_ = (("re", ctypes.c_float), ("im", ctypes.c_float))


def sample_types(*, single: bool) -> tuple[type, type]:
    """Return the sample type and the complex type of one precision."""
    return (ctypes.c_float, Complex32) if single else (ctypes.c_double, Complex64)


def argtypes(kinds: str, *, single: bool) -> list[type]:
    """Return the C argument types of a kind string, detail pointer last."""
    sample, cplx = sample_types(single=single)
    size = ctypes.c_size_t
    by_kind: dict[str, list[type]] = {
        "v": [ctypes.POINTER(sample), size],
        "b": [ctypes.POINTER(sample), size],
        "c": [ctypes.POINTER(cplx), size],
        "u": [ctypes.POINTER(size), size],
        "n": [size],
        "s": [ctypes.POINTER(size)],
        "i": [ctypes.c_int32],
        "f": [sample],
        "r": [ctypes.POINTER(size)],
        "q": [ctypes.POINTER(ctypes.c_int32)],
        "g": [ctypes.POINTER(sample)],
    }
    out = [t for k in kinds for t in by_kind[k]]
    out.append(ctypes.POINTER(Detail))
    return out


def library_path() -> Path:
    """Return the path of the library, or raise `LibraryNotFoundError`."""
    if sys.platform == "darwin":
        name = "libricemath_conv_capi.dylib"
    elif sys.platform == "win32":
        name = "ricemath_conv_capi.dll"
    else:
        name = "libricemath_conv_capi.so"
    bundled = Path(__file__).resolve().parent / "_lib" / name
    default = ROOT / "target" / "release" / name
    given = os.environ.get(ENV_VAR)
    module = _module_file()
    if given:
        path = Path(given)
    elif bundled.is_file():
        path = bundled
    elif default.is_file() or module is None:
        path = default
    else:
        path = module
    if not path.is_file():
        msg = (
            f"library not found: {ENV_VAR}={given!r}, {bundled}, {default} "
            f"or the pyo3 module file {module}"
        )
        raise LibraryNotFoundError(msg)
    return path


def _module_file() -> Path | None:
    """Return the file of the pyo3 module, found without an import; it holds the C functions."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    if spec is None or spec.origin is None:
        return None
    return Path(spec.origin)


@functools.cache
def load() -> ctypes.CDLL:
    """Load the library once and set the prototype of every function."""
    lib = ctypes.CDLL(str(library_path()))
    for base, kinds in PROTOTYPES.items():
        for single in (False, True):
            fn = getattr(lib, f"rm_conv_{base}" + ("_f32" if single else ""))
            fn.argtypes = argtypes(kinds, single=single)
            fn.restype = ctypes.c_int32
    for name, (args, result) in FIXED.items():
        fn = getattr(lib, name)
        fn.argtypes = args
        fn.restype = result
    return lib
