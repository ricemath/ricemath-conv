# ricemath.conv, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#vb)

This library helps a program work with a list of measurements.
It can smooth sudden changes in the list.
It can find where a known pattern best matches the measurements.
It can also estimate the original measurements after a known effect has spread them out.
For example, a program can smooth a room temperature record to make a daily trend easier to see.
People who write measurement, sound, and control programs can use it.

In MATLAB and Octave, the functions live in the package `ricemath.conv`. A call looks like `ricemath.conv.convolve(x, k, 0)`.
A MEX file is a compiled program that MATLAB or Octave can call like a function. This library uses one MEX file.
The MEX file links the C library, which holds the real work.

## Install

This library is in this repository only. No package registry has it. You build it from a checkout.
Supported: Linux or another Unix system, Octave 8.0.0 or later, or MATLAB with the `-R2018a` MEX interface. Octave also needs `mkoctfile`.
You need Rust and Python 3 to build.

Build the C library, then the MEX file. Run these steps from the repository root:

```sh
cargo build --offline --locked --release -p ricemath-conv-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_conv_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_conv_mex.mex
```

**Octave.** Add the folders to the path. This is the import line:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

You can also build an Octave package. Choose an output folder outside the checkout:

```octave
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd(), 'target/matlab/ricemath_conv_mex.mex'));
pkg('install', '-local', archive);
rmpath('matlab/src', 'matlab/generated', 'target/matlab');
pkg('load', 'ricemath-conv');
```

The package is a binary package. It works only for the platform and Octave version that built it. Build it again for another platform.

**MATLAB.** Build the MEX file with `mex`, then add the folders to the path:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_conv_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_conv_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

**What differs between MATLAB and Octave:**

- Octave builds with `mkoctfile --mex`. MATLAB builds with `mex`.
- Only Octave can install the `.tar.gz` package with `pkg`. MATLAB uses `addpath`.
- The automatic tests run in Octave only. MATLAB has not been tested by the automatic checks.
- The call syntax, the error identifiers and the printed results are the same in both.

## Quick start

This program gets a result:

```matlab
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.convolve(x, k, 0);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.5 1.25 2 2.75 1]
```

This program shows an error. Mode 9 does not exist:

```matlab
try
    ricemath.conv.output_len(2, 1, 9);
catch caught
    fprintf('%s\n', caught.identifier);
    fprintf('%s\n', caught.message);
end
```

Printed:

```text
ricemath:conv:invalid_input
invalid input mode: must be 0, 1 or 2
```

## Functions

| Function | What it does |
|---|---|
| [`choose_method`](#choose_method) | Suggests a filter method from the record and filter sizes. |
| [`circular_convolve`](#circular_convolve) | Filters a repeating record. |
| [`circular_convolve_2d`](#circular_convolve_2d) | Filters a grid whose opposite edges join. |
| [`circular_correlate`](#circular_correlate) | Finds pattern matches in a repeating record. |
| [`circular_correlate_2d`](#circular_correlate_2d) | Finds where a small pattern matches a repeating grid. |
| [`convolve`](#convolve) | Combines nearby measurements with your chosen weights. |
| [`convolve_auto`](#convolve_auto) | Applies your filter and chooses how to do the work. |
| [`convolve_axis`](#convolve_axis) | Filters each row or column of a grid separately. |
| [`convolve_batch`](#convolve_batch) | Filters several separate records with one set of weights. |
| [`correlate`](#correlate) | Shows where a known pattern matches your measurements. |
| [`correlate_auto`](#correlate_auto) | Finds pattern matches and chooses how to do the work. |
| [`correlate_axis`](#correlate_axis) | Finds pattern matches in each row or column of a grid separately. |
| [`correlate_batch`](#correlate_batch) | Finds pattern matches in several separate records with one set of weights. |
| [`direct_fir`](#direct_fir) | Filters a complete record with the stream filter. |
| [`fft_len`](#fft_len) | Tells you how long a transform must be to filter the whole record. |
| [`fft_scratch_len`](#fft_scratch_len) | Tells you how much work space a whole-record transform needs. |
| [`fftconvolve`](#fftconvolve) | Applies your filter to a whole signal with a fast transform. |
| [`fftcorrelate`](#fftcorrelate) | Compares a pattern with a whole signal with a fast transform. |
| [`method_cost`](#method_cost) | Estimates how much arithmetic a filter method will need. |
| [`oa_block_len`](#oa_block_len) | Tells you the transform size for filtering in smaller pieces. |
| [`oa_scratch_len`](#oa_scratch_len) | Tells you how much work space piece-by-piece filtering needs. |
| [`oaconvolve`](#oaconvolve) | Filters a long record in smaller pieces. |
| [`oacorrelate`](#oacorrelate) | Searches a long record for a short pattern in smaller pieces. |
| [`output_len`](#output_len) | Tells you how much output space your chosen part of the result needs. |
| [`overlap_save`](#overlap_save) | Filters a complete record with the stream filter. |
| [`richardson_lucy`](#richardson_lucy) | Estimates a nonnegative record before a known filter spread it out. |
| [`stream_scratch_len`](#stream_scratch_len) | Tells you how much work space a stream filter needs. |
| [`tikhonov_gcv`](#tikhonov_gcv) | Scores a smoothing setting for a blurred record. |
| [`version`](#version) | Returns the library version. |
| [`wiener_deconvolve`](#wiener_deconvolve) | Estimates a record before a known filter changed it. |
| [`wiener_deconvolve_nsr`](#wiener_deconvolve_nsr) | Estimates a record before filtering with a different noise level for each frequency. |
| [`wiener_scratch_len`](#wiener_scratch_len) | Tells you how much work space transform-based signal recovery needs. |
| [`upfirdn_len`](#upfirdn_len) | Tells you how many samples `upfirdn` writes. |
| [`upfirdn`](#upfirdn) | Inserts zeros, filters, and keeps one sample in each group. Use it with a filter of your own. |
| [`upfirdn_u`](#upfirdn_u) | Does the same as `upfirdn` and also gives the uncertainty of each output. |
| [`resample_poly_len`](#resample_poly_len) | Tells you how many samples the polyphase resampler writes. |
| [`kaiser_filter_len`](#kaiser_filter_len) | Tells you how many taps the designed low-pass filter has. |
| [`kaiser_lowpass`](#kaiser_lowpass) | Designs the low-pass filter that `resample_poly_kaiser` uses. |
| [`resample_poly`](#resample_poly) | Changes the sample rate by `up / down` with a filter of your own and keeps sample 0 at time 0. |
| [`resample_poly_u`](#resample_poly_u) | Does the same as `resample_poly` and also gives the uncertainty of each output. |
| [`resample_poly_kaiser`](#resample_poly_kaiser) | Changes the sample rate by `up / down` with a Kaiser low-pass filter that the library designs. This is the plain call. |
| [`resample_fourier`](#resample_fourier) | Resamples a periodic signal to a new length. |
| [`resample_fourier_u`](#resample_fourier_u) | Does the same as `resample_fourier` and also gives the uncertainty of each output. |
| [`savgol_coeffs_work_len`](#savgol_coeffs_work_len) | Tells you how many `f64` work values `savgol_coeffs` needs. |
| [`savgol_filter_work_len`](#savgol_filter_work_len) | Tells you how many `f64` work values `savgol_filter` and `savgol_filter_u` need. |
| [`savgol_coeffs`](#savgol_coeffs) | Gives the weights of a Savitzky-Golay window, for smoothing or for a derivative. |
| [`savgol_filter`](#savgol_filter) | Smooths a signal, or takes its derivative, and keeps the height and width of peaks. |
| [`savgol_filter_u`](#savgol_filter_u) | Does the same as `savgol_filter` and also gives the uncertainty of each output. |
| [`gaussian_kernel_len`](#gaussian_kernel_len) | Tells you how many taps a Gaussian kernel has. |
| [`gaussian_kernel`](#gaussian_kernel) | Gives the sampled Gaussian kernel or its first or second derivative. |
| [`gaussian_filter_1d`](#gaussian_filter_1d) | Blurs a signal with a Gaussian, or takes its smoothed derivative. |
| [`gaussian_filter_1d_u`](#gaussian_filter_1d_u) | Does the same as `gaussian_filter_1d` and also gives the uncertainty of each output. |
| [`gaussian_filter_2d`](#gaussian_filter_2d) | Blurs an image with a Gaussian, or takes a smoothed derivative along one axis. |
| [`gaussian_filter_3d`](#gaussian_filter_3d) | Blurs a volume with a Gaussian, or takes a smoothed derivative along one axis. |
| [`baseline_asls_work_len`](#baseline_asls_work_len) | Tells you how many `f64` work values `baseline_asls` needs for a curve of `n` samples. |
| [`baseline_two_ranges`](#baseline_two_ranges) | Fits a straight line through two quiet parts of a curve and subtracts it. |
| [`baseline_polynomial`](#baseline_polynomial) | Fits a polynomial to a curve, with clipping rounds that ignore peaks, and subtracts it. |
| [`baseline_asls`](#baseline_asls) | Finds a smooth baseline under peaks with asymmetric least squares, and subtracts it. |
| [`baseline_blank`](#baseline_blank) | Subtracts a scaled blank measurement from a curve. |
| [`baseline_blank_u`](#baseline_blank_u) | Does the same as `baseline_blank` and also gives the uncertainty of each output. |
| [`find_peaks_work_len`](#find_peaks_work_len) | Tells you how many work values `find_peaks` needs for a curve of `n` samples. |
| [`find_peaks`](#find_peaks) | Finds the peaks of a curve and measures each one. |
| [`peak_area`](#peak_area) | Gives the area of a curve between two positions. |
| [`peak_area_baseline`](#peak_area_baseline) | Gives the area of a curve above the straight line between its values at two positions. |
| [`peak_area_u`](#peak_area_u) | Does the same as `peak_area` and also gives the uncertainty of the area. |
| [`peak_area_baseline_u`](#peak_area_baseline_u) | Does the same as `peak_area_baseline` and also gives the uncertainty of the area. |
| [`peak_resolution`](#peak_resolution) | Tells how well two peaks are apart from each other. |
| [`peak_resolution_u`](#peak_resolution_u) | Does the same as `peak_resolution` and also gives the uncertainty of the number. |
| [`noise_std`](#noise_std) | Gives the standard deviation of a curve that has no peak. |
| [`peak_snr`](#peak_snr) | Gives the prominence of a peak divided by the noise. |
| [`peak_snr_u`](#peak_snr_u) | Does the same as `peak_snr` and also gives the uncertainty of the ratio. |

### `choose_method`

- **In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

- **Call:** `ricemath.conv.choose_method(nx, nk, complex, finite)`
  
  Two-output form: `[result, err] = ricemath.conv.choose_method(nx, nk, complex, finite)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | real scalar or array holding whole numbers | none | signal length in samples. | 1 to `usize::MAX`. |
| `nk` | real scalar or array holding whole numbers | none | kernel length in samples. | 1 to `usize::MAX`. |
| `complex` | flag 0 or 1 | none | true for complex samples, false for real samples. | no unit. |
| `finite` | flag 0 or 1 | none | true only when all input samples are finite. | no unit. |

- **Result:** An array of method codes: 0 direct, 1 FFT, 2 overlap-add. Ties prefer that order. A zero `finite` flag selects direct. The result has the broadcast shape of the inputs. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** Either input length is zero; unavailable transform sizes are skipped. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.choose_method(1024, 64, 0, 1);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
0
```

- **Method:** It compares fixed operation estimates and chooses the least cost.

### `circular_convolve`

- **In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

- **Call:** `ricemath.conv.circular_convolve(x, k)`
  
  Two-output form: `[result, err] = ricemath.conv.circular_convolve(x, k)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `k` | real `double` or `single` vector | V | weights in `V`. | nonempty and no longer than `x`. |

- **Result:** A sample column vector in U·V. The output has the same number of samples as `x`. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** An input is empty, the kernel is longer than the signal, or output space is too short. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.circular_convolve(x, k);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[1.5 1.25 2 2.75]
```

- **Method:** It sums wrapped input positions in kernel order.

### `circular_convolve_2d`

- **In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

- **Call:** `ricemath.conv.circular_convolve_2d(x, rows, k, k_rows)`
  
  Two-output form: `[result, err] = ricemath.conv.circular_convolve_2d(x, rows, k, k_rows)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | nonempty row-major grid in `U`. | sample values are not restricted. |
| `rows` | real scalar or array holding whole numbers | none | signal row count. | positive and divides `x.len()` exactly. |
| `k` | real `double` or `single` vector | V | nonempty row-major weights in `V`. | each grid dimension must fit inside the corresponding signal dimension. |
| `k_rows` | real scalar or array holding whole numbers | none | kernel row count. | positive and divides `k.len()` exactly. |

- **Result:** A sample column vector in U·V. The output has the same number of samples as `x`. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4, 5, 6];
k = [1, 0.5];
y = ricemath.conv.circular_convolve_2d(x, 2, k, 1);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[2.5 2.5 4 7 7 8.5]
```

- **Method:** It sums wrapped input positions in kernel order.

### `circular_correlate`

- **In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

- **Call:** `ricemath.conv.circular_correlate(x, k)`
  
  Two-output form: `[result, err] = ricemath.conv.circular_correlate(x, k)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `k` | real `double` or `single` vector | V | weights in `V`. | nonempty and no longer than `x`. |

- **Result:** A sample column vector in U·V. The output has the same number of samples as `x`. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** An input is empty, the kernel is longer than the signal, or output space is too short. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.circular_correlate(x, k);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[1 1.75 2.5 2.25]
```

- **Method:** It sums wrapped input positions in kernel order with conjugated weights.

### `circular_correlate_2d`

- **In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

- **Call:** `ricemath.conv.circular_correlate_2d(x, rows, k, k_rows)`
  
  Two-output form: `[result, err] = ricemath.conv.circular_correlate_2d(x, rows, k, k_rows)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | nonempty row-major grid in `U`. | sample values are not restricted. |
| `rows` | real scalar or array holding whole numbers | none | signal row count. | positive and divides `x.len()` exactly. |
| `k` | real `double` or `single` vector | V | nonempty row-major weights in `V`. | each grid dimension must fit inside the corresponding signal dimension. |
| `k_rows` | real scalar or array holding whole numbers | none | kernel row count. | positive and divides `k.len()` exactly. |

- **Result:** A sample column vector in U·V. The output has the same number of samples as `x`. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4, 5, 6];
k = [1, 0.5];
y = ricemath.conv.circular_correlate_2d(x, 2, k, 1);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[2 3.5 3.5 6.5 8 8]
```

- **Method:** It sums wrapped input positions in kernel order with conjugated weights.

### `convolve`

- **In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

- **Call:** `ricemath.conv.convolve(x, k, mode)`
  
  Two-output form: `[result, err] = ricemath.conv.convolve(x, k, mode)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `k` | real `double` or `single` vector | V | weights in `V`. | at least one weight; sample values are not restricted. |
| `mode` | real scalar or array holding whole numbers | none | `Full`, `Same`, or `Valid`. | `Valid` needs `k.len() <= x.len()`. |

- **Result:** A sample column vector in U·V. The length follows the selected mode. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.convolve(x, k, 0);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.5 1.25 2 2.75 1]
```

- **Method:** It sums weighted input samples in increasing kernel order.

### `convolve_auto`

- **In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

- **Call:** `ricemath.conv.convolve_auto(x, k, mode)`
  
  Two-output form: `[result, err] = ricemath.conv.convolve_auto(x, k, mode)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `k` | real `double` or `single` vector | V | weights in `V`. | at least one weight; sample values are not restricted. |
| `mode` | real scalar or array holding whole numbers | none | `Full`, `Same`, or `Valid`. | `Valid` needs `k.len() <= x.len()`. |

- **Result:** A sample column vector in U·V. The length follows the selected mode. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.convolve_auto(x, k, 0);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.5 1.25 2 2.75 1]
```

- **Method:** It chooses direct sums, FFT, or overlap-add from estimated operation counts.

### `convolve_axis`

- **In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

- **Call:** `ricemath.conv.convolve_axis(x, shape, axis, k, mode)`
  
  Two-output form: `[result, err] = ricemath.conv.convolve_axis(x, shape, axis, k, mode)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `shape` | real scalar or array holding whole numbers | none | `[rows, cols]`, in samples. | both positive; their checked product equals `x.len()`. |
| `axis` | real scalar or array holding whole numbers | none | `0` for columns or `1` for rows.. | none |
| `k` | real `double` or `single` vector | V | weights in `V`. | at least one weight; sample values are not restricted. |
| `mode` | real scalar or array holding whole numbers | none | `Full`, `Same`, or `Valid`. | `Valid` needs the kernel to fit the selected axis. |

- **Result:** A sample column vector in U·V. The output is a grid flattened in row order. The selected dimension follows the mode; the other dimension stays the same. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `x.len()` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4, 5, 6];
k = [0.5, 0.25];
y = ricemath.conv.convolve_axis(x, [2, 3], 1, k, 0);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.5 1.25 2 0.75 2 3.5 4.25 1.5]
```

- **Method:** It applies automatic convolution separately to each record or lane.

### `convolve_batch`

- **In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

- **Call:** `ricemath.conv.convolve_batch(x, lens, k, mode)`
  
  Two-output form: `[result, err] = ricemath.conv.convolve_batch(x, lens, k, mode)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `lens` | real scalar or array holding whole numbers | none | sample counts for consecutive records within `x`. | nonempty, all positive, with a checked sum equal to `x.len()`. |
| `k` | real `double` or `single` vector | V | weights in `V`. | at least one weight; sample values are not restricted. |
| `mode` | real scalar or array holding whole numbers | none | `Full`, `Same`, or `Valid`. | `Valid` needs the kernel to fit every record. |

- **Result:** A sample column vector in U·V. The output joins the filtered records in their input order. The mode sets each record length. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.len()` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4, 5];
k = [0.5, 0.25];
y = ricemath.conv.convolve_batch(x, [2, 3], k, 0);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.5 1.25 0.5 1.5 2.75 3.5 1.25]
```

- **Method:** It applies automatic convolution separately to each record or lane.

### `correlate`

- **In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

- **Call:** `ricemath.conv.correlate(x, k, mode)`
  
  Two-output form: `[result, err] = ricemath.conv.correlate(x, k, mode)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `k` | real `double` or `single` vector | V | weights in `V`. | at least one weight; sample values are not restricted. |
| `mode` | real scalar or array holding whole numbers | none | `Full`, `Same`, or `Valid`. | `Valid` needs `k.len() <= x.len()`. |

- **Result:** A sample column vector in U·V. The length follows the selected mode. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.correlate(x, k, 0);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.25 1 1.75 2.5 2]
```

- **Method:** It uses direct sums with the reversed conjugate kernel.

### `correlate_auto`

- **In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

- **Call:** `ricemath.conv.correlate_auto(x, k, mode)`
  
  Two-output form: `[result, err] = ricemath.conv.correlate_auto(x, k, mode)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `k` | real `double` or `single` vector | V | weights in `V`. | at least one weight; sample values are not restricted. |
| `mode` | real scalar or array holding whole numbers | none | `Full`, `Same`, or `Valid`. | `Valid` needs `k.len() <= x.len()`. |

- **Result:** A sample column vector in U·V. The length follows the selected mode. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.correlate_auto(x, k, 0);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.25 1 1.75 2.5 2]
```

- **Method:** It chooses direct, FFT, or overlap-add correlation from estimated operation counts.

### `correlate_axis`

- **In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

- **Call:** `ricemath.conv.correlate_axis(x, shape, axis, k, mode)`
  
  Two-output form: `[result, err] = ricemath.conv.correlate_axis(x, shape, axis, k, mode)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `shape` | real scalar or array holding whole numbers | none | `[rows, cols]`, in samples. | both positive; their checked product equals `x.len()`. |
| `axis` | real scalar or array holding whole numbers | none | `0` for columns or `1` for rows.. | none |
| `k` | real `double` or `single` vector | V | weights in `V`. | at least one weight; sample values are not restricted. |
| `mode` | real scalar or array holding whole numbers | none | `Full`, `Same`, or `Valid`. | `Valid` needs the kernel to fit the selected axis. |

- **Result:** A sample column vector in U·V. The output is a grid flattened in row order. The selected dimension follows the mode; the other dimension stays the same. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `x.len()` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4, 5, 6];
k = [0.5, 0.25];
y = ricemath.conv.correlate_axis(x, [2, 3], 1, k, 0);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.25 1 1.75 1.5 1 3.25 4 3]
```

- **Method:** It applies automatic correlation separately to each record or lane.

### `correlate_batch`

- **In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

- **Call:** `ricemath.conv.correlate_batch(x, lens, k, mode)`
  
  Two-output form: `[result, err] = ricemath.conv.correlate_batch(x, lens, k, mode)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `lens` | real scalar or array holding whole numbers | none | sample counts for consecutive records within `x`. | nonempty, all positive, with a checked sum equal to `x.len()`. |
| `k` | real `double` or `single` vector | V | weights in `V`. | at least one weight; sample values are not restricted. |
| `mode` | real scalar or array holding whole numbers | none | `Full`, `Same`, or `Valid`. | `Valid` needs the kernel to fit every record. |

- **Result:** A sample column vector in U·V. The output joins the filtered records in their input order. The mode sets each record length. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.len()` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4, 5];
k = [0.5, 0.25];
y = ricemath.conv.correlate_batch(x, [2, 3], k, 0);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.25 1 1 0.75 2.5 3.25 2.5]
```

- **Method:** It applies automatic correlation separately to each record or lane.

### `direct_fir`

- **In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

- **Call:** `ricemath.conv.direct_fir(x, k)`
  
  Two-output form: `[result, err] = ricemath.conv.direct_fir(x, k)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `k` | real `double` or `single` vector | V | weights in `V`. | at least one weight; sample values are not restricted. |

- **Result:** A sample column vector in U·V. The output has `numel(x) + numel(k) - 1` samples. Each call starts with zero history. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** An input is empty, history has the wrong length, or output space is too short. A required length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.direct_fir(x, k);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.5 1.25 2 2.75 1]
```

- **Method:** It constructs a direct stream filter, processes the input, and flushes the tail.

### `fft_len`

- **In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

- **Call:** `ricemath.conv.fft_len(nx, nk)`
  
  Two-output form: `[result, err] = ricemath.conv.fft_len(nx, nk)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | real scalar or array holding whole numbers | none | signal length in samples. | 1 to `usize::MAX`. |
| `nk` | real scalar or array holding whole numbers | none | kernel length in samples. | 1 to `usize::MAX`. |

- **Result:** Returns the smallest power of two at least `nx + nk - 1`, in samples. The result has the broadcast shape of the inputs. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** Either length is zero or the full length or its next power of two exceeds `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.fft_len(4, 2);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
8
```

- **Method:** It rounds the full output length up to a power of two.

### `fft_scratch_len`

- **In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

- **Call:** `ricemath.conv.fft_scratch_len(nx, nk)`
  
  Two-output form: `[result, err] = ricemath.conv.fft_scratch_len(nx, nk)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | real scalar or array holding whole numbers | none | signal length in samples. | 1 to `usize::MAX`. |
| `nk` | real scalar or array holding whole numbers | none | kernel length in samples. | 1 to `usize::MAX`. |

- **Result:** Returns `2 * L + L / 2` complex elements, where `L = fft_len(nx, nk)`. The result has the broadcast shape of the inputs. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** Either length is zero or the transform or work length exceeds `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.fft_scratch_len(4, 2);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
20
```

- **Method:** It counts two transform buffers and their shared rotation factors.

### `fftconvolve`

- **In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

- **Call:** `ricemath.conv.fftconvolve(x, k, mode)`
  
  Two-output form: `[result, err] = ricemath.conv.fftconvolve(x, k, mode)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `k` | real `double` or `single` vector | V | weights in `V`. | at least one weight; sample values are not restricted. |
| `mode` | real scalar or array holding whole numbers | none | `Full`, `Same`, or `Valid`. | `Valid` needs `k.len() <= x.len()`. |

- **Result:** A sample column vector in U·V. The length follows the selected mode. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.fftconvolve(x, k, 0);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.5 1.25 2 2.75 1]
```

- **Method:** It pads both inputs with zeros and uses FFT multiplication.

### `fftcorrelate`

- **In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

- **Call:** `ricemath.conv.fftcorrelate(x, k, mode)`
  
  Two-output form: `[result, err] = ricemath.conv.fftcorrelate(x, k, mode)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `k` | real `double` or `single` vector | V | weights in `V`. | at least one weight; sample values are not restricted. |
| `mode` | real scalar or array holding whole numbers | none | `Full`, `Same`, or `Valid`. | `Valid` needs `k.len() <= x.len()`. |

- **Result:** A sample column vector in U·V. The length follows the selected mode. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.fftcorrelate(x, k, 0);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.25 1 1.75 2.5 2]
```

- **Method:** It uses FFT multiplication with the reversed conjugate kernel.

### `method_cost`

- **In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

- **Call:** `ricemath.conv.method_cost(method, nx, nk, complex)`
  
  Two-output form: `[result, err] = ricemath.conv.method_cost(method, nx, nk, complex)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | real scalar or array holding whole numbers | none | `Direct`, `Fft`, or `OverlapAdd`. | no unit. |
| `nx` | real scalar or array holding whole numbers | none | signal length in samples. | 1 to `usize::MAX`. |
| `nk` | real scalar or array holding whole numbers | none | kernel length in samples. | 1 to `usize::MAX`. |
| `complex` | flag 0 or 1 | none | true for complex samples, false for real samples. | no unit. |

- **Result:** An array of estimated operation counts, with no unit. A count is an estimate of work, not a time in seconds. The result has the broadcast shape of the inputs. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** Either input length is zero, or the selected transform method needs a transform length that exceeds `usize`. Direct counts saturate without failure. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.method_cost(1, 1024, 64, 0);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
350208
```

- **Method:** It counts operations with a fixed cost model.

### `oa_block_len`

- **In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

- **Call:** `ricemath.conv.oa_block_len(nx, nk)`
  
  Two-output form: `[result, err] = ricemath.conv.oa_block_len(nx, nk)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | real scalar or array holding whole numbers | none | signal length in samples. | 1 to `usize::MAX`. |
| `nk` | real scalar or array holding whole numbers | none | kernel length in samples. | 1 to `usize::MAX`. |

- **Result:** Returns an FFT length `N` in samples. It is the smaller of `fft_len(nx, nk)` and the next power of two at least `8 * nk`; if the latter cannot fit, it uses the full FFT length. Each block holds `N - nk + 1` input samples. The result has the broadcast shape of the inputs. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** Either length is zero or the full transform length exceeds `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.oa_block_len(1024, 64);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
512
```

- **Method:** It chooses a power-of-two transform length from the kernel size and full length.

### `oa_scratch_len`

- **In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

- **Call:** `ricemath.conv.oa_scratch_len(nx, nk)`
  
  Two-output form: `[result, err] = ricemath.conv.oa_scratch_len(nx, nk)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | real scalar or array holding whole numbers | none | signal length in samples. | 1 to `usize::MAX`. |
| `nk` | real scalar or array holding whole numbers | none | kernel length in samples. | 1 to `usize::MAX`. |

- **Result:** Returns `2 * N + N / 2` complex elements, where `N = oa_block_len(nx, nk)`. The result has the broadcast shape of the inputs. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** Either length is zero or a required transform or work length exceeds `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.oa_scratch_len(1024, 64);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
1280
```

- **Method:** It counts the overlap-add transform buffers and rotation factors.

### `oaconvolve`

- **In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

- **Call:** `ricemath.conv.oaconvolve(x, k, mode)`
  
  Two-output form: `[result, err] = ricemath.conv.oaconvolve(x, k, mode)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `k` | real `double` or `single` vector | V | weights in `V`. | at least one weight; sample values are not restricted. |
| `mode` | real scalar or array holding whole numbers | none | `Full`, `Same`, or `Valid`. | `Valid` needs `k.len() <= x.len()`. |

- **Result:** A sample column vector in U·V. The length follows the selected mode. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.oaconvolve(x, k, 0);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.5 1.25 2 2.75 1]
```

- **Method:** It transforms blocks and adds their shared output parts.

### `oacorrelate`

- **In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

- **Call:** `ricemath.conv.oacorrelate(x, k, mode)`
  
  Two-output form: `[result, err] = ricemath.conv.oacorrelate(x, k, mode)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `k` | real `double` or `single` vector | V | weights in `V`. | at least one weight; sample values are not restricted. |
| `mode` | real scalar or array holding whole numbers | none | `Full`, `Same`, or `Valid`. | `Valid` needs `k.len() <= x.len()`. |

- **Result:** A sample column vector in U·V. The length follows the selected mode. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.oacorrelate(x, k, 0);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.25 1 1.75 2.5 2]
```

- **Method:** It uses overlap-add with the reversed conjugate kernel.

### `output_len`

- **In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

- **Call:** `ricemath.conv.output_len(nx, nk, mode)`
  
  Two-output form: `[result, err] = ricemath.conv.output_len(nx, nk, mode)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | real scalar or array holding whole numbers | none | signal length in samples. | 1 to `usize::MAX`. |
| `nk` | real scalar or array holding whole numbers | none | kernel length in samples. | 1 to `usize::MAX`. |
| `mode` | real scalar or array holding whole numbers | none | `Full`, `Same`, or `Valid`. | `Valid` requires `nk <= nx`. |

- **Result:** Returns a sample count: `nx + nk - 1` for Full, `nx` for Same, or `nx - nk + 1` for Valid. The result has the broadcast shape of the inputs. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** Either length is zero, Valid has `nk > nx`, or the Full length exceeds `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.output_len(4, 2, 0);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
5
```

- **Method:** It selects the requested output window with checked integer arithmetic.

### `overlap_save`

- **In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

- **Call:** `ricemath.conv.overlap_save(x, k, block)`
  
  Two-output form: `[result, err] = ricemath.conv.overlap_save(x, k, block)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real `double` or `single` vector | U | signal samples in `U`. | at least one sample; sample values are not restricted. |
| `k` | real `double` or `single` vector | V | weights in `V`. | at least one weight; sample values are not restricted. |
| `block` | real scalar or array holding whole numbers | none | input group length in samples. | at least 1. |

- **Result:** A sample column vector in U·V. The output has `numel(x) + numel(k) - 1` samples. Each call starts with zero history. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** An input is empty, history has the wrong length, or output space is too short. Block can be zero or scratch can be too short. A required length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.overlap_save(x, k, 4);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.5 1.25 2 2.75 1]
```

- **Method:** It constructs a transform stream filter, processes the input, and flushes the tail.

### `richardson_lucy`

- **In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

- **Call:** `ricemath.conv.richardson_lucy(y, k, iterations)`
  
  Two-output form: `[result, err] = ricemath.conv.richardson_lucy(y, k, iterations)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | real `double` or `single` vector | U | real `f32` or `f64` samples in `U`. | nonempty, finite, and nonnegative. |
| `k` | real `double` or `single` vector | none | real weights with no unit. | nonempty, finite, nonnegative, no longer than `y`, and with sum greater than zero. |
| `iterations` | real scalar or array holding whole numbers | none | correction count. | at least 1; no unit. |

- **Result:** A sample column vector in U. The output has the same number of samples as `y`. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** A sample or length violates the stated range, the kernel sum is not positive, the iteration count is zero, or a buffer is too short. Work length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
y = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.richardson_lucy(y, k, 10);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[0.139137881081 2.8034801111 3.44276653068 3.61461547714]
```

- **Method:** It starts with the observations and repeats direct circular filtering with corrections made by multiplication.

### `stream_scratch_len`

- **In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

- **Call:** `ricemath.conv.stream_scratch_len(nk, block)`
  
  Two-output form: `[result, err] = ricemath.conv.stream_scratch_len(nk, block)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nk` | real scalar or array holding whole numbers | none | kernel length in samples. | at least 1. |
| `block` | real scalar or array holding whole numbers | none | maximum group length in samples. | at least 1. |

- **Result:** Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`. The result has the broadcast shape of the inputs. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** Either input is zero or a required length exceeds `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.stream_scratch_len(2, 4);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
20
```

- **Method:** It rounds the combined group and history length up and counts transform work space.

### `tikhonov_gcv`

- **In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

- **Call:** `ricemath.conv.tikhonov_gcv(y, k, lambda)`
  
  Two-output form: `[result, err] = ricemath.conv.tikhonov_gcv(y, k, lambda)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | real `double` or `single` vector | U | observations in `U`. | length is a nonzero power of two; sample values are not restricted. |
| `k` | real `double` or `single` vector | none | weights with no unit. | between 1 and `y.len()` elements; sample values are not restricted. |
| `lambda` | real scalar | none | smoothing strength. | no unit; finite and greater than zero. |

- **Result:** One GCV score in squared observation units (U²). A smaller score indicates a better strength by this rule. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
y = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.tikhonov_gcv(y, k, 0.1);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
3.02374288422
```

- **Method:** It transforms the inputs and sums residual weights in frequency order to compute a GCV score.

### `version`

- **In plain words:** Tells you the version of the library that the MEX file contains. Use it to check an installation.

- **Call:** `ricemath.conv.version()`
  
  Two-output form: `[result, err] = ricemath.conv.version()`.
- **Inputs:**

This function has no inputs.

- **Result:** A character row vector with the core version. This function has no precision suffix.
- **Errors:** It does not fail. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
fprintf('%s\n', ricemath.conv.version());
```

Printed:

```text
0.1.2
```

- **Method:** It returns the version text of the C library.

### `wiener_deconvolve`

- **In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

- **Call:** `ricemath.conv.wiener_deconvolve(y, k, snr)`
  
  Two-output form: `[result, err] = ricemath.conv.wiener_deconvolve(y, k, snr)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | real `double` or `single` vector | U | observations in `U`. | length is a nonzero power of two; sample values are not restricted. |
| `k` | real `double` or `single` vector | none | weights with no unit. | between 1 and `y.len()` elements; sample values are not restricted. |
| `snr` | real scalar | none | signal-to-noise power ratio. | no unit; finite and greater than zero. |

- **Result:** A sample column vector in U. The output has the same number of samples as `y`. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
y = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.wiener_deconvolve(y, k, 100);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[-0.774610156078 4.22405330289 3.87655263462 5.77444089979]
```

- **Method:** It applies a Wiener filter in frequency space with the reciprocal of `snr` as noise strength.

### `wiener_deconvolve_nsr`

- **In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

- **Call:** `ricemath.conv.wiener_deconvolve_nsr(y, k, nsr)`
  
  Two-output form: `[result, err] = ricemath.conv.wiener_deconvolve_nsr(y, k, nsr)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | real `double` or `single` vector | U | observations in `U`. | length is a nonzero power of two; sample values are not restricted. |
| `k` | real `double` or `single` vector | none | weights with no unit. | between 1 and `y.len()` elements; sample values are not restricted. |
| `nsr` | real `double` or `single` vector | none | noise-to-signal power ratios. | no unit; exactly `y.len()` finite positive values in FFT bin order. |

- **Result:** A sample column vector in U. The output has the same number of samples as `y`. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range and array length. Scratch length can exceed `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
y = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.wiener_deconvolve_nsr(y, k, [0.01, 0.01, 0.01, 0.01]);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[-0.774610156078 4.22405330289 3.87655263462 5.77444089979]
```

- **Method:** It applies a Wiener filter with one noise strength per frequency bin.

### `wiener_scratch_len`

- **In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

- **Call:** `ricemath.conv.wiener_scratch_len(ny)`
  
  Two-output form: `[result, err] = ricemath.conv.wiener_scratch_len(ny)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ny` | real scalar or array holding whole numbers | none | observed signal length in samples. | a nonzero power of two. |

- **Result:** Returns `2 * ny + ny / 2` complex elements. The result has the broadcast shape of the inputs. The result is `double`. If any numeric input is `single`, the result is `single`.
- **Errors:** The length is zero, is not a power of two, or the work length exceeds `usize`. The call raises `ricemath:conv:invalid_input` (or `ricemath:conv:no_value` for a length that is too large). Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.wiener_scratch_len(4);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
10
```

- **Method:** It counts two transform buffers and rotation factors.

Not in this language: OverlapSave::new, OverlapSave::process, OverlapSave::flush, DirectFir::new, DirectFir::process, DirectFir::flush, Complex::new, Complex::conj, Complex::scale, Complex::norm_sqr, Complex::abs, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::sqrt, Float::hypot, Float::is_finite, Sample::conj, Sample::to_complex, Sample::from_complex, Sample::scale, Sample::modulus, Sample::is_finite, convolve_u, correlate_u, fftconvolve_u, fftcorrelate_u, oaconvolve_u, oacorrelate_u, circular_convolve_u, circular_correlate_u, u_work_len, wiener_deconvolve_u, wiener_deconvolve_nsr_u, tikhonov_gcv_u

<!-- resampling-and-smoothing -->

### upfirdn_len

- **In plain words:** Tells you how many samples `upfirdn` writes.

- **Call:** `ricemath.conv.upfirdn_len(nx, nh, up, down)`

  Two-output form: `[result, err] = ricemath.conv.upfirdn_len(nx, nh, up, down)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | whole number | samples | signal length. | see the C header `capi/include/ricemath_conv.h`. |
| `nh` | whole number | samples | filter length. | see the C header `capi/include/ricemath_conv.h`. |
| `up` | whole number | none | up-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |
| `down` | whole number | none | down-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A whole number: the length to use for the buffer or the output.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
fprintf('%d\n', ricemath.conv.upfirdn_len(4, 3, 2, 3));
```

Printed:

```text
3
```

### upfirdn

- **In plain words:** Inserts zeros, filters, and keeps one sample in each group. Use it with a filter of your own.

- **Call:** `ricemath.conv.upfirdn(x, h, up, down)`

  Two-output form: `[result, err] = ricemath.conv.upfirdn(x, h, up, down)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | sample unit | the signal. | see the C header `capi/include/ricemath_conv.h`. |
| `h` | real vector | none | filter taps. | see the C header `capi/include/ricemath_conv.h`. |
| `up` | whole number | none | up-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |
| `down` | whole number | none | down-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A column vector. It is `double`; if any numeric input is `single`, it is `single`.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.upfirdn([1; 2], [1; 1], 2, 1);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[1 1 2 2]
```

### upfirdn_u

- **In plain words:** Does the same as `upfirdn` and also gives the uncertainty of each output.

- **Call:** `ricemath.conv.upfirdn_u(x, h, up, down, std_dev)`

  Two-output form: `[result, err] = ricemath.conv.upfirdn_u(x, h, up, down, std_dev)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | sample unit | the signal. | see the C header `capi/include/ricemath_conv.h`. |
| `h` | real vector | none | filter taps. | see the C header `capi/include/ricemath_conv.h`. |
| `up` | whole number | none | up-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |
| `down` | whole number | none | down-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |
| `std_dev` | real scalar or vector | sample unit | standard uncertainty of each sample; one value or one per sample. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A struct with `values` and `std_dev`, both column vectors. The sample errors are independent.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
r = ricemath.conv.upfirdn([1; 2], [1; 1], 2, 1, 0.5);
fprintf('%s\n', mat2str(r.std_dev.', 12));
```

Printed:

```text
[0.5 0.5 0.5 0.5]
```

### resample_poly_len

- **In plain words:** Tells you how many samples the polyphase resampler writes.

- **Call:** `ricemath.conv.resample_poly_len(nx, up, down)`

  Two-output form: `[result, err] = ricemath.conv.resample_poly_len(nx, up, down)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | whole number | samples | signal length. | see the C header `capi/include/ricemath_conv.h`. |
| `up` | whole number | none | up-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |
| `down` | whole number | none | down-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A whole number: the length to use for the buffer or the output.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
fprintf('%d\n', ricemath.conv.resample_poly_len(10, 3, 2));
```

Printed:

```text
15
```

### kaiser_filter_len

- **In plain words:** Tells you how many taps the designed low-pass filter has.

- **Call:** `ricemath.conv.kaiser_filter_len(up, down, half_width)`

  Two-output form: `[result, err] = ricemath.conv.kaiser_filter_len(up, down, half_width)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `up` | whole number | none | up-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |
| `down` | whole number | none | down-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |
| `half_width` | whole number | none | filter half width in units of the larger of up and down. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A whole number: the length to use for the buffer or the output.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
fprintf('%d\n', ricemath.conv.kaiser_filter_len(1, 1, 2));
```

Printed:

```text
5
```

### kaiser_lowpass

- **In plain words:** Designs the low-pass filter that `resample_poly_kaiser` uses.

- **Call:** `ricemath.conv.kaiser_lowpass(up, down, half_width, beta)`

  Two-output form: `[result, err] = ricemath.conv.kaiser_lowpass(up, down, half_width, beta)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `up` | whole number | none | up-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |
| `down` | whole number | none | down-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |
| `half_width` | whole number | none | filter half width in units of the larger of up and down. | see the C header `capi/include/ricemath_conv.h`. |
| `beta` | real scalar | none | Kaiser window shape, 0 to 100. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A column vector. It is `double`; if any numeric input is `single`, it is `single`.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
h = ricemath.conv.kaiser_lowpass(1, 1, 2, 5);
fprintf('%s\n', mat2str(h.', 12));
```

Printed:

```text
[0 0 1 0 0]
```

### resample_poly

- **In plain words:** Changes the sample rate by `up / down` with a filter of your own and keeps sample 0 at time 0.

- **Call:** `ricemath.conv.resample_poly(x, up, down, h)`

  Two-output form: `[result, err] = ricemath.conv.resample_poly(x, up, down, h)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | sample unit | the signal. | see the C header `capi/include/ricemath_conv.h`. |
| `up` | whole number | none | up-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |
| `down` | whole number | none | down-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |
| `h` | real vector | none | filter taps. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A column vector. It is `double`; if any numeric input is `single`, it is `single`.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.resample_poly([1; 2; 3; 4], 1, 1, 1);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[1 2 3 4]
```

### resample_poly_u

- **In plain words:** Does the same as `resample_poly` and also gives the uncertainty of each output.

- **Call:** `ricemath.conv.resample_poly_u(x, up, down, h, std_dev)`

  Two-output form: `[result, err] = ricemath.conv.resample_poly_u(x, up, down, h, std_dev)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | sample unit | the signal. | see the C header `capi/include/ricemath_conv.h`. |
| `up` | whole number | none | up-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |
| `down` | whole number | none | down-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |
| `h` | real vector | none | filter taps. | see the C header `capi/include/ricemath_conv.h`. |
| `std_dev` | real scalar or vector | sample unit | standard uncertainty of each sample; one value or one per sample. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A struct with `values` and `std_dev`, both column vectors. The sample errors are independent.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
r = ricemath.conv.resample_poly([1; 2; 3; 4], 1, 1, 1, 0.5);
fprintf('%s\n', mat2str(r.std_dev.', 12));
```

Printed:

```text
[0.5 0.5 0.5 0.5]
```

### resample_poly_kaiser

- **In plain words:** Changes the sample rate by `up / down` with a Kaiser low-pass filter that the library designs. This is the plain call.

- **Call:** `ricemath.conv.resample_poly_kaiser(x, up, down, half_width, beta)`

  Two-output form: `[result, err] = ricemath.conv.resample_poly_kaiser(x, up, down, half_width, beta)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | sample unit | the signal. | see the C header `capi/include/ricemath_conv.h`. |
| `up` | whole number | none | up-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |
| `down` | whole number | none | down-sampling factor, at least 1. | see the C header `capi/include/ricemath_conv.h`. |
| `half_width` | whole number | none | filter half width in units of the larger of up and down. | see the C header `capi/include/ricemath_conv.h`. |
| `beta` | real scalar | none | Kaiser window shape, 0 to 100. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A struct with `values` (the resampled column vector) and `filter` (the designed filter taps).
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
r = ricemath.conv.resample_poly_kaiser(ones(8, 1), 1, 1, 2, 5);
fprintf('%d %d\n', numel(r.values), numel(r.filter));
```

Printed:

```text
8 5
```

### resample_fourier

- **In plain words:** Resamples a periodic signal to a new length.

- **Call:** `ricemath.conv.resample_fourier(x, nout)`

  Two-output form: `[result, err] = ricemath.conv.resample_fourier(x, nout)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | sample unit | the signal. | see the C header `capi/include/ricemath_conv.h`. |
| `nout` | whole number | samples | number of output samples. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A column vector. It is `double`; if any numeric input is `single`, it is `single`.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.resample_fourier([1; 2; 3; 4], 4);
fprintf('%s\n', mat2str(y.', 12));
```

Printed:

```text
[1 2 3 4]
```

### resample_fourier_u

- **In plain words:** Does the same as `resample_fourier` and also gives the uncertainty of each output.

- **Call:** `ricemath.conv.resample_fourier_u(x, nout, std_dev)`

  Two-output form: `[result, err] = ricemath.conv.resample_fourier_u(x, nout, std_dev)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | sample unit | the signal. | see the C header `capi/include/ricemath_conv.h`. |
| `nout` | whole number | samples | number of output samples. | see the C header `capi/include/ricemath_conv.h`. |
| `std_dev` | real scalar or vector | sample unit | standard uncertainty of each sample; one value or one per sample. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A struct with `values` and `std_dev`, both column vectors. The sample errors are independent.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
r = ricemath.conv.resample_fourier([1; 2; 3; 4], 4, 0.5);
fprintf('%d\n', numel(r.std_dev));
```

Printed:

```text
4
```

### savgol_coeffs_work_len

- **In plain words:** Tells you how many `f64` work values `savgol_coeffs` needs.

- **Call:** `ricemath.conv.savgol_coeffs_work_len(window, degree)`

  Two-output form: `[result, err] = ricemath.conv.savgol_coeffs_work_len(window, degree)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `window` | whole number | samples | odd window length. | see the C header `capi/include/ricemath_conv.h`. |
| `degree` | whole number | none | polynomial degree, below window. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A whole number: the length to use for the buffer or the output.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
fprintf('%d\n', ricemath.conv.savgol_coeffs_work_len(5, 2) > 0);
```

Printed:

```text
1
```

### savgol_filter_work_len

- **In plain words:** Tells you how many `f64` work values `savgol_filter` and `savgol_filter_u` need.

- **Call:** `ricemath.conv.savgol_filter_work_len(window, degree)`

  Two-output form: `[result, err] = ricemath.conv.savgol_filter_work_len(window, degree)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `window` | whole number | samples | odd window length. | see the C header `capi/include/ricemath_conv.h`. |
| `degree` | whole number | none | polynomial degree, below window. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A whole number: the length to use for the buffer or the output.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
fprintf('%d\n', ricemath.conv.savgol_filter_work_len(5, 2) > 0);
```

Printed:

```text
1
```

### savgol_coeffs

- **In plain words:** Gives the weights of a Savitzky-Golay window, for smoothing or for a derivative.

- **Call:** `ricemath.conv.savgol_coeffs(window, degree, deriv, delta)`

  Two-output form: `[result, err] = ricemath.conv.savgol_coeffs(window, degree, deriv, delta)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `window` | whole number | samples | odd window length. | see the C header `capi/include/ricemath_conv.h`. |
| `degree` | whole number | none | polynomial degree, below window. | see the C header `capi/include/ricemath_conv.h`. |
| `deriv` | whole number | none | derivative order, at most degree. | see the C header `capi/include/ricemath_conv.h`. |
| `delta` | real scalar | sample spacing | spacing of the samples. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A column vector. It is `double`; if any numeric input is `single`, it is `single`.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
c = ricemath.conv.savgol_coeffs(5, 2, 0, 1);
fprintf('%s\n', mat2str(c.', 4));
```

Printed:

```text
[-0.08571 0.3429 0.4857 0.3429 -0.08571]
```

### savgol_filter

- **In plain words:** Smooths a signal, or takes its derivative, and keeps the height and width of peaks.

- **Call:** `ricemath.conv.savgol_filter(x, window, degree, deriv, delta, edge, cval)`

  Two-output form: `[result, err] = ricemath.conv.savgol_filter(x, window, degree, deriv, delta, edge, cval)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | sample unit | the signal. | see the C header `capi/include/ricemath_conv.h`. |
| `window` | whole number | samples | odd window length. | see the C header `capi/include/ricemath_conv.h`. |
| `degree` | whole number | none | polynomial degree, below window. | see the C header `capi/include/ricemath_conv.h`. |
| `deriv` | whole number | none | derivative order, at most degree. | see the C header `capi/include/ricemath_conv.h`. |
| `delta` | real scalar | sample spacing | spacing of the samples. | see the C header `capi/include/ricemath_conv.h`. |
| `edge` | whole number | none | edge rule: 0 reflect, 1 nearest, 2 constant, 3 periodic, 4 polynomial (`savgol_filter` only). | see the C header `capi/include/ricemath_conv.h`. |
| `cval` | real scalar | sample unit | value used by the constant edge rule. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A column vector. It is `double`; if any numeric input is `single`, it is `single`.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.savgol_filter((1:7).', 5, 2, 0, 1, 0, 0);
fprintf('%s\n', mat2str(round(y.' * 1e9) / 1e9));
```

Printed:

```text
[1.085714286 1.914285714 3 4 5 6.085714286 6.914285714]
```

### savgol_filter_u

- **In plain words:** Does the same as `savgol_filter` and also gives the uncertainty of each output.

- **Call:** `ricemath.conv.savgol_filter_u(x, window, degree, deriv, delta, edge, cval, std_dev)`

  Two-output form: `[result, err] = ricemath.conv.savgol_filter_u(x, window, degree, deriv, delta, edge, cval, std_dev)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | sample unit | the signal. | see the C header `capi/include/ricemath_conv.h`. |
| `window` | whole number | samples | odd window length. | see the C header `capi/include/ricemath_conv.h`. |
| `degree` | whole number | none | polynomial degree, below window. | see the C header `capi/include/ricemath_conv.h`. |
| `deriv` | whole number | none | derivative order, at most degree. | see the C header `capi/include/ricemath_conv.h`. |
| `delta` | real scalar | sample spacing | spacing of the samples. | see the C header `capi/include/ricemath_conv.h`. |
| `edge` | whole number | none | edge rule: 0 reflect, 1 nearest, 2 constant, 3 periodic, 4 polynomial (`savgol_filter` only). | see the C header `capi/include/ricemath_conv.h`. |
| `cval` | real scalar | sample unit | value used by the constant edge rule. | see the C header `capi/include/ricemath_conv.h`. |
| `std_dev` | real scalar or vector | sample unit | standard uncertainty of each sample; one value or one per sample. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A struct with `values` and `std_dev`, both column vectors. The sample errors are independent.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
r = ricemath.conv.savgol_filter((1:7).', 5, 2, 0, 1, 0, 0, 0.1);
fprintf('%d\n', numel(r.std_dev));
```

Printed:

```text
7
```

### gaussian_kernel_len

- **In plain words:** Tells you how many taps a Gaussian kernel has.

- **Call:** `ricemath.conv.gaussian_kernel_len(sigma, truncate)`

  Two-output form: `[result, err] = ricemath.conv.gaussian_kernel_len(sigma, truncate)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | real scalar or vector | samples | Gaussian width; one value per axis for 2-D and 3-D. | see the C header `capi/include/ricemath_conv.h`. |
| `truncate` | real scalar | sigma | kernel radius in widths of sigma. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A whole number: the length to use for the buffer or the output.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
fprintf('%d\n', ricemath.conv.gaussian_kernel_len(1, 4));
```

Printed:

```text
9
```

### gaussian_kernel

- **In plain words:** Gives the sampled Gaussian kernel or its first or second derivative.

- **Call:** `ricemath.conv.gaussian_kernel(sigma, order, truncate)`

  Two-output form: `[result, err] = ricemath.conv.gaussian_kernel(sigma, order, truncate)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | real scalar or vector | samples | Gaussian width; one value per axis for 2-D and 3-D. | see the C header `capi/include/ricemath_conv.h`. |
| `order` | whole number or vector | none | derivative order of the Gaussian; one per axis for 2-D and 3-D. | see the C header `capi/include/ricemath_conv.h`. |
| `truncate` | real scalar | sigma | kernel radius in widths of sigma. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A column vector. It is `double`; if any numeric input is `single`, it is `single`.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
k = ricemath.conv.gaussian_kernel(1, 0, 4);
fprintf('%.9f\n', sum(k));
```

Printed:

```text
1.000000000
```

### gaussian_filter_1d

- **In plain words:** Blurs a signal with a Gaussian, or takes its smoothed derivative.

- **Call:** `ricemath.conv.gaussian_filter_1d(x, sigma, order, truncate, edge, cval)`

  Two-output form: `[result, err] = ricemath.conv.gaussian_filter_1d(x, sigma, order, truncate, edge, cval)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | sample unit | the signal. | see the C header `capi/include/ricemath_conv.h`. |
| `sigma` | real scalar or vector | samples | Gaussian width; one value per axis for 2-D and 3-D. | see the C header `capi/include/ricemath_conv.h`. |
| `order` | whole number or vector | none | derivative order of the Gaussian; one per axis for 2-D and 3-D. | see the C header `capi/include/ricemath_conv.h`. |
| `truncate` | real scalar | sigma | kernel radius in widths of sigma. | see the C header `capi/include/ricemath_conv.h`. |
| `edge` | whole number | none | edge rule: 0 reflect, 1 nearest, 2 constant, 3 periodic, 4 polynomial (`savgol_filter` only). | see the C header `capi/include/ricemath_conv.h`. |
| `cval` | real scalar | sample unit | value used by the constant edge rule. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A column vector. It is `double`; if any numeric input is `single`, it is `single`.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.gaussian_filter_1d(ones(6, 1), 1, 0, 4, 0, 0);
fprintf('%d\n', max(abs(y - 1)) < 1e-12);
```

Printed:

```text
1
```

### gaussian_filter_1d_u

- **In plain words:** Does the same as `gaussian_filter_1d` and also gives the uncertainty of each output.

- **Call:** `ricemath.conv.gaussian_filter_1d_u(x, sigma, order, truncate, edge, cval, std_dev)`

  Two-output form: `[result, err] = ricemath.conv.gaussian_filter_1d_u(x, sigma, order, truncate, edge, cval, std_dev)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | sample unit | the signal. | see the C header `capi/include/ricemath_conv.h`. |
| `sigma` | real scalar or vector | samples | Gaussian width; one value per axis for 2-D and 3-D. | see the C header `capi/include/ricemath_conv.h`. |
| `order` | whole number or vector | none | derivative order of the Gaussian; one per axis for 2-D and 3-D. | see the C header `capi/include/ricemath_conv.h`. |
| `truncate` | real scalar | sigma | kernel radius in widths of sigma. | see the C header `capi/include/ricemath_conv.h`. |
| `edge` | whole number | none | edge rule: 0 reflect, 1 nearest, 2 constant, 3 periodic, 4 polynomial (`savgol_filter` only). | see the C header `capi/include/ricemath_conv.h`. |
| `cval` | real scalar | sample unit | value used by the constant edge rule. | see the C header `capi/include/ricemath_conv.h`. |
| `std_dev` | real scalar or vector | sample unit | standard uncertainty of each sample; one value or one per sample. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A struct with `values` and `std_dev`, both column vectors. The sample errors are independent.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
r = ricemath.conv.gaussian_filter_1d(ones(6, 1), 1, 0, 4, 0, 0, 0.1);
fprintf('%d\n', numel(r.std_dev));
```

Printed:

```text
6
```

### gaussian_filter_2d

- **In plain words:** Blurs an image with a Gaussian, or takes a smoothed derivative along one axis.

- **Call:** `ricemath.conv.gaussian_filter_2d(x, shape, sigma, order, truncate, edge, cval)`

  Two-output form: `[result, err] = ricemath.conv.gaussian_filter_2d(x, shape, sigma, order, truncate, edge, cval)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | sample unit | the signal. | see the C header `capi/include/ricemath_conv.h`. |
| `shape` | vector of whole numbers | samples | grid size per axis, row-major, as many as there are axes. | see the C header `capi/include/ricemath_conv.h`. |
| `sigma` | real scalar or vector | samples | Gaussian width; one value per axis for 2-D and 3-D. | see the C header `capi/include/ricemath_conv.h`. |
| `order` | whole number or vector | none | derivative order of the Gaussian; one per axis for 2-D and 3-D. | see the C header `capi/include/ricemath_conv.h`. |
| `truncate` | real scalar | sigma | kernel radius in widths of sigma. | see the C header `capi/include/ricemath_conv.h`. |
| `edge` | whole number | none | edge rule: 0 reflect, 1 nearest, 2 constant, 3 periodic, 4 polynomial (`savgol_filter` only). | see the C header `capi/include/ricemath_conv.h`. |
| `cval` | real scalar | sample unit | value used by the constant edge rule. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A column vector. It is `double`; if any numeric input is `single`, it is `single`.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.gaussian_filter_2d(ones(20, 1), [4; 5], [1; 1.5], [0; 0], 3, 0, 0);
fprintf('%d\n', max(abs(y - 1)) < 1e-12);
```

Printed:

```text
1
```

### gaussian_filter_3d

- **In plain words:** Blurs a volume with a Gaussian, or takes a smoothed derivative along one axis.

- **Call:** `ricemath.conv.gaussian_filter_3d(x, shape, sigma, order, truncate, edge, cval)`

  Two-output form: `[result, err] = ricemath.conv.gaussian_filter_3d(x, shape, sigma, order, truncate, edge, cval)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | sample unit | the signal. | see the C header `capi/include/ricemath_conv.h`. |
| `shape` | vector of whole numbers | samples | grid size per axis, row-major, as many as there are axes. | see the C header `capi/include/ricemath_conv.h`. |
| `sigma` | real scalar or vector | samples | Gaussian width; one value per axis for 2-D and 3-D. | see the C header `capi/include/ricemath_conv.h`. |
| `order` | whole number or vector | none | derivative order of the Gaussian; one per axis for 2-D and 3-D. | see the C header `capi/include/ricemath_conv.h`. |
| `truncate` | real scalar | sigma | kernel radius in widths of sigma. | see the C header `capi/include/ricemath_conv.h`. |
| `edge` | whole number | none | edge rule: 0 reflect, 1 nearest, 2 constant, 3 periodic, 4 polynomial (`savgol_filter` only). | see the C header `capi/include/ricemath_conv.h`. |
| `cval` | real scalar | sample unit | value used by the constant edge rule. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A column vector. It is `double`; if any numeric input is `single`, it is `single`.
- **Errors:** An argument that is not valid (for example `up` or `down` is 0, a length is 0, or `sigma` is negative) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
y = ricemath.conv.gaussian_filter_3d(ones(8, 1), [2; 2; 2], [1; 1; 1], [0; 0; 0], 3, 0, 0);
fprintf('%d\n', max(abs(y - 1)) < 1e-12);
```

Printed:

```text
1
```

<!-- /resampling-and-smoothing -->

### baseline_asls_work_len

- **In plain words:** Tells you how many `f64` work values `baseline_asls` needs.

- **Call:** `ricemath.conv.baseline_asls_work_len(n)`

  Two-output form: `[result, err] = ricemath.conv.baseline_asls_work_len(n)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | samples | number of samples. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A whole number.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
fprintf('%d\n', ricemath.conv.baseline_asls_work_len(3));
```

Printed:

```text
18
```

### baseline_two_ranges

- **In plain words:** Draws the best straight line through two stretches of the curve that hold no peak, and subtracts it.

- **Call:** `ricemath.conv.baseline_two_ranges(x, y, left, right)`

  Two-output form: `[result, err] = ricemath.conv.baseline_two_ranges(x, y, left, right)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | x unit | positions. | see the C header `capi/include/ricemath_conv.h`. |
| `y` | real vector | y unit | values. | see the C header `capi/include/ricemath_conv.h`. |
| `left` | real vector of 2 | x unit | low and high x of the first quiet part. | see the C header `capi/include/ricemath_conv.h`. |
| `right` | real vector of 2 | x unit | low and high x of the second quiet part. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A struct with the fields `baseline` and `corrected`.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
x = (0:5)';
y = 2 * x + 1;
r = ricemath.conv.baseline_two_ranges(x, y, [0 1], [4 5]);
fprintf('%.3f\n', max(abs(r.corrected)));
```

Printed:

```text
0.000
```

### baseline_polynomial

- **In plain words:** Fits a low-degree polynomial under the curve, ignoring points that stick up into peaks, and subtracts it.

- **Call:** `ricemath.conv.baseline_polynomial(x, y, degree, clips)`

  Two-output form: `[result, err] = ricemath.conv.baseline_polynomial(x, y, degree, clips)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | x unit | positions. | see the C header `capi/include/ricemath_conv.h`. |
| `y` | real vector | y unit | values. | see the C header `capi/include/ricemath_conv.h`. |
| `degree` | whole number | none | polynomial degree, 0 to 8. | see the C header `capi/include/ricemath_conv.h`. |
| `clips` | whole number | none | rounds of clipping. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A struct with the fields `baseline` and `corrected`.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
x = (0:9)';
y = 1 + 2 * x;
r = ricemath.conv.baseline_polynomial(x, y, 1, 0);
fprintf('%.3f\n', max(abs(r.corrected)));
```

Printed:

```text
0.000
```

### baseline_asls

- **In plain words:** Finds a smooth baseline that stays under the peaks, and subtracts it.

- **Call:** `ricemath.conv.baseline_asls(y, lambda, p, max_iter, tol)`

  Two-output form: `[result, err] = ricemath.conv.baseline_asls(y, lambda, p, max_iter, tol)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | real vector | y unit | values. | see the C header `capi/include/ricemath_conv.h`. |
| `lambda` | real scalar | none | smoothness. | see the C header `capi/include/ricemath_conv.h`. |
| `p` | real scalar | none | asymmetry weight, between 0 and 1. | see the C header `capi/include/ricemath_conv.h`. |
| `max_iter` | whole number | none | largest number of solves. | see the C header `capi/include/ricemath_conv.h`. |
| `tol` | real scalar | none | stop limit. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A struct with the fields `baseline` and `corrected`.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
r = ricemath.conv.baseline_asls(3 * ones(10, 1), 100, 0.01, 50, 1e-6);
fprintf('%.3f\n', mean(r.baseline));
```

Printed:

```text
3.000
```

### baseline_blank

- **In plain words:** Subtracts a curve measured without the sample, times a scale factor.

- **Call:** `ricemath.conv.baseline_blank(y, blank, scale)`

  Two-output form: `[result, err] = ricemath.conv.baseline_blank(y, blank, scale)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | real vector | y unit | values. | see the C header `capi/include/ricemath_conv.h`. |
| `blank` | real vector | y unit | blank values, as many as `y`. | see the C header `capi/include/ricemath_conv.h`. |
| `scale` | real scalar | none | factor for the blank. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A struct with the fields `baseline` and `corrected`.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
r = ricemath.conv.baseline_blank([3; 4; 5], [1; 2; 3], 2);
fprintf('%g\n', r.corrected(1));
```

Printed:

```text
1
```

### baseline_blank_u

- **In plain words:** Does the same as `baseline_blank` and also gives the uncertainty of each corrected value.

- **Call:** `ricemath.conv.baseline_blank_u(y, blank, scale, std_y, std_blank)`

  Two-output form: `[result, err] = ricemath.conv.baseline_blank_u(y, blank, scale, std_y, std_blank)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | real vector | y unit | values. | see the C header `capi/include/ricemath_conv.h`. |
| `blank` | real vector | y unit | blank values. | see the C header `capi/include/ricemath_conv.h`. |
| `scale` | real scalar | none | factor for the blank. | see the C header `capi/include/ricemath_conv.h`. |
| `std_y` | real scalar or vector | y unit | standard uncertainty of `y`. | see the C header `capi/include/ricemath_conv.h`. |
| `std_blank` | real scalar or vector | y unit | standard uncertainty of `blank`. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A struct with the fields `baseline`, `corrected` and `std_dev`.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
r = ricemath.conv.baseline_blank_u([3; 4; 5], [1; 2; 3], 2, 0.1, 0.2);
fprintf('%.4f\n', r.std_dev(1));
```

Printed:

```text
0.4123
```

### find_peaks_work_len

- **In plain words:** Tells you how many `usize` work values `find_peaks` needs.

- **Call:** `ricemath.conv.find_peaks_work_len(n)`

  Two-output form: `[result, err] = ricemath.conv.find_peaks_work_len(n)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | samples | number of samples. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A whole number.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
fprintf('%d\n', ricemath.conv.find_peaks_work_len(9));
```

Printed:

```text
18
```

### find_peaks

- **In plain words:** Finds the peaks of a curve and measures position, height, prominence, bases and width.

- **Call:** `ricemath.conv.find_peaks(x, y, limits)`

  Two-output form: `[result, err] = ricemath.conv.find_peaks(x, y, limits)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | x unit | positions. | see the C header `capi/include/ricemath_conv.h`. |
| `y` | real vector | y unit | values. | see the C header `capi/include/ricemath_conv.h`. |
| `limits` | real vector of 5 | mixed | min_height, min_prominence, min_distance, min_width and width_fraction; NaN means no limit. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A matrix with one row for each peak and 10 columns: index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
x = (0:8)';
y = [0; 1; 2; 3; 4; 3; 2; 1; 0];
p = ricemath.conv.find_peaks(x, y, [NaN NaN NaN NaN 0.5]);
fprintf('%d %g\n', p(1, 1), p(1, 2));
```

Printed:

```text
4 4
```

### peak_area

- **In plain words:** Gives the area under the curve between two axis values.

- **Call:** `ricemath.conv.peak_area(x, y, lo, hi)`

  Two-output form: `[result, err] = ricemath.conv.peak_area(x, y, lo, hi)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | x unit | positions. | see the C header `capi/include/ricemath_conv.h`. |
| `y` | real vector | y unit | values. | see the C header `capi/include/ricemath_conv.h`. |
| `lo` | real scalar | x unit | start. | see the C header `capi/include/ricemath_conv.h`. |
| `hi` | real scalar | x unit | end. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A real number.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
x = (0:8)';
y = [0; 1; 2; 3; 4; 3; 2; 1; 0];
fprintf('%g\n', ricemath.conv.peak_area(x, y, 0, 8));
```

Printed:

```text
16
```

### peak_area_baseline

- **In plain words:** Gives the area of a peak above the straight line between its two limits.

- **Call:** `ricemath.conv.peak_area_baseline(x, y, lo, hi)`

  Two-output form: `[result, err] = ricemath.conv.peak_area_baseline(x, y, lo, hi)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | x unit | positions. | see the C header `capi/include/ricemath_conv.h`. |
| `y` | real vector | y unit | values. | see the C header `capi/include/ricemath_conv.h`. |
| `lo` | real scalar | x unit | start. | see the C header `capi/include/ricemath_conv.h`. |
| `hi` | real scalar | x unit | end. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A real number.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
x = (0:8)';
y = [0; 1; 2; 3; 4; 3; 2; 1; 0];
fprintf('%g\n', ricemath.conv.peak_area_baseline(x, y, 0, 8));
```

Printed:

```text
16
```

### peak_area_u

- **In plain words:** Does the same as `peak_area` and also gives the uncertainty of the area.

- **Call:** `ricemath.conv.peak_area_u(x, y, lo, hi, std_y)`

  Two-output form: `[result, err] = ricemath.conv.peak_area_u(x, y, lo, hi, std_y)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | x unit | positions. | see the C header `capi/include/ricemath_conv.h`. |
| `y` | real vector | y unit | values. | see the C header `capi/include/ricemath_conv.h`. |
| `lo` | real scalar | x unit | start. | see the C header `capi/include/ricemath_conv.h`. |
| `hi` | real scalar | x unit | end. | see the C header `capi/include/ricemath_conv.h`. |
| `std_y` | real scalar or vector | y unit | standard uncertainty of `y`. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A struct with the fields `value` and `std_dev`.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
x = (0:8)';
y = [0; 1; 2; 3; 4; 3; 2; 1; 0];
r = ricemath.conv.peak_area_u(x, y, 0, 8, 0.1);
fprintf('%g %.4f\n', r.value, r.std_dev);
```

Printed:

```text
16 0.2739
```

### peak_area_baseline_u

- **In plain words:** Does the same as `peak_area_baseline` and also gives the uncertainty of the area.

- **Call:** `ricemath.conv.peak_area_baseline_u(x, y, lo, hi, std_y)`

  Two-output form: `[result, err] = ricemath.conv.peak_area_baseline_u(x, y, lo, hi, std_y)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real vector | x unit | positions. | see the C header `capi/include/ricemath_conv.h`. |
| `y` | real vector | y unit | values. | see the C header `capi/include/ricemath_conv.h`. |
| `lo` | real scalar | x unit | start. | see the C header `capi/include/ricemath_conv.h`. |
| `hi` | real scalar | x unit | end. | see the C header `capi/include/ricemath_conv.h`. |
| `std_y` | real scalar or vector | y unit | standard uncertainty of `y`. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A struct with the fields `value` and `std_dev`.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
x = (0:8)';
y = [0; 1; 2; 3; 4; 3; 2; 1; 0];
r = ricemath.conv.peak_area_baseline_u(x, y, 0, 8, 0.1);
fprintf('%g %.4f\n', r.value, r.std_dev);
```

Printed:

```text
16 0.5612
```

### peak_resolution

- **In plain words:** Tells how well two neighbour peaks are separated.

- **Call:** `ricemath.conv.peak_resolution(first, second)`

  Two-output form: `[result, err] = ricemath.conv.peak_resolution(first, second)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `first` | real vector of 10 | mixed | a peak, as one row of `find_peaks`. | see the C header `capi/include/ricemath_conv.h`. |
| `second` | real vector of 10 | mixed | a peak, as one row of `find_peaks`. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A real number, with no unit.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
a = [0; 1; 0; 0; 0; 0; 0; 2; 0; 0];
b = [0; 7; 0; 0; 0; 0; 0; 4; 0; 0];
fprintf('%g\n', ricemath.conv.peak_resolution(a, b));
```

Printed:

```text
2
```

### peak_resolution_u

- **In plain words:** Does the same as `peak_resolution` and also gives the uncertainty of `R`.

- **Call:** `ricemath.conv.peak_resolution_u(first, second, std_position, std_width)`

  Two-output form: `[result, err] = ricemath.conv.peak_resolution_u(first, second, std_position, std_width)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `first` | real vector of 10 | mixed | a peak. | see the C header `capi/include/ricemath_conv.h`. |
| `second` | real vector of 10 | mixed | a peak. | see the C header `capi/include/ricemath_conv.h`. |
| `std_position` | real vector of 2 | x unit | standard uncertainty of the two positions. | see the C header `capi/include/ricemath_conv.h`. |
| `std_width` | real vector of 2 | x unit | standard uncertainty of the two widths. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A struct with the fields `value` and `std_dev`.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
a = [0; 1; 0; 0; 0; 0; 0; 2; 0; 0];
b = [0; 7; 0; 0; 0; 0; 0; 4; 0; 0];
r = ricemath.conv.peak_resolution_u(a, b, [0.1 0.2], [0.2 0.1]);
fprintf('%g %.4f\n', r.value, r.std_dev);
```

Printed:

```text
2 0.1054
```

### noise_std

- **In plain words:** Measures the noise of a stretch of the curve that holds no peak.

- **Call:** `ricemath.conv.noise_std(y)`

  Two-output form: `[result, err] = ricemath.conv.noise_std(y)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | real vector | y unit | values. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A real number.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
fprintf('%.4f\n', ricemath.conv.noise_std([0.75; 2.25; 1; 0.25; 1.75; 0.5; 1.25]));
```

Printed:

```text
0.7050
```

### peak_snr

- **In plain words:** Gives the signal-to-noise ratio of a peak.

- **Call:** `ricemath.conv.peak_snr(peak, noise)`

  Two-output form: `[result, err] = ricemath.conv.peak_snr(peak, noise)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `peak` | real vector of 10 | mixed | a peak. | see the C header `capi/include/ricemath_conv.h`. |
| `noise` | real scalar | y unit | noise value, above 0. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A real number, with no unit.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
p = [0; 0; 0; 0; 9; 0; 0; 0; 0; 0];
fprintf('%g\n', ricemath.conv.peak_snr(p, 3));
```

Printed:

```text
3
```

### peak_snr_u

- **In plain words:** Does the same as `peak_snr` and also gives the uncertainty of the ratio.

- **Call:** `ricemath.conv.peak_snr_u(peak, noise, std_prominence, std_noise)`

  Two-output form: `[result, err] = ricemath.conv.peak_snr_u(peak, noise, std_prominence, std_noise)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `peak` | real vector of 10 | mixed | a peak. | see the C header `capi/include/ricemath_conv.h`. |
| `noise` | real scalar | y unit | noise value, above 0. | see the C header `capi/include/ricemath_conv.h`. |
| `std_prominence` | real scalar | y unit | standard uncertainty of the prominence. | see the C header `capi/include/ricemath_conv.h`. |
| `std_noise` | real scalar | y unit | standard uncertainty of the noise. | see the C header `capi/include/ricemath_conv.h`. |

- **Result:** A struct with the fields `value` and `std_dev`.
- **Errors:** An argument that is not valid (for example a length is 0, the lengths of two vectors differ, or a peak does not have 10 values) raises `ricemath:conv:invalid_input`; a length that is too large raises `ricemath:conv:no_value`. Correct the argument named in `err.field`.
- **Example:**

```matlab
p = [0; 0; 0; 0; 9; 0; 0; 0; 0; 0];
r = ricemath.conv.peak_snr_u(p, 3, 0.6, 0.3);
fprintf('%g %.4f\n', r.value, r.std_dev);
```

Printed:

```text
3 0.3606
```

## Errors

Each function has two forms:

- `result = ricemath.conv.NAME(...)` raises an error when the C library fails. Catch it with `try` and `catch`.
- `[result, err] = ricemath.conv.NAME(...)` does not raise for a C failure. It returns `result = []` and an error struct in `err`. On success `err` is `[]`.

The error identifier is `ricemath:conv:<kind_name>`. These identifiers exist:

| Identifier | Cause |
|---|---|
| `ricemath:conv:invalid_input` | An argument fails a check, for example a mode that is not 0, 1 or 2. |
| `ricemath:conv:no_value` | A required length is too large to represent. |
| `ricemath:conv:null_pointer` | The gateway passed an empty pointer. Report this as a fault. |
| `ricemath:conv:panic` | The core stopped on an internal fault. Report this as a fault. |
| `ricemath:conv:unknown_error` | The C library returned a code that is not known. |

A wrong shape, class, argument count or out-of-range whole number always raises an error, in both forms.
The error struct has these fields:

| Field | Meaning |
|---|---|
| `status` | Full C status code, including the argument position |
| `kind_name` | Kind name; it is the end of the identifier |
| `position` | Zero-based argument position, or -1 when none |
| `field`, `reason` | Name of the argument and the reason |
| `message` | Display text: `invalid input <field>: <reason>` or `<kind>: <reason>` |
| `expected`, `found`, `index` | Optional whole numbers, present only when the C library sets them |
| `expected_value`, `found_value` | Optional `double` values, present only when the C library sets them |

Catch an error like this:

```matlab
try
    ricemath.conv.convolve([1, 2, 3], [1, 2, 3, 4], 2);
catch caught
    fprintf('%s\n', caught.identifier);
end
```

Printed:

```text
ricemath:conv:invalid_input
```

## Number types

- Inputs are real `double` or `single` arrays. A call with all `double` inputs uses the 64-bit C function and returns `double`.
- If any input is `single`, the call uses the 32-bit C function and returns `single`.
- Complex, sparse and integer-class arrays (such as `int32`) are rejected.
- Whole-number arguments (lengths, modes, counts) are given as floating-point values that hold finite whole numbers in range.
- `mode`: 0 is full, 1 is same, 2 is valid. `method`: 0 is direct, 1 is FFT, 2 is overlap-add. `complex` and `finite` are flags 0 or 1.
- `full` keeps every output. `same` keeps the signal length. `valid` keeps the positions where the whole kernel fits, and it rejects a kernel longer than the signal.
- Sample functions accept row or column vectors and return a column vector. Length helpers broadcast compatible arrays and return the broadcast shape.
- Grid and axis calls take samples flattened in row-major order. Reshape and transpose MATLAB matrices to that layout.
- Large whole numbers can round when they are stored as `double` or `single`.

## Accuracy

The checks compared the MEX output with the output of the Rust core for the same fixed test cases, in both `double` and `single`. They compared the exact bits of every output value, including NaN cases, and the error codes and detail fields. The largest difference was 0 bits: the results are identical.
Direct sums keep a non-finite input in the outputs that use it. FFT methods spread NaN across the whole result. Automatic selection uses direct sums for non-finite input.

## Release notes

No registry release exists for this language. The notes below are what a MATLAB or Octave user can see, newest first.

- Core 0.1.1 (2026-12-08): keeps the convolution, correlation, streaming, and recovery API of 0.1.0.
- Core 0.1.0 (2026-12-07): adds direct, FFT, overlap-add, circular, automatic, and Wiener functions and length helpers. MATLAB and Octave support real double and single precision.

Read the full list in [CHANGELOG.md](https://github.com/ricemath/ricemath-conv/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-conv/issues).

Not in this language: convolve_exact, exact_scratch_len, circular_convolve_3d, convolve_3d, convolve_3d_u, output_len_3d, u3_work_len, tikhonov_lcurve, tikhonov_lcurve_u

Reason: this language page does not wrap the exact-integer, three-dimensional and L-curve functions yet; they exist in the Rust library only.



## Uncertainties, volumes and exact integers

Measured-sample functions with a corresponding `_u` form accept optional `std_dev`
and, for convolution and correlation, optional `std_dev_k` after their usual inputs.
The kernel uncertainty defaults to zero. Supply one standard uncertainty for all samples,
or one per sample, in the same unit as that input. Values must be finite and nonnegative;
invalid signal uncertainties name `std_dev`. Sample errors are independent.
The result is a structure with `values` and `std_dev` column vectors, in the usual
output unit. Its values have the same bits as a call without uncertainty.
Zero input uncertainties give zero output uncertainties. Linear propagation is exact;
GCV score uncertainty uses the first derivative. Deconvolution holds the kernel and
regularisation fixed and does not include regularisation bias.

The explicit `_u` calls below expose the same operation. Their real input arrays may be
`single` or `double`. Work buffers are private. Modes are 0 full, 1 same and 2 valid.
Three-dimensional shapes contain three positive integer dimensions; samples are flattened
in row-major order. Length helpers return counts in samples, except `exact_scratch_len`,
which returns a count of 64-bit workspace words.

| Call | Result |
|---|---|
| `ricemath.conv.circular_convolve_3d(x, shape, k, k_shape)` | Sample column vector in signal units times kernel units. |
| `ricemath.conv.circular_convolve_u(x, k, std_dev, std_dev_k)` | Standard uncertainty structure (`values`, `std_dev`). |
| `ricemath.conv.circular_correlate_u(x, k, std_dev, std_dev_k)` | Standard uncertainty structure (`values`, `std_dev`). |
| `ricemath.conv.convolve_3d(x, shape, k, k_shape, mode[, std_dev])` | Sample column vector in signal units times kernel units. |
| `ricemath.conv.convolve_3d_u(x, shape, k, k_shape, std_dev, std_dev_k, mode)` | Standard uncertainty structure (`values`, `std_dev`). |
| `ricemath.conv.convolve_exact(x, k)` | Exact signed 128-bit products in `hi` (int64) and `lo` (uint64) columns; value = hi * 2^64 + lo. Inputs must be int64. |
| `ricemath.conv.convolve_u(x, k, std_dev, std_dev_k, mode)` | Standard uncertainty structure (`values`, `std_dev`). |
| `ricemath.conv.correlate_u(x, k, std_dev, std_dev_k, mode)` | Standard uncertainty structure (`values`, `std_dev`). |
| `ricemath.conv.exact_scratch_len(nx, nk)` | Integer buffer length, with no physical unit. |
| `ricemath.conv.fftconvolve_u(x, k, std_dev, std_dev_k, mode)` | Standard uncertainty structure (`values`, `std_dev`). |
| `ricemath.conv.fftcorrelate_u(x, k, std_dev, std_dev_k, mode)` | Standard uncertainty structure (`values`, `std_dev`). |
| `ricemath.conv.oaconvolve_u(x, k, std_dev, std_dev_k, mode)` | Standard uncertainty structure (`values`, `std_dev`). |
| `ricemath.conv.oacorrelate_u(x, k, std_dev, std_dev_k, mode)` | Standard uncertainty structure (`values`, `std_dev`). |
| `ricemath.conv.output_len_3d(shape, k_shape, mode)` | Integer buffer length, with no physical unit. |
| `ricemath.conv.tikhonov_gcv_u(y, k, lambda, std_dev)` | Standard uncertainty structure (`values`, `std_dev`). |
| `ricemath.conv.tikhonov_lcurve(y, k[, std_dev])` | Recovered samples in the signal unit in `values`, selected `lambda` in squared kernel units. |
| `ricemath.conv.tikhonov_lcurve_u(y, k, std_dev)` | Recovered samples in the signal unit in `values`, selected `lambda` in squared kernel units, and `std_dev` in the signal unit. |
| `ricemath.conv.u3_work_len(shape, k_shape, mode)` | Integer buffer length, with no physical unit. |
| `ricemath.conv.u_work_len(nx, nk, mode)` | Integer buffer length, with no physical unit. |
| `ricemath.conv.wiener_deconvolve_nsr_u(y, k, nsr, std_dev)` | Standard uncertainty structure (`values`, `std_dev`). |
| `ricemath.conv.wiener_deconvolve_u(y, k, snr, std_dev)` | Standard uncertainty structure (`values`, `std_dev`). |

Example with standard uncertainties in the sample unit:

```matlab
result = ricemath.conv.convolve(2, 3, 0, 0.5);
fprintf('%g +/- %g\n', result.values, result.std_dev);
```

Printed:

```text
6 +/- 1.5
```


## Technical notes

The gateway passes samples to the same C functions as the other bindings. See the [C page](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md).
Buffers and sample counts from C are managed by the gateway. Streaming calls start with zero history on each call. No stream state stays between calls.
`build_pkg` copies the source, wrappers, prebuilt MEX file, DESCRIPTION, both licence files and an INDEX into a staging folder. It removes the staging folder on success or failure and returns `ricemath-conv-0.1.2.tar.gz`.
Generated files in `matlab/generated` must never be hand edited. `python3 -I tools/matlab/gen_mex.py --check` checks them. MATLAB lint exceptions use only `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.
The gate does not run MATLAB. It builds the MEX file and runs every `matlab/tests/test_*.m` in Octave:

```sh
RICEMATH_CONV_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` runs each example of this page and compares its printed output with the page. It also checks the script below and every function name that the generator lists. `test_pkg.m` builds, installs and uses the package in a child process.

Run `matlab/examples/example.m` after adding the paths. Its output uses `%.12g` formatting.

```matlab
% Typical real-valued calls through the MEX gateway.
% Copyright (c) 2026 Kevin J. Rice

fprintf('version %s\n', ricemath.conv.version());
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.convolve(x, k, 0);
fprintf('convolve:');
fprintf(' %.12g', y);
fprintf('\n');
y = ricemath.conv.fftconvolve(x, k, 1);
fprintf('fftconvolve same:');
fprintf(' %.12g', y);
fprintf('\n');
y = ricemath.conv.circular_correlate(x, k);
fprintf('circular_correlate:');
fprintf(' %.12g', y);
fprintf('\n');
y = ricemath.conv.direct_fir(single(x), single(k));
fprintf('direct_fir single:');
fprintf(' %.12g', y);
fprintf('\n');
[result, err] = ricemath.conv.output_len(2, 1, 9);
assert(isempty(result));
fprintf('output_len status %.12g: %s\n', err.status, err.message);
```

<!-- expected output of matlab/examples/example.m -->
```text
version 0.1.2
convolve: 0.5 1.25 2 2.75 1
fftconvolve same: 0.5 1.25 2 2.75
circular_correlate: 1 1.75 2.5 2.25
direct_fir single: 0.5 1.25 2 2.75 1
output_len status 769: invalid input mode: must be 0, 1 or 2
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
