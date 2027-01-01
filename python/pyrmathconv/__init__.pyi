# Copyright (c) 2026 Kevin J. Rice
import enum
from collections.abc import Sequence
from dataclasses import dataclass
from fractions import Fraction
from typing import Final, SupportsFloat, TypeAlias

from pyrmathconv._native import Detail
from pyrmathconv._transforms import ComplexUncertainty as ComplexUncertainty

RealNumber: TypeAlias = float | int | Fraction | SupportsFloat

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
    "Peak",
    "UnknownConvError",
    "__version__",
    "baseline_asls",
    "baseline_asls_f32",
    "baseline_asls_work_len",
    "baseline_asls_work_len_f32",
    "baseline_blank",
    "baseline_blank_f32",
    "baseline_blank_u",
    "baseline_blank_u_f32",
    "baseline_polynomial",
    "baseline_polynomial_f32",
    "baseline_two_ranges",
    "baseline_two_ranges_f32",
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
    "find_peaks",
    "find_peaks_f32",
    "find_peaks_work_len",
    "find_peaks_work_len_f32",
    "gaussian_filter_1d",
    "gaussian_filter_1d_f32",
    "gaussian_filter_1d_u",
    "gaussian_filter_1d_u_f32",
    "gaussian_filter_2d",
    "gaussian_filter_2d_f32",
    "gaussian_filter_3d",
    "gaussian_filter_3d_f32",
    "gaussian_kernel",
    "gaussian_kernel_f32",
    "gaussian_kernel_len",
    "gaussian_kernel_len_f32",
    "kaiser_filter_len",
    "kaiser_filter_len_f32",
    "kaiser_lowpass",
    "kaiser_lowpass_f32",
    "method_cost",
    "method_cost_f32",
    "noise_std",
    "noise_std_f32",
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
    "peak_area",
    "peak_area_baseline",
    "peak_area_baseline_f32",
    "peak_area_baseline_u",
    "peak_area_baseline_u_f32",
    "peak_area_f32",
    "peak_area_u",
    "peak_area_u_f32",
    "peak_resolution",
    "peak_resolution_f32",
    "peak_resolution_u",
    "peak_resolution_u_f32",
    "peak_snr",
    "peak_snr_f32",
    "peak_snr_u",
    "peak_snr_u_f32",
    "resample_fourier",
    "resample_fourier_f32",
    "resample_fourier_u",
    "resample_fourier_u_f32",
    "resample_poly",
    "resample_poly_f32",
    "resample_poly_kaiser",
    "resample_poly_kaiser_f32",
    "resample_poly_len",
    "resample_poly_len_f32",
    "resample_poly_u",
    "resample_poly_u_f32",
    "richardson_lucy",
    "richardson_lucy_f32",
    "savgol_coeffs",
    "savgol_coeffs_f32",
    "savgol_coeffs_work_len",
    "savgol_coeffs_work_len_f32",
    "savgol_filter",
    "savgol_filter_f32",
    "savgol_filter_u",
    "savgol_filter_u_f32",
    "savgol_filter_work_len",
    "savgol_filter_work_len_f32",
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
    "upfirdn",
    "upfirdn_f32",
    "upfirdn_len",
    "upfirdn_len_f32",
    "upfirdn_u",
    "upfirdn_u_f32",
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
def upfirdn_len(nx: int, nh: int, up: int, down: int) -> int: ...
def upfirdn_len_f32(nx: int, nh: int, up: int, down: int) -> int: ...
def upfirdn(x: Sequence[RealNumber], h: Sequence[RealNumber], up: int, down: int) -> list[float]: ...
def upfirdn_f32(x: Sequence[float], h: Sequence[float], up: int, down: int) -> list[float]: ...
def upfirdn_u(x: Sequence[float], h: Sequence[float], up: int, down: int, std_dev: float | Sequence[float]) -> tuple[list[float], list[float]]: ...
def upfirdn_u_f32(x: Sequence[float], h: Sequence[float], up: int, down: int, std_dev: float | Sequence[float]) -> tuple[list[float], list[float]]: ...
def resample_poly_len(nx: int, up: int, down: int) -> int: ...
def resample_poly_len_f32(nx: int, up: int, down: int) -> int: ...
def kaiser_filter_len(up: int, down: int, half_width: int) -> int: ...
def kaiser_filter_len_f32(up: int, down: int, half_width: int) -> int: ...
def kaiser_lowpass(up: int, down: int, half_width: int, beta: RealNumber) -> list[float]: ...
def kaiser_lowpass_f32(up: int, down: int, half_width: int, beta: float) -> list[float]: ...
def resample_poly(x: Sequence[RealNumber], up: int, down: int, h: Sequence[RealNumber]) -> list[float]: ...
def resample_poly_f32(x: Sequence[float], up: int, down: int, h: Sequence[float]) -> list[float]: ...
def resample_poly_u(x: Sequence[float], up: int, down: int, h: Sequence[float], std_dev: float | Sequence[float]) -> tuple[list[float], list[float]]: ...
def resample_poly_u_f32(x: Sequence[float], up: int, down: int, h: Sequence[float], std_dev: float | Sequence[float]) -> tuple[list[float], list[float]]: ...
def resample_poly_kaiser(x: Sequence[RealNumber], up: int, down: int, half_width: int, beta: RealNumber) -> tuple[list[float], list[float]]: ...
def resample_poly_kaiser_f32(x: Sequence[float], up: int, down: int, half_width: int, beta: float) -> tuple[list[float], list[float]]: ...
def resample_fourier(x: Sequence[RealNumber], nout: int) -> list[float]: ...
def resample_fourier_f32(x: Sequence[float], nout: int) -> list[float]: ...
def resample_fourier_u(x: Sequence[float], std_dev: float | Sequence[float], nout: int) -> tuple[list[float], list[float]]: ...
def resample_fourier_u_f32(x: Sequence[float], std_dev: float | Sequence[float], nout: int) -> tuple[list[float], list[float]]: ...
def savgol_coeffs_work_len(window: int, degree: int) -> int: ...
def savgol_coeffs_work_len_f32(window: int, degree: int) -> int: ...
def savgol_filter_work_len(window: int, degree: int) -> int: ...
def savgol_filter_work_len_f32(window: int, degree: int) -> int: ...
def savgol_coeffs(window: int, degree: int, deriv: int = 0, delta: RealNumber = 1.0) -> list[float]: ...
def savgol_coeffs_f32(window: int, degree: int, deriv: int = 0, delta: float = 1.0) -> list[float]: ...
def savgol_filter(x: Sequence[RealNumber], window: int, degree: int, deriv: int = 0, delta: RealNumber = 1.0, edge: str | int = "reflect", cval: RealNumber = 0.0) -> list[float]: ...
def savgol_filter_f32(x: Sequence[float], window: int, degree: int, deriv: int = 0, delta: float = 1.0, edge: str | int = "reflect", cval: float = 0.0) -> list[float]: ...
def savgol_filter_u(x: Sequence[float], window: int, degree: int, std_dev: float | Sequence[float], deriv: int = 0, delta: float = 1.0, edge: str | int = "reflect", cval: float = 0.0) -> tuple[list[float], list[float]]: ...
def savgol_filter_u_f32(x: Sequence[float], window: int, degree: int, std_dev: float | Sequence[float], deriv: int = 0, delta: float = 1.0, edge: str | int = "reflect", cval: float = 0.0) -> tuple[list[float], list[float]]: ...
def gaussian_kernel_len(sigma: RealNumber, truncate: RealNumber = 4.0) -> int: ...
def gaussian_kernel_len_f32(sigma: float, truncate: float = 4.0) -> int: ...
def gaussian_kernel(sigma: RealNumber, order: int = 0, truncate: RealNumber = 4.0) -> list[float]: ...
def gaussian_kernel_f32(sigma: float, order: int = 0, truncate: float = 4.0) -> list[float]: ...
def gaussian_filter_1d(x: Sequence[RealNumber], sigma: RealNumber, order: int = 0, truncate: RealNumber = 4.0, edge: str | int = "reflect", cval: RealNumber = 0.0) -> list[float]: ...
def gaussian_filter_1d_f32(x: Sequence[float], sigma: float, order: int = 0, truncate: float = 4.0, edge: str | int = "reflect", cval: float = 0.0) -> list[float]: ...
def gaussian_filter_1d_u(x: Sequence[float], sigma: float, std_dev: float | Sequence[float], order: int = 0, truncate: float = 4.0, edge: str | int = "reflect", cval: float = 0.0) -> tuple[list[float], list[float]]: ...
def gaussian_filter_1d_u_f32(x: Sequence[float], sigma: float, std_dev: float | Sequence[float], order: int = 0, truncate: float = 4.0, edge: str | int = "reflect", cval: float = 0.0) -> tuple[list[float], list[float]]: ...
def gaussian_filter_2d(x: Sequence[RealNumber], shape: Sequence[int], sigma: Sequence[RealNumber], order: Sequence[int] | None = None, truncate: RealNumber = 4.0, edge: str | int = "reflect", cval: RealNumber = 0.0) -> list[float]: ...
def gaussian_filter_2d_f32(x: Sequence[float], shape: Sequence[int], sigma: Sequence[float], order: Sequence[int] | None = None, truncate: float = 4.0, edge: str | int = "reflect", cval: float = 0.0) -> list[float]: ...
def gaussian_filter_3d(x: Sequence[RealNumber], shape: Sequence[int], sigma: Sequence[RealNumber], order: Sequence[int] | None = None, truncate: RealNumber = 4.0, edge: str | int = "reflect", cval: RealNumber = 0.0) -> list[float]: ...
def gaussian_filter_3d_f32(x: Sequence[float], shape: Sequence[int], sigma: Sequence[float], order: Sequence[int] | None = None, truncate: float = 4.0, edge: str | int = "reflect", cval: float = 0.0) -> list[float]: ...

@dataclass(frozen=True)
class Peak:
    index: int
    position: float
    height: float
    fit_height: float
    prominence: float
    left_base: int
    right_base: int
    width: float
    left_x: float
    right_x: float

def baseline_asls_work_len(n: int) -> int: ...
def baseline_asls_work_len_f32(n: int) -> int: ...
def find_peaks_work_len(n: int) -> int: ...
def find_peaks_work_len_f32(n: int) -> int: ...
def baseline_two_ranges(x: Sequence[RealNumber], y: Sequence[RealNumber], left: Sequence[RealNumber], right: Sequence[RealNumber]) -> tuple[list[float], list[float]]: ...
def baseline_two_ranges_f32(x: Sequence[float], y: Sequence[float], left: Sequence[float], right: Sequence[float]) -> tuple[list[float], list[float]]: ...
def baseline_polynomial(x: Sequence[RealNumber], y: Sequence[RealNumber], degree: int, clips: int = 0) -> tuple[list[float], list[float]]: ...
def baseline_polynomial_f32(x: Sequence[float], y: Sequence[float], degree: int, clips: int = 0) -> tuple[list[float], list[float]]: ...
def baseline_asls(y: Sequence[RealNumber], lam: RealNumber, p: RealNumber, max_iter: int = 20, tol: RealNumber = 1e-6) -> tuple[list[float], list[float], int]: ...
def baseline_asls_f32(y: Sequence[float], lam: float, p: float, max_iter: int = 20, tol: float = 1e-6) -> tuple[list[float], list[float], int]: ...
def baseline_blank(y: Sequence[RealNumber], blank: Sequence[RealNumber], scale: RealNumber = 1.0) -> tuple[list[float], list[float]]: ...
def baseline_blank_f32(y: Sequence[float], blank: Sequence[float], scale: float = 1.0) -> tuple[list[float], list[float]]: ...
def baseline_blank_u(y: Sequence[float], blank: Sequence[float], scale: float, std_y: Sequence[float], std_blank: Sequence[float]) -> tuple[list[float], list[float], list[float]]: ...
def baseline_blank_u_f32(y: Sequence[float], blank: Sequence[float], scale: float, std_y: Sequence[float], std_blank: Sequence[float]) -> tuple[list[float], list[float], list[float]]: ...
def find_peaks(x: Sequence[RealNumber], y: Sequence[RealNumber], min_height: RealNumber | None = None, min_prominence: RealNumber | None = None, min_distance: RealNumber | None = None, min_width: RealNumber | None = None, width_fraction: RealNumber = 0.5) -> list[Peak]: ...
def find_peaks_f32(x: Sequence[float], y: Sequence[float], min_height: float | None = None, min_prominence: float | None = None, min_distance: float | None = None, min_width: float | None = None, width_fraction: float = 0.5) -> list[Peak]: ...
def peak_area(x: Sequence[RealNumber], y: Sequence[RealNumber], lo: RealNumber, hi: RealNumber) -> float: ...
def peak_area_f32(x: Sequence[float], y: Sequence[float], lo: float, hi: float) -> float: ...
def peak_area_baseline(x: Sequence[RealNumber], y: Sequence[RealNumber], lo: RealNumber, hi: RealNumber) -> float: ...
def peak_area_baseline_f32(x: Sequence[float], y: Sequence[float], lo: float, hi: float) -> float: ...
def peak_area_u(x: Sequence[float], y: Sequence[float], std_y: Sequence[float], lo: float, hi: float) -> tuple[float, float]: ...
def peak_area_u_f32(x: Sequence[float], y: Sequence[float], std_y: Sequence[float], lo: float, hi: float) -> tuple[float, float]: ...
def peak_area_baseline_u(x: Sequence[float], y: Sequence[float], std_y: Sequence[float], lo: float, hi: float) -> tuple[float, float]: ...
def peak_area_baseline_u_f32(x: Sequence[float], y: Sequence[float], std_y: Sequence[float], lo: float, hi: float) -> tuple[float, float]: ...
def peak_resolution(a: Peak, b: Peak) -> float: ...
def peak_resolution_f32(a: Peak, b: Peak) -> float: ...
def peak_resolution_u(a: Peak, b: Peak, std_position: Sequence[float], std_width: Sequence[float]) -> tuple[float, float]: ...
def peak_resolution_u_f32(a: Peak, b: Peak, std_position: Sequence[float], std_width: Sequence[float]) -> tuple[float, float]: ...
def noise_std(y: Sequence[RealNumber]) -> float: ...
def noise_std_f32(y: Sequence[float]) -> float: ...
def peak_snr(peak: Peak, noise: RealNumber) -> float: ...
def peak_snr_f32(peak: Peak, noise: float) -> float: ...
def peak_snr_u(peak: Peak, noise: float, std_prominence: float, std_noise: float) -> tuple[float, float]: ...
def peak_snr_u_f32(peak: Peak, noise: float, std_prominence: float, std_noise: float) -> tuple[float, float]: ...
