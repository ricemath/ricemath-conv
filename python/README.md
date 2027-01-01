# pyrmathconv

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conv/blob/main/vb/README.md)

This library helps a program work with a list of measurements.
It can smooth sudden changes in the list.
It can find where a known pattern best matches the measurements.
It can also estimate the original measurements after a known effect has spread them out.
For example, a program can smooth a room temperature record to make a daily trend easier to see.
People who write measurement, sound, and control programs can use it.

`pyrmathconv` is the Python package of this library. It calculates discrete convolution, correlation,
the radix-2 FFT (fast Fourier transform) and Wiener deconvolution. It needs no other Python package.
You do not need to know Rust to use it.

## Install

```sh
pip install pyrmathconv
```

- Python: CPython 3.11 and later (one abi3 wheel for each platform).
- Platforms: Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64).
- A wheel has no runtime dependency. It holds the compiled code.
- Import the package with this line:

```python
import pyrmathconv as rc
```

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 and later) | abi3 wheel | On PyPI. |
| Any other platform that has Rust (for example FreeBSD, riscv64 or ppc64le) | Source package | Not on PyPI yet. |
| Free-threaded Python 3.14t | Wheel for 3.14t | Built for a manual run or a `.0.0` tag; not on PyPI yet. |

For more help, read the [install guide](https://github.com/ricemath/ricemath-conv/blob/main/docs/python-install.md), the
[wheel notes](https://github.com/ricemath/ricemath-conv/blob/main/docs/python-wheels.md) and the
[notes for Python users](https://github.com/ricemath/ricemath-conv/blob/main/docs/python-notes.md).

## Quick start

This program gets a result. A convolution mixes the samples of a signal `x` with the weights `k`.
`Mode.FULL` keeps every output value.

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0]
k = [0.5, 0.25]
n = rc.output_len(len(x), len(k), rc.Mode.FULL)
out = array("d", [0.0] * n)
written = rc.convolve(x, k, rc.Mode.FULL, out)
print(written, list(out[:written]))
```

Output:

```text
5 [0.5, 1.25, 2.0, 2.75, 1.0]
```

This program shows an error. The mode `99` is not valid, so the call raises an exception.

```python
import pyrmathconv as rc

try:
    rc.output_len(4, 2, 99)
except rc.InvalidInputError as error:
    print(error.kind_name, error.name, error.position)
    print(error.reason)
```

Output:

```text
invalid_input mode 2
must be 0, 1 or 2
```

## Functions

Floating-point functions have a `_f32` form for `float32` buffers. Exact integer functions have one form. This is the index of the functions:

- Filter and match a signal: [`convolve`](#convolve), [`correlate`](#correlate), [`fftconvolve`](#fftconvolve), [`fftcorrelate`](#fftcorrelate), [`oaconvolve`](#oaconvolve), [`oacorrelate`](#oacorrelate), [`convolve_auto`](#convolve_auto), [`correlate_auto`](#correlate_auto)
- Filter repeating signals and grids: [`circular_convolve`](#circular_convolve), [`circular_correlate`](#circular_correlate), [`circular_convolve_2d`](#circular_convolve_2d), [`circular_correlate_2d`](#circular_correlate_2d)
- Process several signals or one grid axis: [`convolve_batch`](#convolve_batch), [`correlate_batch`](#correlate_batch), [`convolve_axis`](#convolve_axis), [`correlate_axis`](#correlate_axis)
- Filter a stream: [`overlap_save`](#overlap_save), [`direct_fir`](#direct_fir)
- Estimate a signal before filtering: [`wiener_deconvolve`](#wiener_deconvolve), [`wiener_deconvolve_nsr`](#wiener_deconvolve_nsr), [`tikhonov_gcv`](#tikhonov_gcv), [`richardson_lucy`](#richardson_lucy)
- Resample and smooth: [`upfirdn_len`](#upfirdn_len), [`upfirdn`](#upfirdn), [`upfirdn_u`](#upfirdn_u), [`resample_poly_len`](#resample_poly_len), [`kaiser_filter_len`](#kaiser_filter_len), [`kaiser_lowpass`](#kaiser_lowpass), [`resample_poly`](#resample_poly), [`resample_poly_u`](#resample_poly_u), [`resample_poly_kaiser`](#resample_poly_kaiser), [`resample_fourier`](#resample_fourier), [`resample_fourier_u`](#resample_fourier_u), [`savgol_coeffs_work_len`](#savgol_coeffs_work_len), [`savgol_filter_work_len`](#savgol_filter_work_len), [`savgol_coeffs`](#savgol_coeffs), [`savgol_filter`](#savgol_filter), [`savgol_filter_u`](#savgol_filter_u), [`gaussian_kernel_len`](#gaussian_kernel_len), [`gaussian_kernel`](#gaussian_kernel), [`gaussian_filter_1d`](#gaussian_filter_1d), [`gaussian_filter_1d_u`](#gaussian_filter_1d_u), [`gaussian_filter_2d`](#gaussian_filter_2d), [`gaussian_filter_3d`](#gaussian_filter_3d)
- Baseline and peaks: [`baseline_asls_work_len`](#baseline_asls_work_len), [`find_peaks_work_len`](#find_peaks_work_len), [`baseline_two_ranges`](#baseline_two_ranges), [`baseline_polynomial`](#baseline_polynomial), [`baseline_asls`](#baseline_asls), [`baseline_blank`](#baseline_blank), [`baseline_blank_u`](#baseline_blank_u), [`find_peaks`](#find_peaks), [`peak_area`](#peak_area), [`peak_area_baseline`](#peak_area_baseline), [`peak_area_u`](#peak_area_u), [`peak_area_baseline_u`](#peak_area_baseline_u), [`peak_resolution`](#peak_resolution), [`peak_resolution_u`](#peak_resolution_u), [`noise_std`](#noise_std), [`peak_snr`](#peak_snr), [`peak_snr_u`](#peak_snr_u)
- Choose a method and reserve space: [`method_cost`](#method_cost), [`choose_method`](#choose_method), [`output_len`](#output_len), [`fft_len`](#fft_len), [`fft_scratch_len`](#fft_scratch_len), [`oa_block_len`](#oa_block_len), [`oa_scratch_len`](#oa_scratch_len), [`stream_scratch_len`](#stream_scratch_len), [`wiener_scratch_len`](#wiener_scratch_len)

Words to know: a *signal* is your list of measurements. A *kernel* is the list of weights.
*Scratch* is work space that you give to the function. A *sample* is one number of a signal.
The unit of the signal is `U` and the unit of the kernel is `V`.
The unit of a convolution or correlation result is `U·V`.

### `convolve`

- **In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

- **Call:** `convolve(x: Sequence[float], k: Sequence[float], mode: int, out: memoryview) -> int`

- **Float32 form:** `convolve_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `k` | `Sequence[float]` | `V` | weights | at least one weight; sample values are not restricted |
| `mode` | `int` | none | `Mode.FULL`, `Mode.SAME`, or `Mode.VALID` | `Mode.VALID` needs `len(k) <= len(x)` |
| `out` | `memoryview` | `U·V` | output space | at least `output_len(len(x), len(k), mode)` samples |

- **Result:** `int`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is empty, the kernel is too long for `Mode.VALID`, or output space is too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0]
k = [0.5, 0.25]
n = rc.output_len(len(x), len(k), rc.Mode.FULL)
out = array("d", [0.0] * n)
written = rc.convolve(x, k, rc.Mode.FULL, out)
print(written, list(out[:written]))
```

Output:

```text
5 [0.5, 1.25, 2.0, 2.75, 1.0]
```

- **Method:** It sums weighted input samples in increasing kernel order.

### `correlate`

- **In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

- **Call:** `correlate(x: Sequence[float], k: Sequence[float], mode: int, out: memoryview) -> int`

- **Float32 form:** `correlate_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `k` | `Sequence[float]` | `V` | weights | at least one weight; sample values are not restricted |
| `mode` | `int` | none | `Mode.FULL`, `Mode.SAME`, or `Mode.VALID` | `Mode.VALID` needs `len(k) <= len(x)` |
| `out` | `memoryview` | `U·V` | output space | at least `output_len(len(x), len(k), mode)` samples |

- **Result:** `int`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is empty, the kernel is too long for `Mode.VALID`, or output space is too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0]
k = [0.5, 0.25]
n = rc.output_len(len(x), len(k), rc.Mode.FULL)
out = array("d", [0.0] * n)
written = rc.correlate(x, k, rc.Mode.FULL, out)
print(written, list(out[:written]))
```

Output:

```text
5 [0.25, 1.0, 1.75, 2.5, 2.0]
```

- **Method:** It uses direct sums with the reversed conjugate kernel.

### `fftconvolve`

- **In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

- **Call:** `fftconvolve(x: Sequence[float], k: Sequence[float], mode: int, out: memoryview, scratch: memoryview) -> int`

- **Float32 form:** `fftconvolve_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `k` | `Sequence[float]` | `V` | weights | at least one weight; sample values are not restricted |
| `mode` | `int` | none | `Mode.FULL`, `Mode.SAME`, or `Mode.VALID` | `Mode.VALID` needs `len(k) <= len(x)` |
| `out` | `memoryview` | `U·V` | output space | at least `output_len(len(x), len(k), mode)` samples |
| `scratch` | `memoryview` | none | temporary complex elements | at least `fft_scratch_len(len(x), len(k))` |

- **Result:** `int`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is empty, the kernel is too long for `Mode.VALID`, or output space is too short. Scratch space can also be too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0]
k = [0.5, 0.25]
n = rc.output_len(len(x), len(k), rc.Mode.FULL)
out = array("d", [0.0] * n)
scratch = array("d", [0.0] * (2 * rc.fft_scratch_len(len(x), len(k))))
written = rc.fftconvolve(x, k, rc.Mode.FULL, out, scratch)
print(written, list(out[:written]))
```

Output:

```text
5 [0.5, 1.25, 2.0, 2.75, 1.0]
```

- **Method:** It pads both inputs with zeros and uses FFT multiplication.

### `fftcorrelate`

- **In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

- **Call:** `fftcorrelate(x: Sequence[float], k: Sequence[float], mode: int, out: memoryview, scratch: memoryview) -> int`

- **Float32 form:** `fftcorrelate_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `k` | `Sequence[float]` | `V` | weights | at least one weight; sample values are not restricted |
| `mode` | `int` | none | `Mode.FULL`, `Mode.SAME`, or `Mode.VALID` | `Mode.VALID` needs `len(k) <= len(x)` |
| `out` | `memoryview` | `U·V` | output space | at least `output_len(len(x), len(k), mode)` samples |
| `scratch` | `memoryview` | none | temporary complex elements | at least `fft_scratch_len(len(x), len(k))` |

- **Result:** `int`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is empty, the kernel is too long for `Mode.VALID`, or output space is too short. Scratch space can also be too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0]
k = [0.5, 0.25]
n = rc.output_len(len(x), len(k), rc.Mode.FULL)
out = array("d", [0.0] * n)
scratch = array("d", [0.0] * (2 * rc.fft_scratch_len(len(x), len(k))))
written = rc.fftcorrelate(x, k, rc.Mode.FULL, out, scratch)
print(written, list(out[:written]))
```

Output:

```text
5 [0.25, 1.0, 1.75, 2.5, 2.0]
```

- **Method:** It uses FFT multiplication with the reversed conjugate kernel.

### `oaconvolve`

- **In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

- **Call:** `oaconvolve(x: Sequence[float], k: Sequence[float], mode: int, out: memoryview, scratch: memoryview) -> int`

- **Float32 form:** `oaconvolve_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `k` | `Sequence[float]` | `V` | weights | at least one weight; sample values are not restricted |
| `mode` | `int` | none | `Mode.FULL`, `Mode.SAME`, or `Mode.VALID` | `Mode.VALID` needs `len(k) <= len(x)` |
| `out` | `memoryview` | `U·V` | output space | at least `output_len(len(x), len(k), mode)` samples |
| `scratch` | `memoryview` | none | temporary complex elements | at least `oa_scratch_len(len(x), len(k))` |

- **Result:** `int`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is empty, the kernel is too long for `Mode.VALID`, or output space is too short. Scratch space can also be too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0]
k = [0.5, 0.25]
n = rc.output_len(len(x), len(k), rc.Mode.FULL)
out = array("d", [0.0] * n)
scratch = array("d", [0.0] * (2 * rc.oa_scratch_len(len(x), len(k))))
written = rc.oaconvolve(x, k, rc.Mode.FULL, out, scratch)
print(written, list(out[:written]))
```

Output:

```text
5 [0.5, 1.25, 2.0, 2.75, 1.0]
```

- **Method:** It transforms blocks and adds their shared output parts.

### `oacorrelate`

- **In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

- **Call:** `oacorrelate(x: Sequence[float], k: Sequence[float], mode: int, out: memoryview, scratch: memoryview) -> int`

- **Float32 form:** `oacorrelate_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `k` | `Sequence[float]` | `V` | weights | at least one weight; sample values are not restricted |
| `mode` | `int` | none | `Mode.FULL`, `Mode.SAME`, or `Mode.VALID` | `Mode.VALID` needs `len(k) <= len(x)` |
| `out` | `memoryview` | `U·V` | output space | at least `output_len(len(x), len(k), mode)` samples |
| `scratch` | `memoryview` | none | temporary complex elements | at least `oa_scratch_len(len(x), len(k))` |

- **Result:** `int`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is empty, the kernel is too long for `Mode.VALID`, or output space is too short. Scratch space can also be too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0]
k = [0.5, 0.25]
n = rc.output_len(len(x), len(k), rc.Mode.FULL)
out = array("d", [0.0] * n)
scratch = array("d", [0.0] * (2 * rc.oa_scratch_len(len(x), len(k))))
written = rc.oacorrelate(x, k, rc.Mode.FULL, out, scratch)
print(written, list(out[:written]))
```

Output:

```text
5 [0.25, 1.0, 1.75, 2.5, 2.0]
```

- **Method:** It uses overlap-add with the reversed conjugate kernel.

### `convolve_auto`

- **In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

- **Call:** `convolve_auto(x: Sequence[float], k: Sequence[float], mode: int, out: memoryview, scratch: memoryview) -> int`

- **Float32 form:** `convolve_auto_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `k` | `Sequence[float]` | `V` | weights | at least one weight; sample values are not restricted |
| `mode` | `int` | none | `Mode.FULL`, `Mode.SAME`, or `Mode.VALID` | `Mode.VALID` needs `len(k) <= len(x)` |
| `out` | `memoryview` | `U·V` | output space | at least `output_len(len(x), len(k), mode)` samples |
| `scratch` | `memoryview` | none | temporary complex elements | at least `fft_scratch_len(len(x), len(k))`; required even for a direct choice |

- **Result:** `int`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is empty, the kernel is too long for `Mode.VALID`, or output space is too short. Scratch space can also be too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0]
k = [0.5, 0.25]
n = rc.output_len(len(x), len(k), rc.Mode.FULL)
out = array("d", [0.0] * n)
scratch = array("d", [0.0] * (2 * rc.fft_scratch_len(len(x), len(k))))
written = rc.convolve_auto(x, k, rc.Mode.FULL, out, scratch)
print(written, list(out[:written]))
```

Output:

```text
5 [0.5, 1.25, 2.0, 2.75, 1.0]
```

- **Method:** It chooses direct sums, FFT, or overlap-add from estimated operation counts.

### `correlate_auto`

- **In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

- **Call:** `correlate_auto(x: Sequence[float], k: Sequence[float], mode: int, out: memoryview, scratch: memoryview) -> int`

- **Float32 form:** `correlate_auto_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `k` | `Sequence[float]` | `V` | weights | at least one weight; sample values are not restricted |
| `mode` | `int` | none | `Mode.FULL`, `Mode.SAME`, or `Mode.VALID` | `Mode.VALID` needs `len(k) <= len(x)` |
| `out` | `memoryview` | `U·V` | output space | at least `output_len(len(x), len(k), mode)` samples |
| `scratch` | `memoryview` | none | temporary complex elements | at least `fft_scratch_len(len(x), len(k))`; required even for a direct choice |

- **Result:** `int`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is empty, the kernel is too long for `Mode.VALID`, or output space is too short. Scratch space can also be too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0]
k = [0.5, 0.25]
n = rc.output_len(len(x), len(k), rc.Mode.FULL)
out = array("d", [0.0] * n)
scratch = array("d", [0.0] * (2 * rc.fft_scratch_len(len(x), len(k))))
written = rc.correlate_auto(x, k, rc.Mode.FULL, out, scratch)
print(written, list(out[:written]))
```

Output:

```text
5 [0.25, 1.0, 1.75, 2.5, 2.0]
```

- **Method:** It chooses direct, FFT, or overlap-add correlation from estimated operation counts.

### `circular_convolve`

- **In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

- **Call:** `circular_convolve(x: Sequence[float], k: Sequence[float], out: memoryview) -> int`

- **Float32 form:** `circular_convolve_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `k` | `Sequence[float]` | `V` | weights | nonempty and no longer than `x` |
| `out` | `memoryview` | `U·V` | output space | at least `len(x)` samples |

- **Result:** `int`. Writes and returns `len(x)` samples in `U·V`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is empty, the kernel is longer than the signal, or output space is too short. Correct the argument that `error.name` names.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0]
k = [0.5, 0.25, 0.0, 0.0]
out = array("d", [0.0] * len(x))
written = rc.circular_convolve(x, k, out)
print(written, list(out))
```

Output:

```text
4 [1.5, 1.25, 2.0, 2.75]
```

- **Method:** It sums wrapped input positions in kernel order.

### `circular_correlate`

- **In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

- **Call:** `circular_correlate(x: Sequence[float], k: Sequence[float], out: memoryview) -> int`

- **Float32 form:** `circular_correlate_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `k` | `Sequence[float]` | `V` | weights | nonempty and no longer than `x` |
| `out` | `memoryview` | `U·V` | output space | at least `len(x)` samples |

- **Result:** `int`. Writes and returns `len(x)` samples in `U·V`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is empty, the kernel is longer than the signal, or output space is too short. Correct the argument that `error.name` names.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0]
k = [0.5, 0.25, 0.0, 0.0]
out = array("d", [0.0] * len(x))
written = rc.circular_correlate(x, k, out)
print(written, list(out))
```

Output:

```text
4 [1.0, 1.75, 2.5, 2.25]
```

- **Method:** It sums wrapped input positions in kernel order with conjugated weights.

### `circular_convolve_2d`

- **In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

- **Call:** `circular_convolve_2d(x: Sequence[float], rows: int, k: Sequence[float], k_rows: int, out: memoryview) -> int`

- **Float32 form:** `circular_convolve_2d_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | nonempty row-major grid | sample values are not restricted |
| `rows` | `int` | none | signal row count | positive and divides `len(x)` exactly |
| `k` | `Sequence[float]` | `V` | nonempty row-major weights | each grid dimension must fit inside the corresponding signal dimension |
| `k_rows` | `int` | none | kernel row count | positive and divides `len(k)` exactly |
| `out` | `memoryview` | `U·V` | output space | at least `len(x)` samples |

- **Result:** `int`. Writes and returns `len(x)` samples in `U·V`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. Correct the argument that `error.name` names.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
k = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0]
out = array("d", [0.0] * 6)
written = rc.circular_convolve_2d(x, 2, k, 2, out)
print(written, list(out))
```

Output:

```text
6 [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
```

- **Method:** It sums wrapped input positions in kernel order.

### `circular_correlate_2d`

- **In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

- **Call:** `circular_correlate_2d(x: Sequence[float], rows: int, k: Sequence[float], k_rows: int, out: memoryview) -> int`

- **Float32 form:** `circular_correlate_2d_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | nonempty row-major grid | sample values are not restricted |
| `rows` | `int` | none | signal row count | positive and divides `len(x)` exactly |
| `k` | `Sequence[float]` | `V` | nonempty row-major weights | each grid dimension must fit inside the corresponding signal dimension |
| `k_rows` | `int` | none | kernel row count | positive and divides `len(k)` exactly |
| `out` | `memoryview` | `U·V` | output space | at least `len(x)` samples |

- **Result:** `int`. Writes and returns `len(x)` samples in `U·V`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. Correct the argument that `error.name` names.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
k = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0]
out = array("d", [0.0] * 6)
written = rc.circular_correlate_2d(x, 2, k, 2, out)
print(written, list(out))
```

Output:

```text
6 [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
```

- **Method:** It sums wrapped input positions in kernel order with conjugated weights.

### `convolve_batch`

- **In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

- **Call:** `convolve_batch(x: Sequence[float], lens: Sequence[int], k: Sequence[float], mode: int, out: memoryview, scratch: memoryview) -> int`

- **Float32 form:** `convolve_batch_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `lens` | `Sequence[int]` | none | sample counts for consecutive records within `x` | nonempty, all positive, with a checked sum equal to `len(x)` |
| `k` | `Sequence[float]` | `V` | weights | at least one weight; sample values are not restricted |
| `mode` | `int` | none | `Mode.FULL`, `Mode.SAME`, or `Mode.VALID` | `Mode.VALID` needs the kernel to fit every record |
| `out` | `memoryview` | `U·V` | samples | space for the sum of `output_len` over all records |
| `scratch` | `memoryview` | none | complex work elements | at least `fft_scratch_len(max(lens), len(k))` |

- **Result:** `int`. Writes each record result in record order and returns their total sample count.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `len(x)` or overflows; the kernel is too long for any record in `Mode.VALID`; or a buffer is too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 10.0, 20.0]
lens = [3, 2]
k = [0.5, 0.25]
out = array("d", [0.0] * 7)
scratch = array("d", [0.0] * 64)
written = rc.convolve_batch(x, lens, k, rc.Mode.FULL, out, scratch)
print(written, list(out[:written]))
```

Output:

```text
7 [0.5, 1.25, 2.0, 0.75, 5.0, 12.5, 5.0]
```

- **Method:** It applies automatic convolution separately to each record or lane.

### `correlate_batch`

- **In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

- **Call:** `correlate_batch(x: Sequence[float], lens: Sequence[int], k: Sequence[float], mode: int, out: memoryview, scratch: memoryview) -> int`

- **Float32 form:** `correlate_batch_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `lens` | `Sequence[int]` | none | sample counts for consecutive records within `x` | nonempty, all positive, with a checked sum equal to `len(x)` |
| `k` | `Sequence[float]` | `V` | weights | at least one weight; sample values are not restricted |
| `mode` | `int` | none | `Mode.FULL`, `Mode.SAME`, or `Mode.VALID` | `Mode.VALID` needs the kernel to fit every record |
| `out` | `memoryview` | `U·V` | samples | space for the sum of `output_len` over all records |
| `scratch` | `memoryview` | none | complex work elements | at least `fft_scratch_len(max(lens), len(k))` |

- **Result:** `int`. Writes each record result in record order and returns their total sample count.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `len(x)` or overflows; the kernel is too long for any record in `Mode.VALID`; or a buffer is too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 10.0, 20.0]
lens = [3, 2]
k = [0.5, 0.25]
out = array("d", [0.0] * 7)
scratch = array("d", [0.0] * 64)
written = rc.correlate_batch(x, lens, k, rc.Mode.FULL, out, scratch)
print(written, list(out[:written]))
```

Output:

```text
7 [0.25, 1.0, 1.75, 1.5, 2.5, 10.0, 10.0]
```

- **Method:** It applies automatic correlation separately to each record or lane.

### `convolve_axis`

- **In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

- **Call:** `convolve_axis(x: Sequence[float], shape: Sequence[int], axis: int, k: Sequence[float], mode: int, out: memoryview, scratch: memoryview, lane: memoryview) -> int`

- **Float32 form:** `convolve_axis_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `shape` | `Sequence[int]` | none | `[rows, cols]`, in samples | both positive; their checked product equals `len(x)` |
| `axis` | `int` | none | `0` for columns or `1` for rows | none |
| `k` | `Sequence[float]` | `V` | weights | at least one weight; sample values are not restricted |
| `mode` | `int` | none | `Mode.FULL`, `Mode.SAME`, or `Mode.VALID` | `Mode.VALID` needs the kernel to fit the selected axis |
| `out` | `memoryview` | `U·V` | samples | at least the product of the unchanged dimension and `output_len(shape[axis], len(k), mode)` |
| `scratch` | `memoryview` | none | complex work elements | at least `fft_scratch_len(shape[axis], len(k))` |
| `lane` | `memoryview` | none | temporary samples | for axis 0, at least `shape[0] + m`, where `m = output_len(shape[0], len(k), mode)`; axis 1 accepts an empty buffer |

- **Result:** `int`. Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `len(x)` or overflows; axis is outside 0 to 1; the kernel is too long for `Mode.VALID`; or a required buffer is too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
shape = [2, 3]
k = [0.5, 0.25]
out = array("d", [0.0] * 8)
scratch = array("d", [0.0] * 64)
lane = array("d", [0.0] * 8)
written = rc.convolve_axis(x, shape, 1, k, rc.Mode.FULL, out, scratch, lane)
print(written, list(out[:written]))
```

Output:

```text
8 [0.5, 1.25, 2.0, 0.75, 2.0, 3.5, 4.25, 1.5]
```

- **Method:** It applies automatic convolution separately to each record or lane.

### `correlate_axis`

- **In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

- **Call:** `correlate_axis(x: Sequence[float], shape: Sequence[int], axis: int, k: Sequence[float], mode: int, out: memoryview, scratch: memoryview, lane: memoryview) -> int`

- **Float32 form:** `correlate_axis_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `shape` | `Sequence[int]` | none | `[rows, cols]`, in samples | both positive; their checked product equals `len(x)` |
| `axis` | `int` | none | `0` for columns or `1` for rows | none |
| `k` | `Sequence[float]` | `V` | weights | at least one weight; sample values are not restricted |
| `mode` | `int` | none | `Mode.FULL`, `Mode.SAME`, or `Mode.VALID` | `Mode.VALID` needs the kernel to fit the selected axis |
| `out` | `memoryview` | `U·V` | samples | at least the product of the unchanged dimension and `output_len(shape[axis], len(k), mode)` |
| `scratch` | `memoryview` | none | complex work elements | at least `fft_scratch_len(shape[axis], len(k))` |
| `lane` | `memoryview` | none | temporary samples | for axis 0, at least `shape[0] + m`, where `m = output_len(shape[0], len(k), mode)`; axis 1 accepts an empty buffer |

- **Result:** `int`. Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `len(x)` or overflows; axis is outside 0 to 1; the kernel is too long for `Mode.VALID`; or a required buffer is too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
shape = [2, 3]
k = [0.5, 0.25]
out = array("d", [0.0] * 8)
scratch = array("d", [0.0] * 64)
lane = array("d", [0.0] * 8)
written = rc.correlate_axis(x, shape, 1, k, rc.Mode.FULL, out, scratch, lane)
print(written, list(out[:written]))
```

Output:

```text
8 [0.25, 1.0, 1.75, 1.5, 1.0, 3.25, 4.0, 3.0]
```

- **Method:** It applies automatic correlation separately to each record or lane.

### `overlap_save`

- **In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

- **Call:** `overlap_save(x: Sequence[float], k: Sequence[float], block: int, out: memoryview, scratch: memoryview, history: memoryview) -> int`

- **Float32 form:** `overlap_save_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `k` | `Sequence[float]` | `V` | weights | at least one weight; sample values are not restricted |
| `block` | `int` | samples | input group length in samples | at least 1 |
| `out` | `memoryview` | `U·V` | output space | at least `len(x) + len(k) - 1` samples |
| `scratch` | `memoryview` | none | complex work elements | at least `stream_scratch_len(len(k), block)` |
| `history` | `memoryview` | `U` | temporary samples | exactly `len(k) - 1` elements |

- **Result:** `int`. Writes and returns `len(x) + len(k) - 1` samples and resets history.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is empty, history has the wrong length, or output space is too short. Block can be zero or scratch can be too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0]
k = [0.5, 0.25]
out = array("d", [0.0] * 5)
history = array("d", [0.0] * 1)
scratch = array("d", [0.0] * 64)
written = rc.overlap_save(x, k, 4, out, scratch, history)
print(written, [round(v, 4) for v in out[:written]])
```

Output:

```text
5 [0.5, 1.25, 2.0, 2.75, 1.0]
```

- **Method:** It constructs a transform stream filter, processes the input, and flushes the tail.

### `direct_fir`

- **In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

- **Call:** `direct_fir(x: Sequence[float], k: Sequence[float], out: memoryview, history: memoryview) -> int`

- **Float32 form:** `direct_fir_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `Sequence[float]` | `U` | signal samples | at least one sample; sample values are not restricted |
| `k` | `Sequence[float]` | `V` | weights | at least one weight; sample values are not restricted |
| `out` | `memoryview` | `U·V` | output space | at least `len(x) + len(k) - 1` samples |
| `history` | `memoryview` | `U` | temporary samples | exactly `len(k) - 1` elements |

- **Result:** `int`. Writes and returns `len(x) + len(k) - 1` samples and resets history.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is empty, history has the wrong length, or output space is too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0, 4.0]
k = [0.5, 0.25]
out = array("d", [0.0] * 5)
history = array("d", [0.0] * 1)
written = rc.direct_fir(x, k, out, history)
print(written, list(out[:written]))
```

Output:

```text
5 [0.5, 1.25, 2.0, 2.75, 1.0]
```

- **Method:** It constructs a direct stream filter, processes the input, and flushes the tail.

### `wiener_deconvolve`

- **In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

- **Call:** `wiener_deconvolve(y: Sequence[float], k: Sequence[float], snr: float, out: memoryview, scratch: memoryview) -> int`

- **Float32 form:** `wiener_deconvolve_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `y` | `Sequence[float]` | `U` | observations | length is a nonzero power of two; sample values are not restricted |
| `k` | `Sequence[float]` | none | weights with no unit | between 1 and `len(y)` elements; sample values are not restricted |
| `snr` | `float` | none | signal-to-noise power ratio | finite and greater than zero |
| `out` | `memoryview` | `U` | space | at least `len(y)` samples |
| `scratch` | `memoryview` | none | complex work elements | at least `wiener_scratch_len(len(y))` |

- **Result:** `int`. Writes and returns `len(y)` estimated samples in `U`; the model joins the end to the start.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

y = [1.0, 3.0, 2.0, 4.0]
k = [0.5, 0.5]
snr = 100.0
out = array("d", [0.0] * 4)
scratch = array("d", [0.0] * (2 * rc.wiener_scratch_len(len(y))))
written = rc.wiener_deconvolve(y, k, snr, out, scratch)
print(written, [round(v, 4) for v in out])
```

Output:

```text
4 [1.4949, 2.4752, 3.4556, 2.4752]
```

- **Method:** It applies a Wiener filter in frequency space with the reciprocal of `snr` as noise strength.

### `wiener_deconvolve_nsr`

- **In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

- **Call:** `wiener_deconvolve_nsr(y: Sequence[float], k: Sequence[float], nsr: Sequence[float], out: memoryview, scratch: memoryview) -> int`

- **Float32 form:** `wiener_deconvolve_nsr_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `y` | `Sequence[float]` | `U` | observations | length is a nonzero power of two; sample values are not restricted |
| `k` | `Sequence[float]` | none | weights with no unit | between 1 and `len(y)` elements; sample values are not restricted |
| `nsr` | `Sequence[float]` | none | noise-to-signal power ratios | exactly `len(y)` finite positive values in FFT bin order |
| `out` | `memoryview` | `U` | space | at least `len(y)` samples |
| `scratch` | `memoryview` | none | complex work elements | at least `wiener_scratch_len(len(y))` |

- **Result:** `int`. Writes and returns `len(y)` estimated samples in `U`; the model joins the end to the start.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range and array length. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

y = [1.0, 3.0, 2.0, 4.0]
k = [0.5, 0.5]
nsr = [0.01, 0.01, 0.01, 0.01]
out = array("d", [0.0] * 4)
scratch = array("d", [0.0] * (2 * rc.wiener_scratch_len(len(y))))
written = rc.wiener_deconvolve_nsr(y, k, nsr, out, scratch)
print(written, [round(v, 4) for v in out])
```

Output:

```text
4 [1.4949, 2.4752, 3.4556, 2.4752]
```

- **Method:** It applies a Wiener filter with one noise strength per frequency bin.

### `tikhonov_gcv`

- **In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

- **Call:** `tikhonov_gcv(y: Sequence[float], k: Sequence[float], lambda_: float, scratch: memoryview) -> float`

- **Float32 form:** `tikhonov_gcv_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `y` | `Sequence[float]` | `U` | observations | length is a nonzero power of two; sample values are not restricted |
| `k` | `Sequence[float]` | none | weights with no unit | between 1 and `len(y)` elements; sample values are not restricted |
| `lambda_` | `float` | none | smoothing strength | finite and greater than zero |
| `scratch` | `memoryview` | none | complex work elements | at least `wiener_scratch_len(len(y))` |

- **Result:** `float`. Returns one GCV score in squared observation units (`U²`); smaller scores indicate a better setting by this rule.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

y = [1.0, 3.0, 2.0, 4.0]
k = [0.5, 0.5]
scratch = array("d", [0.0] * (2 * rc.wiener_scratch_len(len(y))))
score = rc.tikhonov_gcv(y, k, 0.1, scratch)
print(round(score, 6))
```

Output:

```text
8.349932
```

- **Method:** It transforms the inputs and sums residual weights in frequency order to compute a GCV score.

### `richardson_lucy`

- **In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

- **Call:** `richardson_lucy(y: Sequence[float], k: Sequence[float], iterations: int, out: memoryview, scratch: memoryview) -> int`

- **Float32 form:** `richardson_lucy_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `y` | `Sequence[float]` | `U` | real float32 or float64 samples | nonempty, finite, and nonnegative |
| `k` | `Sequence[float]` | none | real weights with no unit | nonempty, finite, nonnegative, no longer than `y`, and with sum greater than zero |
| `iterations` | `int` | none | correction count | at least 1 |
| `out` | `memoryview` | `U` | space | at least `len(y)` samples |
| `scratch` | `memoryview` | none | real work elements | at least `2 * len(y)` samples |

- **Result:** `int`. Writes and returns `len(y)` estimated samples in `U` for a circular filter model.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A sample or length violates the stated range, the kernel sum is not positive, the iteration count is zero, or a buffer is too short. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

y = [1.0, 3.0, 2.0, 4.0]
k = [0.5, 0.5]
out = array("d", [0.0] * 4)
scratch = array("d", [0.0] * 8)
written = rc.richardson_lucy(y, k, 10, out, scratch)
print(written, [round(v, 4) for v in out])
```

Output:

```text
4 [0.6057, 3.703, 2.872, 2.8193]
```

- **Method:** It starts with the observations and repeats direct circular filtering with corrections made by multiplication.

### `upfirdn_len`
- **In plain words:** Tells you how many samples `upfirdn` writes.

- **Call:** `upfirdn_len(nx: "int", nh: "int", up: "int", down: "int") -> "int"` `float32` form: `upfirdn_len_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `nx` (int): nx; `nh` (int): nh; `up` (int): up; `down` (int): down
- **Result:** `int`. The output length, `ceil(((nx - 1) * up + nh) / down)` samples.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print(rc.upfirdn_len(3, 2, 2, 1))
```
Output:
```text
6
```
- **Method:** It counts the zero-stuffed convolution and keeps every `down`-th sample.

### `upfirdn`
- **In plain words:** Inserts zeros, filters, and keeps one sample in each group. Use it with a filter of your own.

- **Call:** `upfirdn(x: "Sequence[float]", h: "Sequence[float]", up: "int", down: "int") -> "list[float]"` `float32` form: `upfirdn_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `x` (Sequence[float], `U`): x; `h` (Sequence[float]): h; `up` (int): up; `down` (int): down
- **Result:** `list[float]`. The output samples in `U`.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print(rc.upfirdn([1.0, 2.0, 3.0], [1.0, 1.0], 2, 1))
```
Output:
```text
[1.0, 1.0, 2.0, 2.0, 3.0, 3.0]
```
- **Method:** It inserts `up - 1` zeros between samples, convolves with `h` and keeps every `down`-th value.

### `upfirdn_u`
- **In plain words:** Does the same as `upfirdn` and also gives the uncertainty of each output.

- **Call:** `upfirdn_u(x: "Sequence[float]", h: "Sequence[float]", up: "int", down: "int", std_dev: "float | Sequence[float]") -> "tuple[list[float], list[float]]"` `float32` form: `upfirdn_u_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `x` (Sequence[float], `U`): x; `h` (Sequence[float]): h; `up` (int): up; `down` (int): down; `std_dev` (float, Sequence[float]`): `U`; std dev
- **Result:** `tuple[list[float], list[float]]`. The output and its standard uncertainty, both in `U`.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print(rc.upfirdn_u([1.0, 2.0], [1.0, 1.0], 1, 1, 0.5))
```
Output:
```text
([1.0, 3.0, 2.0], [0.5, 0.7071067811865476, 0.5])
```
- **Method:** It adds the squared weights of the filter to the independent variances of the samples.

### `resample_poly_len`
- **In plain words:** Tells you how many samples the polyphase resampler writes.

- **Call:** `resample_poly_len(nx: "int", up: "int", down: "int") -> "int"` `float32` form: `resample_poly_len_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `nx` (int): nx; `up` (int): up; `down` (int): down
- **Result:** `int`. `ceil(nx * up / down)` samples.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print(rc.resample_poly_len(3, 2, 3))
```
Output:
```text
2
```
- **Method:** It reduces `up / down` by the gcd and rounds up.

### `kaiser_filter_len`
- **In plain words:** Tells you how many taps the designed low-pass filter has.

- **Call:** `kaiser_filter_len(up: "int", down: "int", half_width: "int") -> "int"` `float32` form: `kaiser_filter_len_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `up` (int): up; `down` (int): down; `half_width` (int): half width
- **Result:** `int`. `2 * half_width * max(up, down) + 1` taps after the ratio is reduced.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print(rc.kaiser_filter_len(3, 4, 3))
```
Output:
```text
25
```
- **Method:** It reduces the ratio and applies the length rule.

### `kaiser_lowpass`
- **In plain words:** Designs the low-pass filter that `resample_poly_kaiser` uses.

- **Call:** `kaiser_lowpass(up: "int", down: "int", half_width: "int", beta: "float") -> "list[float]"` `float32` form: `kaiser_lowpass_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `up` (int): up; `down` (int): down; `half_width` (int): half width; `beta` (int): beta
- **Result:** `list[float]`. The filter taps, with gain `up`.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print([round(v, 4) for v in rc.kaiser_lowpass(1, 2, 1, 5.0)])
```
Output:
```text
[0.0, 0.176, 0.5, 0.176, 0.0]
```
- **Method:** It multiplies a sinc by a Kaiser window of shape `beta`.

### `resample_poly`
- **In plain words:** Changes the sample rate by `up / down` with a filter of your own and keeps sample 0 at time 0.

- **Call:** `resample_poly(x: "Sequence[float]", up: "int", down: "int", h: "Sequence[float]") -> "list[float]"` `float32` form: `resample_poly_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `x` (Sequence[float], `U`): x; `up` (int): up; `down` (int): down; `h` (Sequence[float]): h
- **Result:** `list[float]`. The resampled samples in `U`.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print(rc.resample_poly([1.0, 2.0, 3.0], 1, 1, [1.0]))
```
Output:
```text
[1.0, 2.0, 3.0]
```
- **Method:** It runs `upfirdn` and removes the filter delay `(len(h) - 1) / 2`.

### `resample_poly_u`
- **In plain words:** Does the same as `resample_poly` and also gives the uncertainty of each output.

- **Call:** `resample_poly_u(x: "Sequence[float]", up: "int", down: "int", h: "Sequence[float]", std_dev: "float | Sequence[float]") -> "tuple[list[float], list[float]]"` `float32` form: `resample_poly_u_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `x` (Sequence[float], `U`): x; `up` (int): up; `down` (int): down; `h` (Sequence[float]): h; `std_dev` (float, Sequence[float]`): `U`; std dev
- **Result:** `tuple[list[float], list[float]]`. The samples and their standard uncertainty, both in `U`.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print(rc.resample_poly_u([1.0, 2.0], 1, 1, [1.0], 0.5))
```
Output:
```text
([1.0, 2.0], [0.5, 0.5])
```
- **Method:** It adds the squared filter weights to the independent variances.

### `resample_poly_kaiser`
- **In plain words:** Changes the sample rate by `up / down` with a Kaiser low-pass filter that the library designs. This is the plain call.

- **Call:** `resample_poly_kaiser(x: "Sequence[float]", up: "int", down: "int", half_width: "int", beta: "float") -> "tuple[list[float], list[float]]"` `float32` form: `resample_poly_kaiser_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `x` (Sequence[float], `U`): x; `up` (int): up; `down` (int): down; `half_width` (int): half width; `beta` (int): beta
- **Result:** `tuple[list[float], list[float]]`. The samples in `U` and the filter that was used.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
out, h = rc.resample_poly_kaiser([1.0, 2.0, 3.0, 4.0], 1, 1, 1, 5.0)
print([round(v, 4) for v in out], len(h))
```
Output:
```text
[1.0, 2.0, 3.0, 4.0] 3
```
- **Method:** It designs the filter as `kaiser_lowpass` does and then calls `resample_poly`.

### `resample_fourier`
- **In plain words:** Resamples a periodic signal to a new length.

- **Call:** `resample_fourier(x: "Sequence[float]", nout: "int") -> "list[float]"` `float32` form: `resample_fourier_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `x` (Sequence[float], `U`): x; `nout` (int, samples): nout
- **Result:** `list[float]`. `nout` samples in `U`.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print([round(v, 4) for v in rc.resample_fourier([1.0, 2.0, 3.0, 4.0], 4)])
```
Output:
```text
[1.0, 2.0, 3.0, 4.0]
```
- **Method:** It sums the Fourier terms of the signal at the new sample times.

### `resample_fourier_u`
- **In plain words:** Does the same as `resample_fourier` and also gives the uncertainty of each output.

- **Call:** `resample_fourier_u(x: "Sequence[float]", std_dev: "float | Sequence[float]", nout: "int") -> "tuple[list[float], list[float]]"` `float32` form: `resample_fourier_u_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `x` (Sequence[float], `U`): x; `std_dev` (float, Sequence[float]`): `U`; std dev; `nout` (int, samples): nout
- **Result:** `tuple[list[float], list[float]]`. The samples and their standard uncertainty, both in `U`.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
out, sd = rc.resample_fourier_u([1.0, 2.0, 3.0, 4.0], 0.5, 4)
print(len(out), len(sd))
```
Output:
```text
4 4
```
- **Method:** It adds the squared Fourier weights to the independent variances.

### `savgol_coeffs_work_len`
- **In plain words:** Tells you how many `f64` work values `savgol_coeffs` needs.

- **Call:** `savgol_coeffs_work_len(window: "int", degree: "int") -> "int"` `float32` form: `savgol_coeffs_work_len_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `window` (int, samples): window; `degree` (int): degree
- **Result:** `int`. `window + 6 * (degree + 1) - 1` doubles.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print(rc.savgol_coeffs_work_len(5, 2))
```
Output:
```text
23
```
- **Method:** It counts the normal-equation work space.

### `savgol_filter_work_len`
- **In plain words:** Tells you how many `f64` work values `savgol_filter` and `savgol_filter_u` need.

- **Call:** `savgol_filter_work_len(window: "int", degree: "int") -> "int"` `float32` form: `savgol_filter_work_len_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `window` (int, samples): window; `degree` (int): degree
- **Result:** `int`. `2 * window + 6 * (degree + 1)` doubles.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print(rc.savgol_filter_work_len(5, 2))
```
Output:
```text
28
```
- **Method:** It adds the window space to the coefficient work space.

### `savgol_coeffs`
- **In plain words:** Gives the weights of a Savitzky-Golay window, for smoothing or for a derivative.

- **Call:** `savgol_coeffs(window: "int", degree: "int", deriv: "int" = 0, delta: "float" = 1.0) -> "list[float]"` `float32` form: `savgol_coeffs_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `window` (int, samples): window; `degree` (int): degree; `deriv` (int): deriv (optional, default 0); `delta` (float, `U` step): delta (optional, default 1.0)
- **Result:** `list[float]`. `window` weights.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print([round(v, 4) for v in rc.savgol_coeffs(5, 2)])
```
Output:
```text
[-0.0857, 0.3429, 0.4857, 0.3429, -0.0857]
```
- **Method:** It solves the least-squares fit of a polynomial of `degree` and reads the `deriv`-th derivative at the window centre.

### `savgol_filter`
- **In plain words:** Smooths a signal, or takes its derivative, and keeps the height and width of peaks.

- **Call:** `savgol_filter(x: "Sequence[float]", window: "int", degree: "int", deriv: "int" = 0, delta: "float" = 1.0, edge: "str | int" = "reflect", cval: "float" = 0.0) -> "list[float]"` `float32` form: `savgol_filter_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `x` (Sequence[float], `U`): x; `window` (int, samples): window; `degree` (int): degree; `deriv` (int): deriv (optional, default 0); `delta` (float, `U` step): delta (optional, default 1.0); `edge` (str, int`): none; edge (optional, default 'reflect'); `cval` (float, `U`): cval (optional, default 0.0)
- **Result:** `list[float]`. `len(x)` samples in `U` (or `U` per `delta` to the power `deriv`).
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print([round(v, 4) for v in rc.savgol_filter([1.0, 2.0, 4.0, 3.0, 5.0], 5, 2)])
```
Output:
```text
[1.0, 2.3429, 3.1429, 3.9429, 4.5714]
```
- **Method:** It applies the weights of `savgol_coeffs`, with `edge` rules at the ends.

### `savgol_filter_u`
- **In plain words:** Does the same as `savgol_filter` and also gives the uncertainty of each output.

- **Call:** `savgol_filter_u(x: "Sequence[float]", window: "int", degree: "int", std_dev: "float | Sequence[float]", deriv: "int" = 0, delta: "float" = 1.0, edge: "str | int" = "reflect", cval: "float" = 0.0) -> "tuple[list[float], list[float]]"` `float32` form: `savgol_filter_u_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `x` (Sequence[float], `U`): x; `window` (int, samples): window; `degree` (int): degree; `std_dev` (float, Sequence[float]`): `U`; std dev; `deriv` (int): deriv (optional, default 0); `delta` (float, `U` step): delta (optional, default 1.0); `edge` (str, int`): none; edge (optional, default 'reflect'); `cval` (float, `U`): cval (optional, default 0.0)
- **Result:** `tuple[list[float], list[float]]`. The samples and their standard uncertainty.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
out, sd = rc.savgol_filter_u([1.0, 2.0, 4.0, 3.0, 5.0], 5, 2, 0.1)
print(all(0 < v < 0.1 for v in sd))
```
Output:
```text
True
```
- **Method:** It adds the squared weights to the independent variances.

### `gaussian_kernel_len`
- **In plain words:** Tells you how many taps a Gaussian kernel has.

- **Call:** `gaussian_kernel_len(sigma: "float", truncate: "float" = 4.0) -> "int"` `float32` form: `gaussian_kernel_len_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `sigma` (int, samples): sigma; `truncate` (float): truncate (optional, default 4.0)
- **Result:** `int`. `2 * floor(truncate * sigma + 0.5) + 1` taps.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print(rc.gaussian_kernel_len(1.0, 2.0))
```
Output:
```text
5
```
- **Method:** It rounds the half width `truncate * sigma`.

### `gaussian_kernel`
- **In plain words:** Gives the sampled Gaussian kernel or its first or second derivative.

- **Call:** `gaussian_kernel(sigma: "float", order: "int" = 0, truncate: "float" = 4.0) -> "list[float]"` `float32` form: `gaussian_kernel_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `sigma` (int, samples): sigma; `order` (int): order (optional, default 0); `truncate` (float): truncate (optional, default 4.0)
- **Result:** `list[float]`. The kernel taps; for order 0 they sum to 1.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print([round(v, 4) for v in rc.gaussian_kernel(1.0, 0, 2.0)])
```
Output:
```text
[0.0545, 0.2442, 0.4026, 0.2442, 0.0545]
```
- **Method:** It samples the Gaussian and scales the taps.

### `gaussian_filter_1d`
- **In plain words:** Blurs a signal with a Gaussian, or takes its smoothed derivative.

- **Call:** `gaussian_filter_1d(x: "Sequence[float]", sigma: "float", order: "int" = 0, truncate: "float" = 4.0, edge: "str | int" = "reflect", cval: "float" = 0.0) -> "list[float]"` `float32` form: `gaussian_filter_1d_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `x` (Sequence[float], `U`): x; `sigma` (int, samples): sigma; `order` (int): order (optional, default 0); `truncate` (float): truncate (optional, default 4.0); `edge` (str, int`): none; edge (optional, default 'reflect'); `cval` (float, `U`): cval (optional, default 0.0)
- **Result:** `list[float]`. `len(x)` samples in `U`.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print([round(v, 4) for v in rc.gaussian_filter_1d([1.0, 2.0, 3.0, 2.0, 1.0], 1.0, 0, 2.0)])
```
Output:
```text
[1.4077, 1.9455, 2.2936, 1.9455, 1.4077]
```
- **Method:** It builds the kernel and convolves it with the signal using `edge` rules.

### `gaussian_filter_1d_u`
- **In plain words:** Does the same as `gaussian_filter_1d` and also gives the uncertainty of each output.

- **Call:** `gaussian_filter_1d_u(x: "Sequence[float]", sigma: "float", std_dev: "float | Sequence[float]", order: "int" = 0, truncate: "float" = 4.0, edge: "str | int" = "reflect", cval: "float" = 0.0) -> "tuple[list[float], list[float]]"` `float32` form: `gaussian_filter_1d_u_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `x` (Sequence[float], `U`): x; `sigma` (int, samples): sigma; `std_dev` (float, Sequence[float]`): `U`; std dev; `order` (int): order (optional, default 0); `truncate` (float): truncate (optional, default 4.0); `edge` (str, int`): none; edge (optional, default 'reflect'); `cval` (float, `U`): cval (optional, default 0.0)
- **Result:** `tuple[list[float], list[float]]`. The samples and their standard uncertainty.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
out, sd = rc.gaussian_filter_1d_u([1.0, 2.0, 3.0, 2.0, 1.0], 1.0, 0.1, 0, 2.0)
print(all(0 < v < 0.1 for v in sd))
```
Output:
```text
True
```
- **Method:** It adds the squared kernel weights to the independent variances.

### `gaussian_filter_2d`
- **In plain words:** Blurs an image with a Gaussian, or takes a smoothed derivative along one axis.

- **Call:** `gaussian_filter_2d(x: "Sequence[float]", shape: "Sequence[int]", sigma: "Sequence[float]", order: "Sequence[int] | None" = None, truncate: "float" = 4.0, edge: "str | int" = "reflect", cval: "float" = 0.0) -> "list[float]"` `float32` form: `gaussian_filter_2d_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `x` (Sequence[float], `U`): x; `shape` (Sequence[int]): shape; `sigma` (int, samples): sigma; `order` (float): order (optional, default None); `truncate` (float): truncate (optional, default 4.0); `edge` (str, int`): none; edge (optional, default 'reflect'); `cval` (float, `U`): cval (optional, default 0.0)
- **Result:** `list[float]`. The smoothed array, row-major.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print([round(v, 4) for v in rc.gaussian_filter_2d([1.0] * 12, [3, 4], [1.0, 1.0], None, 2.0)])
```
Output:
```text
[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0]
```
- **Method:** It filters each axis in turn with a 1-D Gaussian.

### `gaussian_filter_3d`
- **In plain words:** Blurs a volume with a Gaussian, or takes a smoothed derivative along one axis.

- **Call:** `gaussian_filter_3d(x: "Sequence[float]", shape: "Sequence[int]", sigma: "Sequence[float]", order: "Sequence[int] | None" = None, truncate: "float" = 4.0, edge: "str | int" = "reflect", cval: "float" = 0.0) -> "list[float]"` `float32` form: `gaussian_filter_3d_f32` (same arguments, `array.array("f")` buffers).
- **Inputs:** `x` (Sequence[float], `U`): x; `shape` (Sequence[int]): shape; `sigma` (int, samples): sigma; `order` (float): order (optional, default None); `truncate` (float): truncate (optional, default 4.0); `edge` (str, int`): none; edge (optional, default 'reflect'); `cval` (float, `U`): cval (optional, default 0.0)
- **Result:** `list[float]`. The smoothed array, row-major.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range, a signal is empty or an uncertainty is negative; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): a length is too large; use shorter inputs.
- **Example:**
```python
import pyrmathconv as rc
print([round(v, 4) for v in rc.gaussian_filter_3d([1.0] * 12, [2, 3, 2], [1.0] * 3, None, 2.0)])
```
Output:
```text
[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0]
```
- **Method:** It filters each axis in turn with a 1-D Gaussian.

### `baseline_asls_work_len`
- **In plain words:** Tells you how many `f64` work values `baseline_asls` needs.

- **Call:** `baseline_asls_work_len(n: int) -> "int"` `float32` form: `baseline_asls_work_len_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** `n` (int, samples): the number of samples.
- **Result:** `int`.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
print(rc.baseline_asls_work_len(100))
```
Output:
```text
600
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `find_peaks_work_len`
- **In plain words:** Tells you how many `usize` work values `find_peaks` needs.

- **Call:** `find_peaks_work_len(n: int) -> "int"` `float32` form: `find_peaks_work_len_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** `n` (int, samples): the number of samples.
- **Result:** `int`. The number of work values.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
print(rc.find_peaks_work_len(100))
```
Output:
```text
200
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `baseline_two_ranges`
- **In plain words:** Draws the best straight line through two stretches of the curve that hold no peak, and subtracts it.

- **Call:** `baseline_two_ranges(x: Sequence[float], y: Sequence[float], left: Sequence[float], right: Sequence[float]) -> "tuple[list[float], list[float]]"` `float32` form: `baseline_two_ranges_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** `x` and `y` (Sequence[float]): samples of the same length; `left` and `right` (Sequence[float]): `low` and `high` of a range in the unit of `x`.
- **Result:** `tuple`: the baseline and the corrected curve (`y` minus baseline), in the unit of `y`.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
x = [0.0, 1, 2, 3, 4, 5]
y = [1.0, 2, 3, 9, 5, 6]
base, corr = rc.baseline_two_ranges(x, y, [0, 2], [4, 5])
print(corr[3], corr[0])
```
Output:
```text
5.0 0.0
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `baseline_polynomial`
- **In plain words:** Fits a low-degree polynomial under the curve, ignoring points that stick up into peaks, and subtracts it.

- **Call:** `baseline_polynomial(x: Sequence[float], y: Sequence[float], degree: int, clips: int = 0) -> "tuple[list[float], list[float]]"` `float32` form: `baseline_polynomial_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** `x` and `y` (Sequence[float]): samples; `degree` (int): 0 to 8; `clips` (int, optional, default 0): rounds of clipping.
- **Result:** `tuple`: the baseline and the corrected curve, in the unit of `y`.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
x = [0.0, 1, 2, 3, 4, 5]
y = [1.0, 3, 5, 7, 9, 11]
base, corr = rc.baseline_polynomial(x, y, 1)
print([round(v, 6) for v in corr])
```
Output:
```text
[0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `baseline_asls`
- **In plain words:** Finds a smooth baseline that stays under the peaks, and subtracts it.

- **Call:** `baseline_asls(y: Sequence[float], lam: float, p: float, max_iter: int = 20, tol: float = 1e-6) -> "tuple[list[float], list[float], int]"` `float32` form: `baseline_asls_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** `y` (Sequence[float]): samples; `lam` (float): smoothness; `p` (float): weight above the baseline, in (0, 1); `max_iter` (int, optional); `tol` (float, optional).
- **Result:** `tuple`: the baseline, the corrected curve and the number of solves. `NoValueError` when it does not converge.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
y = [1.0, 1, 1, 1, 6, 1, 1, 1, 1]
base, corr, solves = rc.baseline_asls(y, 100.0, 0.01, 50, 1e-6)
print(corr[4] > 3.0)
```
Output:
```text
True
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `baseline_blank`
- **In plain words:** Subtracts a curve measured without the sample, times a scale factor.

- **Call:** `baseline_blank(y: Sequence[float], blank: Sequence[float], scale: float = 1.0) -> "tuple[list[float], list[float]]"` `float32` form: `baseline_blank_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** `y` and `blank` (Sequence[float]): samples of the same length; `scale` (float, optional, default 1.0).
- **Result:** `tuple`: the baseline (`scale` times `blank`) and the corrected curve.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
base, corr = rc.baseline_blank([3.0, 4, 5, 6], [1.0, 1, 2, 2], 2.0)
print(corr)
```
Output:
```text
[1.0, 2.0, 1.0, 2.0]
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `baseline_blank_u`
- **In plain words:** Does the same as `baseline_blank` and also gives the uncertainty of each corrected value.

- **Call:** `baseline_blank_u(y: Sequence[float], blank: Sequence[float], scale: float, std_y: Sequence[float], std_blank: Sequence[float]) -> "tuple[list[float], list[float], list[float]]"` `float32` form: `baseline_blank_u_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** As `baseline_blank`, with `std_y` and `std_blank`, the standard uncertainties.
- **Result:** `tuple`: the baseline, the corrected curve and the standard uncertainty of each corrected value.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
base, corr, sd = rc.baseline_blank_u([3.0, 4], [1.0, 1], 2.0, [0.3, 0.3], [0.1, 0.1])
print(corr[0], round(sd[0], 4))
```
Output:
```text
1.0 0.3606
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `find_peaks`
- **In plain words:** Finds the peaks of a curve and measures position, height, prominence, bases and width.

- **Call:** `find_peaks(x: Sequence[float], y: Sequence[float], min_height: float | None = None, min_prominence: float | None = None, min_distance: float | None = None, min_width: float | None = None, width_fraction: float = 0.5) -> "list[Peak]"` `float32` form: `find_peaks_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** `x` and `y` (Sequence[float]): samples; `min_height`, `min_prominence`, `min_distance`, `min_width` (float or None, optional): limits; `width_fraction` (float, default 0.5): 0 to 1.
- **Result:** `list[Peak]`: each `Peak` holds `index`, `position`, `height`, `fit_height`, `prominence`, `left_base`, `right_base`, `width`, `left_x` and `right_x`.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
x = [float(i) for i in range(17)]
y = [0.0, 1, 2, 3, 4, 3, 2, 1, 0, 1, 2, 3, 4, 3, 2, 1, 0]
a, b = rc.find_peaks(x, y)
print(len(rc.find_peaks(x, y)), a.index, a.height, a.width)
```
Output:
```text
2 4 4.0 4.0
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `peak_area`
- **In plain words:** Gives the area under the curve between two axis values.

- **Call:** `peak_area(x: Sequence[float], y: Sequence[float], lo: float, hi: float) -> "float"` `float32` form: `peak_area_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** `x` and `y` (Sequence[float]): samples; `lo` and `hi` (float): limits in the unit of `x`.
- **Result:** `float`. The area, in the unit of `x` times the unit of `y`.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
print(rc.peak_area([0.0, 1, 2, 3, 4, 5, 6, 7, 8], [0.0, 1, 2, 3, 4, 3, 2, 1, 0], 0.0, 8.0))
```
Output:
```text
16.0
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `peak_area_baseline`
- **In plain words:** Gives the area of a peak above the straight line between its two limits.

- **Call:** `peak_area_baseline(x: Sequence[float], y: Sequence[float], lo: float, hi: float) -> "float"` `float32` form: `peak_area_baseline_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** `x` and `y` (Sequence[float]): samples; `lo` and `hi` (float): limits in the unit of `x`.
- **Result:** `float`. The area above the chord.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
print(rc.peak_area_baseline([0.0, 1, 2, 3, 4, 5, 6, 7, 8], [1.0, 2, 3, 4, 5, 4, 3, 2, 1], 0.0, 8.0))
```
Output:
```text
16.0
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `peak_area_u`
- **In plain words:** Does the same as `peak_area` and also gives the uncertainty of the area.

- **Call:** `peak_area_u(x: Sequence[float], y: Sequence[float], std_y: Sequence[float], lo: float, hi: float) -> "tuple[float, float]"` `float32` form: `peak_area_u_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** As `peak_area`, with `std_y`, the standard uncertainty of each `y`.
- **Result:** `tuple`: the area and its standard uncertainty.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
area, sd = rc.peak_area_u([0.0, 1, 2], [1.0, 1, 1], [0.1, 0.1, 0.1], 0.0, 2.0)
print(area, round(sd, 4))
```
Output:
```text
2.0 0.1225
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `peak_area_baseline_u`
- **In plain words:** Does the same as `peak_area_baseline` and also gives the uncertainty of the area.

- **Call:** `peak_area_baseline_u(x: Sequence[float], y: Sequence[float], std_y: Sequence[float], lo: float, hi: float) -> "tuple[float, float]"` `float32` form: `peak_area_baseline_u_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** As `peak_area_baseline`, with `std_y`.
- **Result:** `tuple`: the area and its standard uncertainty.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
area, sd = rc.peak_area_baseline_u([0.0, 1, 2], [0.0, 2, 0], [0.1, 0.1, 0.1], 0.0, 2.0)
print(area, sd > 0)
```
Output:
```text
2.0 True
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `peak_resolution`
- **In plain words:** Tells how well two neighbour peaks are separated.

- **Call:** `peak_resolution(a: Peak, b: Peak) -> "float"` `float32` form: `peak_resolution_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** `a` and `b` (Peak): peaks from `find_peaks`.
- **Result:** `float`. The resolution; it has no unit.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
x = [float(i) for i in range(17)]
y = [0.0, 1, 2, 3, 4, 3, 2, 1, 0, 1, 2, 3, 4, 3, 2, 1, 0]
a, b = rc.find_peaks(x, y)
print(rc.peak_resolution(a, b))
```
Output:
```text
2.0
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `peak_resolution_u`
- **In plain words:** Does the same as `peak_resolution` and also gives the uncertainty of `R`.

- **Call:** `peak_resolution_u(a: Peak, b: Peak, std_position: Sequence[float], std_width: Sequence[float]) -> "tuple[float, float]"` `float32` form: `peak_resolution_u_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** As `peak_resolution`, with `std_position` and `std_width`, two values each.
- **Result:** `tuple`: the resolution and its standard uncertainty.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
x = [float(i) for i in range(17)]
y = [0.0, 1, 2, 3, 4, 3, 2, 1, 0, 1, 2, 3, 4, 3, 2, 1, 0]
a, b = rc.find_peaks(x, y)
r, sd = rc.peak_resolution_u(a, b, [0.1, 0.1], [0.2, 0.2])
print(r, sd > 0)
```
Output:
```text
2.0 True
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `noise_std`
- **In plain words:** Measures the noise of a stretch of the curve that holds no peak.

- **Call:** `noise_std(y: Sequence[float]) -> "float"` `float32` form: `noise_std_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** `y` (Sequence[float]): samples of a curve with no peak.
- **Result:** `float`. The noise, in the unit of `y`.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
print(rc.noise_std([1.0, 2, 1, 2, 1, 2]) > 0)
```
Output:
```text
True
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `peak_snr`
- **In plain words:** Gives the signal-to-noise ratio of a peak.

- **Call:** `peak_snr(peak: Peak, noise: float) -> "float"` `float32` form: `peak_snr_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** `peak` (Peak) and `noise` (float, more than 0).
- **Result:** `float`. The prominence divided by `noise`.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
x = [float(i) for i in range(17)]
y = [0.0, 1, 2, 3, 4, 3, 2, 1, 0, 1, 2, 3, 4, 3, 2, 1, 0]
a, b = rc.find_peaks(x, y)
print(rc.peak_snr(a, 0.5))
```
Output:
```text
8.0
```
- **Method:** The same Rust code as the C library, called through the C interface.

### `peak_snr_u`
- **In plain words:** Does the same as `peak_snr` and also gives the uncertainty of the ratio.

- **Call:** `peak_snr_u(peak: Peak, noise: float, std_prominence: float, std_noise: float) -> "tuple[float, float]"` `float32` form: `peak_snr_u_f32` (same arguments, `array.array("f")` buffers)
- **Inputs:** As `peak_snr`, with `std_prominence` and `std_noise`.
- **Result:** `tuple`: the ratio and its standard uncertainty.
- **Errors:** `InvalidInputError` (a `ValueError`): an argument is out of range or the lengths differ; fix the argument `error.name` names. `NoValueError` (an `ArithmeticError`): the result does not exist; use other inputs.
- **Example:**
```python
import pyrmathconv as rc
x = [float(i) for i in range(17)]
y = [0.0, 1, 2, 3, 4, 3, 2, 1, 0, 1, 2, 3, 4, 3, 2, 1, 0]
a, b = rc.find_peaks(x, y)
snr, sd = rc.peak_snr_u(a, 0.5, 0.1, 0.05)
print(snr, sd > 0)
```
Output:
```text
8.0 True
```
- **Method:** The same Rust code as the C library, called through the C interface.


### `method_cost`

- **In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

- **Call:** `method_cost(method: int, nx: int, nk: int, complex: bool) -> int`

- **Float32 form:** `method_cost_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `method` | `int` | none | `Direct`, `Fft`, or `OverlapAdd` | none |
| `nx` | `int` | samples | signal length in samples | 1 to the largest length of the machine |
| `nk` | `int` | samples | kernel length in samples | 1 to the largest length of the machine |
| `complex` | `bool` | none | true for complex samples, false for real samples | none |

- **Result:** `int`. Returns an estimated real-operation count, capped at the largest length of the machine; it is not a time in seconds.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: Direct counts saturate without failure. Correct the argument that `error.name` names.
  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

for method in rc.Method:
    print(method.name, rc.method_cost(method, 1000, 31, False))
```

Output:

```text
DIRECT 62000
FFT 350208
OVERLAP_ADD 120320
```

- **Method:** It counts operations with a fixed cost model.

### `choose_method`

- **In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

- **Call:** `choose_method(nx: int, nk: int, complex: bool, finite: bool) -> int`

- **Float32 form:** `choose_method_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nx` | `int` | samples | signal length in samples | 1 to the largest length of the machine |
| `nk` | `int` | samples | kernel length in samples | 1 to the largest length of the machine |
| `complex` | `bool` | none | true for complex samples, false for real samples | none |
| `finite` | `bool` | none | true only when all input samples are finite | none |

- **Result:** `int`. Returns `Direct`, `Fft`, or `OverlapAdd`; ties prefer them in that order. A false `finite` selects `Direct`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: Either input length is zero; unavailable transform sizes are skipped. Correct the argument that `error.name` names.

- **Example:**

```python
from array import array

import pyrmathconv as rc

method = rc.choose_method(1000, 31, False, True)
print(rc.Method(method).name)
```

Output:

```text
DIRECT
```

- **Method:** It compares fixed operation estimates and chooses the least cost.

### `output_len`

- **In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

- **Call:** `output_len(nx: int, nk: int, mode: int) -> int`

- **Float32 form:** `output_len_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nx` | `int` | samples | signal length in samples | 1 to the largest length of the machine |
| `nk` | `int` | samples | kernel length in samples | 1 to the largest length of the machine |
| `mode` | `int` | none | `Mode.FULL`, `Mode.SAME`, or `Mode.VALID` | `Mode.VALID` requires `nk <= nx` |

- **Result:** `int`. Returns a sample count: `nx + nk - 1` for `Mode.FULL`, `nx` for `Mode.SAME`, or `nx - nk + 1` for `Mode.VALID`.

- **Errors:**

  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

for mode in rc.Mode:
    print(mode.name, rc.output_len(1000, 31, mode))
```

Output:

```text
FULL 1030
SAME 1000
VALID 970
```

- **Method:** It selects the requested output window with checked integer arithmetic.

### `fft_len`

- **In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

- **Call:** `fft_len(nx: int, nk: int) -> int`

- **Float32 form:** `fft_len_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nx` | `int` | samples | signal length in samples | 1 to the largest length of the machine |
| `nk` | `int` | samples | kernel length in samples | 1 to the largest length of the machine |

- **Result:** `int`. Returns the smallest power of two at least `nx + nk - 1`, in samples.

- **Errors:**

  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

print(rc.fft_len(1000, 31))
```

Output:

```text
2048
```

- **Method:** It rounds the full output length up to a power of two.

### `fft_scratch_len`

- **In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

- **Call:** `fft_scratch_len(nx: int, nk: int) -> int`

- **Float32 form:** `fft_scratch_len_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nx` | `int` | samples | signal length in samples | 1 to the largest length of the machine |
| `nk` | `int` | samples | kernel length in samples | 1 to the largest length of the machine |

- **Result:** `int`. Returns `2 * L + L / 2` complex elements, where `L = fft_len(nx, nk)`.

- **Errors:**

  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

print(rc.fft_scratch_len(1000, 31))
```

Output:

```text
5120
```

- **Method:** It counts two transform buffers and their shared rotation factors.

### `oa_block_len`

- **In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

- **Call:** `oa_block_len(nx: int, nk: int) -> int`

- **Float32 form:** `oa_block_len_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nx` | `int` | samples | signal length in samples | 1 to the largest length of the machine |
| `nk` | `int` | samples | kernel length in samples | 1 to the largest length of the machine |

- **Result:** `int`. Returns an FFT length `N` in samples. It is the smaller of `fft_len(nx, nk)` and the next power of two at least `8 * nk`; if the latter cannot fit, it uses the full FFT length. Each block holds `N - nk + 1` input samples.

- **Errors:**

  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

print(rc.oa_block_len(1000, 31))
```

Output:

```text
256
```

- **Method:** It chooses a power-of-two transform length from the kernel size and full length.

### `oa_scratch_len`

- **In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

- **Call:** `oa_scratch_len(nx: int, nk: int) -> int`

- **Float32 form:** `oa_scratch_len_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nx` | `int` | samples | signal length in samples | 1 to the largest length of the machine |
| `nk` | `int` | samples | kernel length in samples | 1 to the largest length of the machine |

- **Result:** `int`. Returns `2 * N + N / 2` complex elements, where `N = oa_block_len(nx, nk)`.

- **Errors:**

  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

print(rc.oa_scratch_len(1000, 31))
```

Output:

```text
640
```

- **Method:** It counts the overlap-add transform buffers and rotation factors.

### `stream_scratch_len`

- **In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

- **Call:** `stream_scratch_len(nk: int, block: int) -> int`

- **Float32 form:** `stream_scratch_len_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nk` | `int` | samples | kernel length in samples | at least 1 |
| `block` | `int` | samples | maximum group length in samples | at least 1 |

- **Result:** `int`. Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`.

- **Errors:**

  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

print(rc.stream_scratch_len(31, 256))
```

Output:

```text
1280
```

- **Method:** It rounds the combined group and history length up and counts transform work space.

### `wiener_scratch_len`

- **In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

- **Call:** `wiener_scratch_len(ny: int) -> int`

- **Float32 form:** `wiener_scratch_len_f32` takes the same arguments. Use `array.array("f")` buffers.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ny` | `int` | samples | observed signal length in samples | a nonzero power of two |

- **Result:** `int`. Returns `2 * ny + ny / 2` complex elements.

- **Errors:**

  - `NoValueError` (also an `ArithmeticError`). Cause: a required length is too large to count. Use shorter inputs.

- **Example:**

```python
from array import array

import pyrmathconv as rc

print(rc.wiener_scratch_len(1024))
```

Output:

```text
2560
```

- **Method:** It counts two transform buffers and rotation factors.

### Types of the package

- `Mode`: an `IntEnum` with `FULL` (0), `SAME` (1) and `VALID` (2).
  `FULL` keeps all `len(x) + len(k) - 1` outputs. `SAME` keeps `len(x)` outputs.
  `VALID` keeps the `len(x) - len(k) + 1` outputs where the whole kernel fits in the signal.
- `Method`: an `IntEnum` with `DIRECT` (0), `FFT` (1) and `OVERLAP_ADD` (2).
- `Complex`: a complex sample with the fields `re` (real part) and `im` (imaginary part).
- `__version__`: the version text of the compiled library.

Not in this language: `OverlapSave::new`, `OverlapSave::process`, `OverlapSave::flush`, `DirectFir::new`, `DirectFir::process`, `DirectFir::flush`, `Complex::new`, `Complex::conj`, `Complex::scale`, `Complex::norm_sqr`, `Complex::abs`, `Complex::is_finite`, `Float::from_f64`, `Float::to_f64`, `Float::abs`, `Float::sqrt`, `Float::hypot`, `Float::is_finite`, `Sample::conj`, `Sample::to_complex`, `Sample::from_complex`, `Sample::scale`, `Sample::modulus`, `Sample::is_finite`

### `u_work_len`

**In plain words:** Gives the size of the work space that the `_u` functions need.

**Call:** `u_work_len(nx, nk, mode)`

`u_work_len_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** An element count (unitless).

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.u_work_len(len(x), len(k), rc.Mode.FULL)
print(result)
```

Output:

```text
17
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `output_len_3d`

**In plain words:** Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.

**Call:** `output_len_3d(shape, k_shape, mode)`

`output_len_3d_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** An element count (unitless).

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.output_len_3d((1, 1, 4), (1, 1, 2), rc.Mode.FULL)
print(result)
```

Output:

```text
5
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `u3_work_len`

**In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

**Call:** `u3_work_len(shape, k_shape, mode)`

`u3_work_len_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** An element count (unitless).

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.u3_work_len((1, 1, 4), (1, 1, 2), rc.Mode.FULL)
print(result)
```

Output:

```text
17
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `circular_convolve_3d`

**In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

**Call:** `circular_convolve_3d(x, shape, k, k_shape, out)`

`circular_convolve_3d_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** The count written; output and standard uncertainty have product units.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.circular_convolve_3d(x, (1, 1, 4), k, (1, 1, 2), out)
print(result)
```

Output:

```text
4
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `convolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `convolve_u(x, k, std_dev, std_dev_k, mode, out_std, work, out)`

`convolve_u_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** The count written; output and standard uncertainty have product units.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.convolve_u(x, k, 0.1, 0.2, rc.Mode.FULL, std_out, work, out)
print(result)
```

Output:

```text
5
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `correlate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `correlate_u(x, k, std_dev, std_dev_k, mode, out_std, work, out)`

`correlate_u_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** The count written; output and standard uncertainty have product units.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.correlate_u(x, k, 0.1, 0.2, rc.Mode.FULL, std_out, work, out)
print(result)
```

Output:

```text
5
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `fftconvolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `fftconvolve_u(x, k, std_dev, std_dev_k, mode, out_std, work, out, scratch)`

`fftconvolve_u_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** The count written; output and standard uncertainty have product units.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.fftconvolve_u(x, k, 0.1, 0.2, rc.Mode.FULL, std_out, work, out, scratch)
print(result)
```

Output:

```text
5
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `fftcorrelate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `fftcorrelate_u(x, k, std_dev, std_dev_k, mode, out_std, work, out, scratch)`

`fftcorrelate_u_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** The count written; output and standard uncertainty have product units.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.fftcorrelate_u(x, k, 0.1, 0.2, rc.Mode.FULL, std_out, work, out, scratch)
print(result)
```

Output:

```text
5
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `oaconvolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `oaconvolve_u(x, k, std_dev, std_dev_k, mode, out_std, work, out, scratch)`

`oaconvolve_u_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** The count written; output and standard uncertainty have product units.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.oaconvolve_u(x, k, 0.1, 0.2, rc.Mode.FULL, std_out, work, out, scratch)
print(result)
```

Output:

```text
5
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `oacorrelate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `oacorrelate_u(x, k, std_dev, std_dev_k, mode, out_std, work, out, scratch)`

`oacorrelate_u_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** The count written; output and standard uncertainty have product units.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.oacorrelate_u(x, k, 0.1, 0.2, rc.Mode.FULL, std_out, work, out, scratch)
print(result)
```

Output:

```text
5
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `circular_convolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `circular_convolve_u(x, k, std_dev, std_dev_k, out_std, work, out)`

`circular_convolve_u_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** The count written; output and standard uncertainty have product units.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.circular_convolve_u(x, k, 0.1, 0.2, std_out, work, out)
print(result)
```

Output:

```text
4
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `circular_correlate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `circular_correlate_u(x, k, std_dev, std_dev_k, out_std, work, out)`

`circular_correlate_u_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** The count written; output and standard uncertainty have product units.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.circular_correlate_u(x, k, 0.1, 0.2, std_out, work, out)
print(result)
```

Output:

```text
4
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `convolve_3d_u`

**In plain words:** Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when each sample has a known uncertainty.

**Call:** `convolve_3d_u(x, shape, k, k_shape, std_dev, std_dev_k, mode, out_std, work, out)`

`convolve_3d_u_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** The count written; output and standard uncertainty have product units.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.convolve_3d_u(x, (1, 1, 4), k, (1, 1, 2), 0.1, 0.2, rc.Mode.FULL, std_out, work, out)
print(result)
```

Output:

```text
5
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `wiener_deconvolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `wiener_deconvolve_u(y, k, snr, std_dev, out_std, work, out, scratch)`

`wiener_deconvolve_u_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** The count written; output and standard uncertainty have product units.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.wiener_deconvolve_u(x, k, 10., 0.1, std_out, work, out, scratch)
print(result)
```

Output:

```text
4
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `wiener_deconvolve_nsr_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `wiener_deconvolve_nsr_u(y, k, nsr, std_dev, out_std, work, out, scratch)`

`wiener_deconvolve_nsr_u_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** The count written; output and standard uncertainty have product units.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.wiener_deconvolve_nsr_u(x, k, [0.1] * len(x), 0.1, std_out, work, out, scratch)
print(result)
```

Output:

```text
4
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `tikhonov_lcurve_u`

**In plain words:** Does the same as `tikhonov_lcurve` and also tells you how uncertain each estimated sample is. Use it when each observation has a known uncertainty.

**Call:** `tikhonov_lcurve_u(y, k, std_dev, out_std, work, out, scratch)`

`tikhonov_lcurve_u_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** Selected strength in squared kernel units; writes recovered measurements.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.tikhonov_lcurve_u(x, k, 0.1, std_out, work, out, scratch)
print(result > 0)
```

Output:

```text
True
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `exact_scratch_len`

**In plain words:** Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.

**Call:** `exact_scratch_len(nx: 'object', nk: 'object') -> 'object'`

This integer-only function has no float32 form.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** An element count (unitless).

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
import pyrmathconv as rc
print(rc.exact_scratch_len(4, 2) > 0)
```

Output:

```text
True
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `convolve_exact`

**In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

**Call:** `convolve_exact(x: 'object', k: 'object') -> 'object'`

This integer-only function has no float32 form.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** A Python integer list in product units.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
import pyrmathconv as rc
print(rc.convolve_exact([1, 2], [3]))
```

Output:

```text
[3, 6]
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `tikhonov_gcv_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `tikhonov_gcv_u(*args: 'object', _single: 'object' = False, **kwargs: 'object') -> 'object'`

`tikhonov_gcv_u_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** The score and its standard uncertainty in squared measurement units.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
score, sd = rc.tikhonov_gcv_u(x, k, .1, .1, work, scratch)
print(score > 0, sd >= 0)
```

Output:

```text
True True
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `convolve_3d`

**In plain words:** Filters a block of values in three directions. Use it for a volume of measurements.

**Call:** `convolve_3d(x, shape, k, k_shape, mode, out, *, std_dev=None, std_dev_k=None)`

`convolve_3d_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** The count written; output and standard uncertainty have product units.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.convolve_3d(x, (1, 1, 4), k, (1, 1, 2), rc.Mode.FULL, out)
print(result)
```

Output:

```text
5
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

### `tikhonov_lcurve`

**In plain words:** Estimates a record before a known filter blurred it, and picks the smoothing strength itself. Use it when you have no good value for the strength.

**Call:** `tikhonov_lcurve(y, k, out, scratch, *, std_dev=None, std_dev_k=None)`

`tikhonov_lcurve_f32` uses the same arguments with float32 buffers.

**Inputs:** Signal and kernel samples, modes, shapes and caller buffers follow the [transform reference](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/python.md). Standard uncertainties are finite, nonnegative scalars or sequences in sample units.

**Result:** Selected strength in squared kernel units; writes recovered measurements.

**Errors:** Invalid sizes, shapes or uncertainties raise a named input error; overflowing lengths have no value.

**Example:**

```python
from array import array
import pyrmathconv as rc

x, k = [1., 2., 3., 1.], [1., .25]
out = array('d', [0.]) * 8
std_out = array('d', [0.]) * 8
work = array('d', [0.]) * 128
scratch = array('d', [0.]) * 128
result = rc.tikhonov_lcurve(x, k, out, scratch)
print(result > 0)
```

Output:

```text
True
```

**Method:** Calls the C ABI; the transform reference specifies propagation and independence assumptions.

## Errors

A failed call raises an exception. Use `try` and `except` to catch it.

```python
import pyrmathconv as rc

try:
    rc.output_len(2, 4, rc.Mode.VALID)
except rc.ConvError as error:
    print(type(error).__name__, error.status, error.kind, error.kind_name)
    print(error.name, error.position, error.reason)
    print(error.expected, error.found, error.index)
except OSError as error:
    print("library problem:", error)
```

Output:

```text
InvalidInputError 513 1 invalid_input
nk 1 mode valid needs nk <= nx
None None None
```

| Class | Also a | Meaning |
| --- | --- | --- |
| `ConvError` | `Exception` | The base class of the errors of a failed call |
| `InvalidInputError` | `ValueError` | Kind 1: an argument is not valid. `name` names it. |
| `NoValueError` | `ArithmeticError` | Kind 2: a required length is too large to count |
| `NullPointerError` | `ValueError` | Kind 3: a required buffer is missing |
| `PanicError` | `RuntimeError` | Kind 4: the library stopped on an internal fault |
| `UnknownConvError` | `ConvError` | Kind 5 or any other kind |
| `LibraryNotFoundError` | `OSError` | The compiled library is not found when you import the package |

An error has these attributes:

- `status`: the code of the failed call.
- `kind` and `kind_name`: the class of the failure, as a number and as a name.
- `name`: the argument that failed. `reason`: the cause in words.
- `position`: the place of the argument in the call, or `None`.
- `expected`, `found`, `index`, `expected_value` and `found_value`: `None` when the library did not set them.

How the package finds the library is in the [Python document](https://github.com/ricemath/ricemath-conv/blob/main/docs/python.md).

## Number types

- Input samples are sequences of numbers, such as a `list` or an `array.array`.
- Output, scratch, history and lane buffers are writable buffers of the same sample type:
  `array.array("d")` for float64 and `array.array("f")` for float32.
- A function with a `_f32` name uses float32. The other functions use float64.
- A function that writes samples returns the number of values it wrote. Other values in the buffer stay as they were.
- A length function returns the length as an `int`.
- A scratch length counts complex elements. A complex element is two numbers, so give a buffer of
  twice that many floats, as the examples do.

## Accuracy

The package gives the results of the Rust core. It does not change them. The
[validation report](https://github.com/ricemath/ricemath-conv/blob/main/docs/validation-report.json) lists what was compared:

- The test rows of each function that has reference rows, and the rows where the call must fail with the right error.
- The comparisons with SciPy and NumPy, two well-known Python packages for signal work.
- Reference values come from high-precision sums (50 digits for direct sums, 60 digits for Wiener sums).

The report gives the largest error of each function in units. One unit is the machine epsilon (the smallest relative step
of the number type) times the size of the values. This is a count of units, not a percentage. For a function that the test compares with an absolute tolerance, the unit is that tolerance, so 1 is the limit.



Reason: this language page does not wrap the exact-integer, three-dimensional and L-curve functions yet; they exist in the Rust library only.

## Release notes

Newest first. This list shows only changes that a Python user sees.

### Python 0.1.2 — 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Python 0.1.1 — 2026-12-13

- Install the Python package as `pyrmathconv` from PyPI.
- Filter signals, find pattern matches, and estimate a signal before filtering through the C library.
- Use real or complex samples. Supply Python lists or compatible arrays.
- See [the Python guide](https://github.com/ricemath/ricemath-conv/blob/main/docs/python.md) for use and error handling.


The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-conv/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-conv/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

## Number types

The same Python name chooses a form from its real inputs. Python `float` values
use the usual double precision call, with the same result bits. Integer controls
such as a window size do not select a form. `bool` is refused as a real input.
Existing explicit `_f32` names remain available.

```python
>>> from fractions import Fraction
>>> import pyrmathconv as conv
>>> conv.gaussian_kernel_len(2.0, 4.0)  # float
17
>>> conv.gaussian_kernel_len(2, 4)  # checked integer
17
>>> conv.gaussian_kernel_len(Fraction(3, 2), Fraction(2))  # ratio
7
>>> import numpy as np
>>> conv.gaussian_kernel_len(np.float32(2), np.float32(4))  # single precision
17
```

When all supplied real inputs are `numpy.float32`, the call uses single precision;
omitted defaults follow that choice. Importing this package does not import numpy.
For lists, every real element participates in this choice. A mixture with ordinary
floats uses double precision. An integer must convert to float without losing a bit:
`2**53 + 1` raises an error, including beside a float. Finite values outside the
single precision range raise an error in an explicit `_f32` call.

`gaussian_kernel_len` accepts integers and `fractions.Fraction` inputs through the
C ratio form. Its ratio fields must fit signed 64-bit integers, and each field must
convert to double without losing a bit. A zero denominator is rejected by `Fraction`
before a call. A float beside a Fraction selects the usual double precision form.
This form has a rounded, integer length result. The current list has no exact ratio
result for this binding; an exact ratio result, when available, is a `Fraction`.

`find_peaks`, `peak_area`, `peak_area_baseline`, `noise_std`, and `peak_snr` have
no ratio or integer form: their list or structure arguments have no conversion
workspace in the existing C ABI. Their normal float and explicit single precision
forms remain available. Integers in their usual real arguments are checked before
conversion. The other list and structure operations have no ratio form in the
shared list. No extra ratio form is provided for them.

<!-- user-page -->
