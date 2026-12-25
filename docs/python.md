# Python package

## Install

Install the package from PyPI:

```sh
pip install pyrmathconv
```

- Python: CPython 3.11 and later (`requires-python = ">=3.11"`, one abi3 wheel for each platform).
- Wheels: Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64).
- A wheel has no runtime dependency.

Build from source (Rust and maturin are necessary):

1. `cargo build --release -p ricemath-conv-capi`, then copy `target/release/libricemath_conv_capi.so`
   (or the `.dylib` or `.dll`) to `python/pyrmathconv/_lib/`.
2. `cd python && maturin build --release --locked -o ../target/wheels`.
3. `pip install target/wheels/pyrmathconv-*.whl`.

## Wheel: the compiled pyo3 module

The wheel is built with maturin (`python/pyproject.toml`: bindings `pyo3`, module name
`pyrmathconv._native_pyo3`). It is an abi3 wheel (tag `cp311-abi3`): one wheel per platform serves
CPython 3.11 and later. The wheel uses the compiled module `pyrmathconv._native_pyo3`: after
`import pyrmathconv`, legacy calls use that module. Transform adapters add uncertainty options over the C ABI. The wheel also
holds the ctypes layer (`pyrmathconv/_native.py`, `pyrmathconv/_functions.py`) with the C library in
`pyrmathconv/_lib/`, and the stubs `__init__.pyi` and `_native_pyo3.pyi`. Without the compiled module (a
source checkout on `PYTHONPATH`), `import pyrmathconv` uses the ctypes layer, with the same names,
parameters and error classes.

The steps of "Build from source" in the Install section make the wheel. The `.github/workflows/wheels.yml` workflow does these steps with maturin-action for Linux (x86_64,
aarch64), macOS (x86_64, arm64) and Windows (AMD64). It has no publish step and uses no secret.

### Call overhead: ctypes vs pyo3

The pyo3 module calls the Rust library directly. The ctypes layer converts each argument through
ctypes, makes a C `detail` struct and calls the C library. On one x86_64 Linux box (CPython 3.14,
best of 5 runs of 50,000 calls) a call took:

| Call | ctypes | pyo3 |
|---|---|---|
| `output_len(8, 3, 0)` | 12.5 us | 0.9 us |
| `convolve(x, k, 0, out)`, 8 and 3 samples | 25.8 us | 3.5 us |

For long signals the work of the convolution is larger than either overhead. The results are the same
bits: the fixture replay (`python/tests/test_replay.py`) passes through both layers.

## Why ctypes

The ctypes layer uses only the Python standard library. It loads the C library of `capi/` with
`ctypes`. One table of the C prototypes in `python/pyrmathconv/_native.py` gives every function, so the
Python names follow the C names without the prefix `rm_conv_`.

## Setup

1. Build the C library: `cargo build --release -p ricemath-conv-capi`. This makes
   `target/release/libricemath_conv_capi.so` (or the `.dylib` or `.dll` of your platform).
2. Put the package on the path: `PYTHONPATH=python`.
3. If the library is not in `target/release`, set `RICEMATH_CONV_LIB` to the full path of the library.
   If the library is not found, the import fails with `LibraryNotFoundError`.

## API

See [Python transforms and uncertainty](pages/python.md) for exact and 3-D convolution, optional
standard uncertainties, complex covariance, allocation helpers and an executable example.

Each public function has a `_f32` form for `float` buffers. Input samples are sequences of numbers.
Output and scratch buffers are writable buffers of the same sample type (`array.array("d")` for f64,
`array.array("f")` for f32). A sample function returns the number of values it wrote. A length
function returns the length. Failed calls raise an error class.

| Python function | C function | Result |
| --- | --- | --- |
| `output_len`, `output_len_f32` | `rm_conv_output_len`, `rm_conv_output_len_f32` | `int` |
| `fft_len`, `fft_len_f32` | `rm_conv_fft_len`, `rm_conv_fft_len_f32` | `int` |
| `fft_scratch_len`, `fft_scratch_len_f32` | `rm_conv_fft_scratch_len`, `rm_conv_fft_scratch_len_f32` | `int` |
| `oa_block_len`, `oa_block_len_f32` | `rm_conv_oa_block_len`, `rm_conv_oa_block_len_f32` | `int` |
| `oa_scratch_len`, `oa_scratch_len_f32` | `rm_conv_oa_scratch_len`, `rm_conv_oa_scratch_len_f32` | `int` |
| `stream_scratch_len`, `stream_scratch_len_f32` | `rm_conv_stream_scratch_len`, `rm_conv_stream_scratch_len_f32` | `int` |
| `wiener_scratch_len`, `wiener_scratch_len_f32` | `rm_conv_wiener_scratch_len`, `rm_conv_wiener_scratch_len_f32` | `int` |
| `method_cost`, `method_cost_f32` | `rm_conv_method_cost`, `rm_conv_method_cost_f32` | `int` (the cost) |
| `choose_method`, `choose_method_f32` | `rm_conv_choose_method`, `rm_conv_choose_method_f32` | `int` (method code) |
| `circular_convolve`, `circular_convolve_f32` | `rm_conv_circular_convolve`, `rm_conv_circular_convolve_f32` | count written |
| `circular_correlate`, `circular_correlate_f32` | `rm_conv_circular_correlate`, `rm_conv_circular_correlate_f32` | count written |
| `circular_convolve_2d`, `circular_convolve_2d_f32` | `rm_conv_circular_convolve_2d`, `rm_conv_circular_convolve_2d_f32` | count written |
| `circular_correlate_2d`, `circular_correlate_2d_f32` | `rm_conv_circular_correlate_2d`, `rm_conv_circular_correlate_2d_f32` | count written |
| `convolve`, `convolve_f32` | `rm_conv_convolve`, `rm_conv_convolve_f32` | count written |
| `correlate`, `correlate_f32` | `rm_conv_correlate`, `rm_conv_correlate_f32` | count written |
| `fftconvolve`, `fftconvolve_f32` | `rm_conv_fftconvolve`, `rm_conv_fftconvolve_f32` | count written |
| `fftcorrelate`, `fftcorrelate_f32` | `rm_conv_fftcorrelate`, `rm_conv_fftcorrelate_f32` | count written |
| `oaconvolve`, `oaconvolve_f32` | `rm_conv_oaconvolve`, `rm_conv_oaconvolve_f32` | count written |
| `oacorrelate`, `oacorrelate_f32` | `rm_conv_oacorrelate`, `rm_conv_oacorrelate_f32` | count written |
| `convolve_auto`, `convolve_auto_f32` | `rm_conv_convolve_auto`, `rm_conv_convolve_auto_f32` | count written |
| `correlate_auto`, `correlate_auto_f32` | `rm_conv_correlate_auto`, `rm_conv_correlate_auto_f32` | count written |
| `convolve_batch`, `convolve_batch_f32` | `rm_conv_convolve_batch`, `rm_conv_convolve_batch_f32` | count written |
| `correlate_batch`, `correlate_batch_f32` | `rm_conv_correlate_batch`, `rm_conv_correlate_batch_f32` | count written |
| `convolve_axis`, `convolve_axis_f32` | `rm_conv_convolve_axis`, `rm_conv_convolve_axis_f32` | count written |
| `correlate_axis`, `correlate_axis_f32` | `rm_conv_correlate_axis`, `rm_conv_correlate_axis_f32` | count written |
| `overlap_save`, `overlap_save_f32` | `rm_conv_overlap_save`, `rm_conv_overlap_save_f32` | count written |
| `direct_fir`, `direct_fir_f32` | `rm_conv_direct_fir`, `rm_conv_direct_fir_f32` | count written |
| `wiener_deconvolve`, `wiener_deconvolve_f32` | `rm_conv_wiener_deconvolve`, `rm_conv_wiener_deconvolve_f32` | count written |
| `wiener_deconvolve_nsr`, `wiener_deconvolve_nsr_f32` | `rm_conv_wiener_deconvolve_nsr`, `rm_conv_wiener_deconvolve_nsr_f32` | count written |
| `tikhonov_gcv`, `tikhonov_gcv_f32` | `rm_conv_tikhonov_gcv`, `rm_conv_tikhonov_gcv_f32` | count written |
| `richardson_lucy`, `richardson_lucy_f32` | `rm_conv_richardson_lucy`, `rm_conv_richardson_lucy_f32` | count written |
| `upfirdn_len`, `upfirdn_len_f32` | `rm_conv_upfirdn_len`, `rm_conv_upfirdn_len_f32` | count |
| `upfirdn`, `upfirdn_f32` | `rm_conv_upfirdn`, `rm_conv_upfirdn_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `upfirdn_u`, `upfirdn_u_f32` | `rm_conv_upfirdn_u`, `rm_conv_upfirdn_u_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `resample_poly_len`, `resample_poly_len_f32` | `rm_conv_resample_poly_len`, `rm_conv_resample_poly_len_f32` | count |
| `kaiser_filter_len`, `kaiser_filter_len_f32` | `rm_conv_kaiser_filter_len`, `rm_conv_kaiser_filter_len_f32` | count |
| `kaiser_lowpass`, `kaiser_lowpass_f32` | `rm_conv_kaiser_lowpass`, `rm_conv_kaiser_lowpass_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `resample_poly`, `resample_poly_f32` | `rm_conv_resample_poly`, `rm_conv_resample_poly_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `resample_poly_u`, `resample_poly_u_f32` | `rm_conv_resample_poly_u`, `rm_conv_resample_poly_u_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `resample_poly_kaiser`, `resample_poly_kaiser_f32` | `rm_conv_resample_poly_kaiser`, `rm_conv_resample_poly_kaiser_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `resample_fourier`, `resample_fourier_f32` | `rm_conv_resample_fourier`, `rm_conv_resample_fourier_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `resample_fourier_u`, `resample_fourier_u_f32` | `rm_conv_resample_fourier_u`, `rm_conv_resample_fourier_u_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `savgol_coeffs_work_len`, `savgol_coeffs_work_len_f32` | `rm_conv_savgol_coeffs_work_len`, `rm_conv_savgol_coeffs_work_len_f32` | count |
| `savgol_filter_work_len`, `savgol_filter_work_len_f32` | `rm_conv_savgol_filter_work_len`, `rm_conv_savgol_filter_work_len_f32` | count |
| `savgol_coeffs`, `savgol_coeffs_f32` | `rm_conv_savgol_coeffs`, `rm_conv_savgol_coeffs_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `savgol_filter`, `savgol_filter_f32` | `rm_conv_savgol_filter`, `rm_conv_savgol_filter_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `savgol_filter_u`, `savgol_filter_u_f32` | `rm_conv_savgol_filter_u`, `rm_conv_savgol_filter_u_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `gaussian_kernel_len`, `gaussian_kernel_len_f32` | `rm_conv_gaussian_kernel_len`, `rm_conv_gaussian_kernel_len_f32` | count |
| `gaussian_kernel`, `gaussian_kernel_f32` | `rm_conv_gaussian_kernel`, `rm_conv_gaussian_kernel_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `gaussian_filter_1d`, `gaussian_filter_1d_f32` | `rm_conv_gaussian_filter_1d`, `rm_conv_gaussian_filter_1d_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `gaussian_filter_1d_u`, `gaussian_filter_1d_u_f32` | `rm_conv_gaussian_filter_1d_u`, `rm_conv_gaussian_filter_1d_u_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `gaussian_filter_2d`, `gaussian_filter_2d_f32` | `rm_conv_gaussian_filter_2d`, `rm_conv_gaussian_filter_2d_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `gaussian_filter_3d`, `gaussian_filter_3d_f32` | `rm_conv_gaussian_filter_3d`, `rm_conv_gaussian_filter_3d_f32` | list of samples (a pair of lists for the `_u` forms and `resample_poly_kaiser`) |
| `baseline_asls_work_len`, `baseline_asls_work_len_f32` | `rm_conv_baseline_asls_work_len`, `rm_conv_baseline_asls_work_len_f32` | number, or tuple |
| `find_peaks_work_len`, `find_peaks_work_len_f32` | `rm_conv_find_peaks_work_len`, `rm_conv_find_peaks_work_len_f32` | number, or tuple |
| `baseline_two_ranges`, `baseline_two_ranges_f32` | `rm_conv_baseline_two_ranges`, `rm_conv_baseline_two_ranges_f32` | number, or tuple |
| `baseline_polynomial`, `baseline_polynomial_f32` | `rm_conv_baseline_polynomial`, `rm_conv_baseline_polynomial_f32` | number, or tuple |
| `baseline_asls`, `baseline_asls_f32` | `rm_conv_baseline_asls`, `rm_conv_baseline_asls_f32` | number, or tuple |
| `baseline_blank`, `baseline_blank_f32` | `rm_conv_baseline_blank`, `rm_conv_baseline_blank_f32` | number, or tuple |
| `baseline_blank_u`, `baseline_blank_u_f32` | `rm_conv_baseline_blank_u`, `rm_conv_baseline_blank_u_f32` | number, or tuple |
| `find_peaks`, `find_peaks_f32` | `rm_conv_find_peaks`, `rm_conv_find_peaks_f32` | `list[Peak]` |
| `peak_area`, `peak_area_f32` | `rm_conv_peak_area`, `rm_conv_peak_area_f32` | number, or tuple |
| `peak_area_baseline`, `peak_area_baseline_f32` | `rm_conv_peak_area_baseline`, `rm_conv_peak_area_baseline_f32` | number, or tuple |
| `peak_area_u`, `peak_area_u_f32` | `rm_conv_peak_area_u`, `rm_conv_peak_area_u_f32` | number, or tuple |
| `peak_area_baseline_u`, `peak_area_baseline_u_f32` | `rm_conv_peak_area_baseline_u`, `rm_conv_peak_area_baseline_u_f32` | number, or tuple |
| `peak_resolution`, `peak_resolution_f32` | `rm_conv_peak_resolution`, `rm_conv_peak_resolution_f32` | number, or tuple |
| `peak_resolution_u`, `peak_resolution_u_f32` | `rm_conv_peak_resolution_u`, `rm_conv_peak_resolution_u_f32` | number, or tuple |
| `noise_std`, `noise_std_f32` | `rm_conv_noise_std`, `rm_conv_noise_std_f32` | number, or tuple |
| `peak_snr`, `peak_snr_f32` | `rm_conv_peak_snr`, `rm_conv_peak_snr_f32` | number, or tuple |
| `peak_snr_u`, `peak_snr_u_f32` | `rm_conv_peak_snr_u`, `rm_conv_peak_snr_u_f32` | number, or tuple |

Other public names:

| Name | Meaning |
| --- | --- |
| `Mode` | `IntEnum`: `FULL` 0, `SAME` 1, `VALID` 2 |
| `Method` | `IntEnum`: `DIRECT` 0, `FFT` 1, `OVERLAP_ADD` 2 |
| `Peak` | A peak: `index`, `position`, `height`, `fit_height`, `prominence`, `left_base`, `right_base`, `width`, `left_x`, `right_x` |
| `Complex` | A complex sample with the fields `re` and `im` |
| `__version__` | The version text of the C library (`rm_conv_version`) |
| `LibraryNotFoundError` | An `OSError`: the C library is not found |
| `ConvError` | The base class of the errors of a failed call |
| `InvalidInputError` | Kind 1, also a `ValueError` |
| `NoValueError` | Kind 2, also an `ArithmeticError` |
| `NullPointerError` | Kind 3, also a `ValueError` |
| `PanicError` | Kind 4, also a `RuntimeError` |
| `UnknownConvError` | Kind 5 or any other kind |

An error has these fields: `status` (the code of the C call), `kind`, `kind_name`, `name` (the field
that failed), `reason`, `position` (the position of the argument, or `None`), and `expected`, `found`,
`index`, `expected_value`, `found_value` (each `None` when the C library did not set it).

Additional exports (the [transform reference](pages/python.md) gives inputs, units and results):

| Name | Result |
| --- | --- |
| `u_work_len`, `u_work_len_f32` | Workspace or output length |
| `output_len_3d`, `output_len_3d_f32` | Workspace or output length |
| `u3_work_len`, `u3_work_len_f32` | Workspace or output length |
| `convolve_3d`, `convolve_3d_f32` | Count written; caller-owned values and uncertainty buffers |
| `circular_convolve_3d`, `circular_convolve_3d_f32` | Count written; caller-owned values and uncertainty buffers |
| `tikhonov_lcurve`, `tikhonov_lcurve_f32` | Selected strength; writes samples and optional uncertainties |
| `convolve_u`, `convolve_u_f32` | Count written; caller-owned values and uncertainty buffers |
| `correlate_u`, `correlate_u_f32` | Count written; caller-owned values and uncertainty buffers |
| `fftconvolve_u`, `fftconvolve_u_f32` | Count written; caller-owned values and uncertainty buffers |
| `fftcorrelate_u`, `fftcorrelate_u_f32` | Count written; caller-owned values and uncertainty buffers |
| `oaconvolve_u`, `oaconvolve_u_f32` | Count written; caller-owned values and uncertainty buffers |
| `oacorrelate_u`, `oacorrelate_u_f32` | Count written; caller-owned values and uncertainty buffers |
| `circular_convolve_u`, `circular_convolve_u_f32` | Count written; caller-owned values and uncertainty buffers |
| `circular_correlate_u`, `circular_correlate_u_f32` | Count written; caller-owned values and uncertainty buffers |
| `convolve_3d_u`, `convolve_3d_u_f32` | Count written; caller-owned values and uncertainty buffers |
| `wiener_deconvolve_u`, `wiener_deconvolve_u_f32` | Count written; caller-owned values and uncertainty buffers |
| `wiener_deconvolve_nsr_u`, `wiener_deconvolve_nsr_u_f32` | Count written; caller-owned values and uncertainty buffers |
| `tikhonov_lcurve_u`, `tikhonov_lcurve_u_f32` | Selected strength; writes samples and optional uncertainties |
| `exact_scratch_len` | Workspace or output length |
| `convolve_exact` | Exact integer list |
| `ComplexUncertainty` | Component uncertainties and covariance |
| `tikhonov_gcv_u`, `tikhonov_gcv_u_f32` | Score and score uncertainty |

## Threads

The C library has no state. Each call makes its own `detail` struct, and ctypes releases the
interpreter lock during a foreign call, so calls from different threads run at the same time. Do not
share one output, scratch or history buffer between threads. `python/tests/test_threads.py` runs every
function of the fixture results from 8 threads, 4 times, and compares each result with the serial run.

## Equal bits

The package copies the result of the C library and does not change it. For the same input, a value
has the same bits as the Rust core, and an error has the same kind and the same field name.
`python/tests/test_replay.py` replays every fixture row and compares the hex words of the results.

## Example

`python/examples/example.py` makes the same calls as `capi/examples/example.c` and writes the same
lines. `python/tests/test_example.py` runs it and compares its output with the block below, and the
block with the C example block of [c-api.md](c-api.md).

<!-- expected output of python/examples/example.py -->
```text
version 0.1.2
convolve code 0
convolve: 0.5 1.25 2 2.75 1
fftconvolve code 0
fftconvolve: 0.5 1.25 2 2.75 1
circular_correlate code 0
circular_correlate: 1 1.75 2.5 2.25
convolve_f32 code 0: 0.75 1.4375 2.0625 0.4375
output_len code 769
kind 1 (invalid_input), position 2
field 'mode', reason 'must be 0, 1 or 2'
```

## Resampling and smoothing

These functions take plain Python sequences, make their own buffers and return lists. A name ending in `_u` also takes `std_dev` (one value or one per sample) and returns the output and its standard uncertainty. `edge` is `"reflect"`, `"nearest"`, `"constant"`, `"periodic"` or `"polynomial"`. Savitzky-Golay and Gaussian smoothing share these rules. An invalid input raises `InvalidInputError`.

```python
import pyrmathconv as rc

print(rc.upfirdn([1.0, 2.0, 3.0], [1.0, 1.0], 2, 1))  # [1.0, 1.0, 2.0, 2.0, 3.0, 3.0]
print(rc.savgol_coeffs(5, 2))  # five smoothing weights
```
