# Copyright (c) 2026 Kevin J. Rice
import enum
from collections.abc import Sequence
from typing import Final, TypeAlias

from pyrmathconv._native import Detail
from pyrmathconv._transforms import ComplexUncertainty as ComplexUncertainty

StdDev: TypeAlias = float | Sequence[float] | dict[str, float | Sequence[float]]

__version__: Final[str]

__all__ = [
    "Complex",
    "ComplexUncertainty",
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
    "choose_method",
    "choose_method_f32",
    "circular_convolve",
    "circular_convolve_2d",
    "circular_convolve_2d_f32",
    "circular_convolve_3d",
    "circular_convolve_3d_f32",
    "circular_convolve_f32",
    "circular_convolve_u",
    "circular_convolve_u_f32",
    "circular_correlate",
    "circular_correlate_2d",
    "circular_correlate_2d_f32",
    "circular_correlate_f32",
    "circular_correlate_u",
    "circular_correlate_u_f32",
    "convolve",
    "convolve_3d",
    "convolve_3d_f32",
    "convolve_3d_u",
    "convolve_3d_u_f32",
    "convolve_auto",
    "convolve_auto_f32",
    "convolve_axis",
    "convolve_axis_f32",
    "convolve_batch",
    "convolve_batch_f32",
    "convolve_exact",
    "convolve_f32",
    "convolve_u",
    "convolve_u_f32",
    "correlate",
    "correlate_auto",
    "correlate_auto_f32",
    "correlate_axis",
    "correlate_axis_f32",
    "correlate_batch",
    "correlate_batch_f32",
    "correlate_f32",
    "correlate_u",
    "correlate_u_f32",
    "direct_fir",
    "direct_fir_f32",
    "exact_scratch_len",
    "fft_len",
    "fft_len_f32",
    "fft_scratch_len",
    "fft_scratch_len_f32",
    "fftconvolve",
    "fftconvolve_f32",
    "fftconvolve_u",
    "fftconvolve_u_f32",
    "fftcorrelate",
    "fftcorrelate_f32",
    "fftcorrelate_u",
    "fftcorrelate_u_f32",
    "method_cost",
    "method_cost_f32",
    "oa_block_len",
    "oa_block_len_f32",
    "oa_scratch_len",
    "oa_scratch_len_f32",
    "oaconvolve",
    "oaconvolve_f32",
    "oaconvolve_u",
    "oaconvolve_u_f32",
    "oacorrelate",
    "oacorrelate_f32",
    "oacorrelate_u",
    "oacorrelate_u_f32",
    "output_len",
    "output_len_3d",
    "output_len_3d_f32",
    "output_len_f32",
    "overlap_save",
    "overlap_save_f32",
    "richardson_lucy",
    "richardson_lucy_f32",
    "stream_scratch_len",
    "stream_scratch_len_f32",
    "tikhonov_gcv",
    "tikhonov_gcv_f32",
    "tikhonov_gcv_u",
    "tikhonov_gcv_u_f32",
    "tikhonov_lcurve",
    "tikhonov_lcurve_f32",
    "tikhonov_lcurve_u",
    "tikhonov_lcurve_u_f32",
    "u3_work_len",
    "u3_work_len_f32",
    "u_work_len",
    "u_work_len_f32",
    "wiener_deconvolve",
    "wiener_deconvolve_f32",
    "wiener_deconvolve_nsr",
    "wiener_deconvolve_nsr_f32",
    "wiener_deconvolve_nsr_u",
    "wiener_deconvolve_nsr_u_f32",
    "wiener_deconvolve_u",
    "wiener_deconvolve_u_f32",
    "wiener_scratch_len",
    "wiener_scratch_len_f32",
]

class Mode(enum.IntEnum):
    FULL = 0
    SAME = 1
    VALID = 2

class Method(enum.IntEnum):
    DIRECT = 0
    FFT = 1
    OVERLAP_ADD = 2

class Complex:
    re: float
    im: float
    def __init__(self, re: float, im: float) -> None: ...

class LibraryNotFoundError(OSError): ...

class ConvError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None
    def __init__(self, status: int, detail: Detail) -> None: ...

class InvalidInputError(ConvError, ValueError): ...
class NoValueError(ConvError, ArithmeticError): ...
class NullPointerError(ConvError, ValueError): ...
class PanicError(ConvError, RuntimeError): ...
class UnknownConvError(ConvError): ...

def output_len(nx: int, nk: int, mode: int) -> int: ...
def output_len_f32(nx: int, nk: int, mode: int) -> int: ...
def fft_len(nx: int, nk: int) -> int: ...
def fft_len_f32(nx: int, nk: int) -> int: ...
def fft_scratch_len(nx: int, nk: int) -> int: ...
def fft_scratch_len_f32(nx: int, nk: int) -> int: ...
def oa_block_len(nx: int, nk: int) -> int: ...
def oa_block_len_f32(nx: int, nk: int) -> int: ...
def oa_scratch_len(nx: int, nk: int) -> int: ...
def oa_scratch_len_f32(nx: int, nk: int) -> int: ...
def stream_scratch_len(nk: int, block: int) -> int: ...
def stream_scratch_len_f32(nk: int, block: int) -> int: ...
def wiener_scratch_len(ny: int) -> int: ...
def wiener_scratch_len_f32(ny: int) -> int: ...
def circular_convolve(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    out: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def circular_convolve_f32(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    out: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def circular_correlate(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    out: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def circular_correlate_f32(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    out: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def circular_convolve_2d(
    x: Sequence[float],
    rows: int,
    k: Sequence[float],
    k_rows: int,
    out: memoryview,
) -> int: ...
def circular_convolve_2d_f32(
    x: Sequence[float],
    rows: int,
    k: Sequence[float],
    k_rows: int,
    out: memoryview,
) -> int: ...
def circular_correlate_2d(
    x: Sequence[float],
    rows: int,
    k: Sequence[float],
    k_rows: int,
    out: memoryview,
) -> int: ...
def circular_correlate_2d_f32(
    x: Sequence[float],
    rows: int,
    k: Sequence[float],
    k_rows: int,
    out: memoryview,
) -> int: ...
def convolve(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    mode: int,
    out: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def convolve_f32(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    mode: int,
    out: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def correlate(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    mode: int,
    out: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def correlate_f32(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    mode: int,
    out: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def fftconvolve(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    mode: int,
    out: memoryview,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def fftconvolve_f32(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    mode: int,
    out: memoryview,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def fftcorrelate(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    mode: int,
    out: memoryview,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def fftcorrelate_f32(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    mode: int,
    out: memoryview,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def method_cost(
    method: int,
    nx: int,
    nk: int,
    complex: bool,
) -> int: ...
def method_cost_f32(
    method: int,
    nx: int,
    nk: int,
    complex: bool,
) -> int: ...
def choose_method(
    nx: int,
    nk: int,
    complex: bool,
    finite: bool,
) -> int: ...
def choose_method_f32(
    nx: int,
    nk: int,
    complex: bool,
    finite: bool,
) -> int: ...
def oaconvolve(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    mode: int,
    out: memoryview,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def oaconvolve_f32(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    mode: int,
    out: memoryview,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def oacorrelate(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    mode: int,
    out: memoryview,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def oacorrelate_f32(
    x: Sequence[float | complex | Complex],
    k: Sequence[float | complex | Complex],
    mode: int,
    out: memoryview,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def convolve_auto(
    x: Sequence[float],
    k: Sequence[float],
    mode: int,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def convolve_auto_f32(
    x: Sequence[float],
    k: Sequence[float],
    mode: int,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def correlate_auto(
    x: Sequence[float],
    k: Sequence[float],
    mode: int,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def correlate_auto_f32(
    x: Sequence[float],
    k: Sequence[float],
    mode: int,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def convolve_batch(
    x: Sequence[float],
    lens: Sequence[int],
    k: Sequence[float],
    mode: int,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def convolve_batch_f32(
    x: Sequence[float],
    lens: Sequence[int],
    k: Sequence[float],
    mode: int,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def correlate_batch(
    x: Sequence[float],
    lens: Sequence[int],
    k: Sequence[float],
    mode: int,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def correlate_batch_f32(
    x: Sequence[float],
    lens: Sequence[int],
    k: Sequence[float],
    mode: int,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def convolve_axis(
    x: Sequence[float],
    shape: Sequence[int],
    axis: int,
    k: Sequence[float],
    mode: int,
    out: memoryview,
    scratch: memoryview,
    lane: memoryview,
) -> int: ...
def convolve_axis_f32(
    x: Sequence[float],
    shape: Sequence[int],
    axis: int,
    k: Sequence[float],
    mode: int,
    out: memoryview,
    scratch: memoryview,
    lane: memoryview,
) -> int: ...
def correlate_axis(
    x: Sequence[float],
    shape: Sequence[int],
    axis: int,
    k: Sequence[float],
    mode: int,
    out: memoryview,
    scratch: memoryview,
    lane: memoryview,
) -> int: ...
def correlate_axis_f32(
    x: Sequence[float],
    shape: Sequence[int],
    axis: int,
    k: Sequence[float],
    mode: int,
    out: memoryview,
    scratch: memoryview,
    lane: memoryview,
) -> int: ...
def overlap_save(
    x: Sequence[float],
    k: Sequence[float],
    block: int,
    out: memoryview,
    scratch: memoryview,
    history: memoryview,
) -> int: ...
def overlap_save_f32(
    x: Sequence[float],
    k: Sequence[float],
    block: int,
    out: memoryview,
    scratch: memoryview,
    history: memoryview,
) -> int: ...
def direct_fir(
    x: Sequence[float],
    k: Sequence[float],
    out: memoryview,
    history: memoryview,
) -> int: ...
def direct_fir_f32(
    x: Sequence[float],
    k: Sequence[float],
    out: memoryview,
    history: memoryview,
) -> int: ...
def wiener_deconvolve(
    y: Sequence[float],
    k: Sequence[float],
    snr: float,
    out: memoryview,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def wiener_deconvolve_f32(
    y: Sequence[float],
    k: Sequence[float],
    snr: float,
    out: memoryview,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def wiener_deconvolve_nsr(
    y: Sequence[float],
    k: Sequence[float],
    nsr: Sequence[float],
    out: memoryview,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def wiener_deconvolve_nsr_f32(
    y: Sequence[float],
    k: Sequence[float],
    nsr: Sequence[float],
    out: memoryview,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def tikhonov_gcv(
    y: Sequence[float],
    k: Sequence[float],
    lambda_: float,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> float | tuple[float, float | list[float]]: ...
def tikhonov_gcv_f32(
    y: Sequence[float],
    k: Sequence[float],
    lambda_: float,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> float | tuple[float, float | list[float]]: ...
def richardson_lucy(
    y: Sequence[float],
    k: Sequence[float],
    iterations: int,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def richardson_lucy_f32(
    y: Sequence[float],
    k: Sequence[float],
    iterations: int,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def u_work_len(nx: int, nk: int, mode: int) -> int: ...
def u_work_len_f32(nx: int, nk: int, mode: int) -> int: ...
def output_len_3d(shape: Sequence[int], k_shape: Sequence[int], mode: int) -> int: ...
def output_len_3d_f32(
    shape: Sequence[int], k_shape: Sequence[int], mode: int
) -> int: ...
def u3_work_len(shape: Sequence[int], k_shape: Sequence[int], mode: int) -> int: ...
def u3_work_len_f32(shape: Sequence[int], k_shape: Sequence[int], mode: int) -> int: ...
def circular_convolve_3d(
    x: Sequence[float],
    shape: Sequence[int],
    k: Sequence[float],
    k_shape: Sequence[int],
    out: memoryview,
) -> int: ...
def circular_convolve_3d_f32(
    x: Sequence[float],
    shape: Sequence[int],
    k: Sequence[float],
    k_shape: Sequence[int],
    out: memoryview,
) -> int: ...
def convolve_u(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    mode: int,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
) -> int: ...
def convolve_u_f32(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    mode: int,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
) -> int: ...
def correlate_u(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    mode: int,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
) -> int: ...
def correlate_u_f32(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    mode: int,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
) -> int: ...
def fftconvolve_u(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    mode: int,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def fftconvolve_u_f32(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    mode: int,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def fftcorrelate_u(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    mode: int,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def fftcorrelate_u_f32(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    mode: int,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def oaconvolve_u(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    mode: int,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def oaconvolve_u_f32(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    mode: int,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def oacorrelate_u(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    mode: int,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def oacorrelate_u_f32(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    mode: int,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def circular_convolve_u(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
) -> int: ...
def circular_convolve_u_f32(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
) -> int: ...
def circular_correlate_u(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
) -> int: ...
def circular_correlate_u_f32(
    x: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    std_dev_k: StdDev,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
) -> int: ...
def convolve_3d_u(
    x: Sequence[float],
    shape: Sequence[int],
    k: Sequence[float],
    k_shape: Sequence[int],
    std_dev: StdDev,
    std_dev_k: StdDev,
    mode: int,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
) -> int: ...
def convolve_3d_u_f32(
    x: Sequence[float],
    shape: Sequence[int],
    k: Sequence[float],
    k_shape: Sequence[int],
    std_dev: StdDev,
    std_dev_k: StdDev,
    mode: int,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
) -> int: ...
def wiener_deconvolve_u(
    y: Sequence[float],
    k: Sequence[float],
    snr: float,
    std_dev: StdDev,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def wiener_deconvolve_u_f32(
    y: Sequence[float],
    k: Sequence[float],
    snr: float,
    std_dev: StdDev,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def wiener_deconvolve_nsr_u(
    y: Sequence[float],
    k: Sequence[float],
    nsr: Sequence[float],
    std_dev: StdDev,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def wiener_deconvolve_nsr_u_f32(
    y: Sequence[float],
    k: Sequence[float],
    nsr: Sequence[float],
    std_dev: StdDev,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
    scratch: memoryview,
) -> int: ...
def tikhonov_lcurve_u(
    y: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
    scratch: memoryview,
) -> float: ...
def tikhonov_lcurve_u_f32(
    y: Sequence[float],
    k: Sequence[float],
    std_dev: StdDev,
    out_std: memoryview,
    work: memoryview,
    out: memoryview,
    scratch: memoryview,
) -> float: ...
def exact_scratch_len(nx: int, nk: int) -> int: ...
def convolve_exact(x: Sequence[int], k: Sequence[int]) -> list[int]: ...
def tikhonov_gcv_u(
    y: Sequence[float],
    k: Sequence[float],
    lambda_: float,
    std_dev: StdDev,
    work: memoryview,
    scratch: memoryview,
) -> tuple[float, float]: ...
def tikhonov_gcv_u_f32(
    y: Sequence[float],
    k: Sequence[float],
    lambda_: float,
    std_dev: StdDev,
    work: memoryview,
    scratch: memoryview,
) -> tuple[float, float]: ...
def convolve_3d(
    x: Sequence[float | complex | Complex],
    shape: Sequence[int],
    k: Sequence[float | complex | Complex],
    k_shape: Sequence[int],
    mode: int,
    out: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def convolve_3d_f32(
    x: Sequence[float | complex | Complex],
    shape: Sequence[int],
    k: Sequence[float | complex | Complex],
    k_shape: Sequence[int],
    mode: int,
    out: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> int | tuple[int, list[float] | ComplexUncertainty]: ...
def tikhonov_lcurve(
    y: Sequence[float],
    k: Sequence[float],
    out: memoryview,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> float | tuple[float, list[float]]: ...
def tikhonov_lcurve_f32(
    y: Sequence[float],
    k: Sequence[float],
    out: memoryview,
    scratch: memoryview,
    *,
    std_dev: StdDev | None = None,
    std_dev_k: StdDev | None = None,
) -> float | tuple[float, list[float]]: ...
