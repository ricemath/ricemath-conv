# ricemathconv: ricemath-conv for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This package helps an R program work with a list of measurements.
It can smooth sudden changes in the list.
It can find where a known pattern best matches the measurements.
It can also estimate the original measurements after a known effect has spread them out.

## Install

You need R, the Rust tools (cargo), a C compiler and GNU make, on Linux.
The package builds against the C library in a copy of the source. Run these commands:

```sh
git clone https://github.com/ricemath/ricemath-conv
cd ricemath-conv
cargo build --release -p ricemath-conv-capi
RICEMATH_CONV_CPPFLAGS="-I$PWD/capi/include" \
RICEMATH_CONV_LIBS="$PWD/target/release/libricemath_conv_capi.a" \
R CMD INSTALL r
```

## Example

This program smooths five room temperatures by averaging each pair of neighbors.

```r
library(ricemathconv)
temperature <- c(20, 22, 27, 23, 24)
print(conv_convolve(temperature, c(0.5, 0.5), mode = "valid"))
```

Output:

```text
[1] 21.0 24.5 25.0 23.5
```

## How to read an error

A rejected input stops the call with an error of class `ricemath_error`. R goes on running.
The message names the input and the reason.
The error also has the fields `field` (the input), `reason`, `kind` and `code`.

```r
result <- tryCatch(
  conv_convolve(c(1, 2, 3), numeric()),
  ricemath_error = function(e) e
)
print(result$field)
```

Output:

```text
[1] "k"
```

`conv_error_kind(code)` gives the number of the error kind, `conv_error_kind_name(code)` gives its name,
and `conv_version()` gives the version of the library.

## Words and units

A sample is one value of a signal. A kernel is a short list of weights.
Let U be the unit of the signal and V the unit of the kernel.
A convolution or correlation result has the unit U·V. Lengths count elements.
Every function below also takes `single = FALSE`; `TRUE` computes in 32-bit precision.

In most functions, `x` is a numeric vector of samples in U and `k` is a numeric vector of weights
in V, each with at least one value. `mode` is `"full"` (the default), `"same"` or `"valid"`;
`"valid"` needs the kernel to be no longer than the signal.

## Functions

### convolve

**In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

**Call:** `conv_convolve(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector in U·V. Its length is `conv_output_len(length(x), length(k), mode)`.

### correlate

**In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

**Call:** `conv_correlate(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector of scores in U·V, with the length that `mode` gives.

### fftconvolve

**In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

**Call:** `conv_fftconvolve(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector in U·V, with the length that `mode` gives.

### fftcorrelate

**In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

**Call:** `conv_fftcorrelate(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector of scores in U·V, with the length that `mode` gives.

### oaconvolve

**In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

**Call:** `conv_oaconvolve(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector in U·V, with the length that `mode` gives.

### oacorrelate

**In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

**Call:** `conv_oacorrelate(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector of scores in U·V, with the length that `mode` gives.

### convolve_auto

**In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

**Call:** `conv_convolve_auto(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector in U·V, with the length that `mode` gives.

### correlate_auto

**In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

**Call:** `conv_correlate_auto(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector of scores in U·V, with the length that `mode` gives.

### circular_convolve

**In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

**Call:** `conv_circular_convolve(x, k)`

**Inputs:** `x` in U, `k` in V, no longer than `x`.

**Result:** A numeric vector in U·V, as long as `x`.

### circular_correlate

**In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

**Call:** `conv_circular_correlate(x, k)`

**Inputs:** `x` in U, `k` in V, no longer than `x`.

**Result:** A numeric vector of scores in U·V, as long as `x`.

### circular_convolve_2d

**In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

**Call:** `conv_circular_convolve_2d(x, k)`

**Inputs:** `x`: a numeric matrix in U. `k`: a numeric matrix in V, no larger than `x` in either direction.

**Result:** A matrix in U·V with the shape of `x`.

### circular_correlate_2d

**In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

**Call:** `conv_circular_correlate_2d(x, k)`

**Inputs:** `x`: a numeric matrix in U. `k`: a numeric matrix in V, no larger than `x` in either direction.

**Result:** A matrix of scores in U·V with the shape of `x`.

### convolve_batch

**In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

**Call:** `conv_convolve_batch(x, k, mode = "full")`

**Inputs:** `x`: a list of numeric vectors in U, none empty. `k` in V, `mode`.

**Result:** A list with one vector in U·V for each record of `x`, with the same names.

### correlate_batch

**In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

**Call:** `conv_correlate_batch(x, k, mode = "full")`

**Inputs:** `x`: a list of numeric vectors in U, none empty. `k` in V, `mode`.

**Result:** A list with one vector of scores in U·V for each record of `x`, with the same names.

### convolve_axis

**In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

**Call:** `conv_convolve_axis(x, k, axis, mode = "full")`

**Inputs:** `x`: a numeric matrix in U. `k` in V. `axis`: `0` filters each column, `1` filters each row. `mode`.

**Result:** A matrix in U·V. The filtered direction has the length that `mode` gives.

### correlate_axis

**In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

**Call:** `conv_correlate_axis(x, k, axis, mode = "full")`

**Inputs:** `x`: a numeric matrix in U. `k` in V. `axis`: `0` searches each column, `1` searches each row. `mode`.

**Result:** A matrix of scores in U·V. The searched direction has the length that `mode` gives.

### overlap_save

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Call:** `conv_overlap_save(x, k, block)`

**Inputs:** `x` in U, `k` in V. `block`: group length in samples, at least 1.

**Result:** `length(x) + length(k) - 1` samples in U·V.

### direct_fir

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Call:** `conv_direct_fir(x, k)`

**Inputs:** `x` in U, `k` in V.

**Result:** `length(x) + length(k) - 1` samples in U·V.

### wiener_deconvolve

**In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

**Call:** `conv_wiener_deconvolve(y, k, snr)`

**Inputs:** `y`: observed samples in U; the length is a power of two. `k`: weights with no unit, no longer than `y`. `snr`: signal-to-noise power ratio, finite and above zero.

**Result:** `length(y)` estimated samples in U.

### wiener_deconvolve_nsr

**In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

**Call:** `conv_wiener_deconvolve_nsr(y, k, nsr)`

**Inputs:** `y` and `k` as for `wiener_deconvolve`. `nsr`: `length(y)` noise-to-signal power ratios, finite and above zero.

**Result:** `length(y)` estimated samples in U.

### tikhonov_gcv

**In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

**Call:** `conv_tikhonov_gcv(y, k, lambda)`

**Inputs:** `y` and `k` as for `wiener_deconvolve`. `lambda`: smoothing strength, no unit, finite and above zero.

**Result:** One score in U². A smaller score shows a better setting by this rule.

### richardson_lucy

**In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

**Call:** `conv_richardson_lucy(y, k, iterations)`

**Inputs:** `y`: samples in U, finite and not negative. `k`: weights with no unit, finite, not negative, sum above zero, no longer than `y`. `iterations`: at least 1.

**Result:** `length(y)` estimated samples in U.

### method_cost

**In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

**Call:** `conv_method_cost(method, nx, nk, complex = FALSE)`

**Inputs:** `method`: `"direct"`, `"fft"` or `"overlap_add"`. `nx` and `nk`: signal and kernel lengths in samples, at least 1. `complex`: TRUE for complex samples.

**Result:** An estimated count of operations, with no unit. It is not a time.

### choose_method

**In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

**Call:** `conv_choose_method(nx, nk, complex = FALSE, finite = TRUE)`

**Inputs:** `nx` and `nk`: signal and kernel lengths in samples, at least 1. `complex`: TRUE for complex samples. `finite`: TRUE when every sample is finite.

**Result:** `"direct"`, `"fft"` or `"overlap_add"`.

### output_len

**In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

**Call:** `conv_output_len(nx, nk, mode = "full")`

**Inputs:** `nx` and `nk`: signal and kernel lengths in samples, at least 1. `mode`.

**Result:** The number of output samples.

### fft_len

**In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

**Call:** `conv_fft_len(nx, nk)`

**Inputs:** `nx` and `nk`: signal and kernel lengths in samples, at least 1.

**Result:** A transform length in samples.

### fft_scratch_len

**In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

**Call:** `conv_fft_scratch_len(nx, nk)`

**Inputs:** `nx` and `nk`: signal and kernel lengths in samples, at least 1.

**Result:** A number of complex work elements.

### oa_block_len

**In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

**Call:** `conv_oa_block_len(nx, nk)`

**Inputs:** `nx` and `nk`: signal and kernel lengths in samples, at least 1.

**Result:** A block length in samples.

### oa_scratch_len

**In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

**Call:** `conv_oa_scratch_len(nx, nk)`

**Inputs:** `nx` and `nk`: signal and kernel lengths in samples, at least 1.

**Result:** A number of complex work elements.

### stream_scratch_len

**In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

**Call:** `conv_stream_scratch_len(nk, block)`

**Inputs:** `nk`: kernel length. `block`: group length. Both in samples, at least 1.

**Result:** A number of complex work elements.

### wiener_scratch_len

**In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

**Call:** `conv_wiener_scratch_len(ny)`

**Inputs:** `ny`: signal length in samples, a power of two.

**Result:** A number of complex work elements.

Not in this language: `OverlapSave::new`, `OverlapSave::process`, `OverlapSave::flush`, `DirectFir::new`, `DirectFir::process`, `DirectFir::flush`, `Complex::new`, `Complex::conj`, `Complex::scale`, `Complex::norm_sqr`, `Complex::abs`, `Complex::is_finite`, `Float::from_f64`, `Float::to_f64`, `Float::abs`, `Float::sqrt`, `Float::hypot`, `Float::is_finite`, `Sample::conj`, `Sample::to_complex`, `Sample::from_complex`, `Sample::scale`, `Sample::modulus`, `Sample::is_finite`, convolve_u, correlate_u, fftconvolve_u, fftcorrelate_u, oaconvolve_u, oacorrelate_u, circular_convolve_u, circular_correlate_u, u_work_len, wiener_deconvolve_u, wiener_deconvolve_nsr_u, tikhonov_gcv_u

The exact, 3-D and L-curve C functions are available.

Reason: this language page does not wrap the exact-integer, three-dimensional and L-curve functions yet; they exist in the Rust library only.

## Release notes

- 0.1.1: first R package.

## Source

The source folder is <https://github.com/ricemath/ricemath-conv/tree/main/r>.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Added C functions and uncertainties

The bindings call the C library and preserve its arithmetic and input checks.
Samples have the caller's sample unit; kernels have the caller's kernel unit.
Convolution outputs have their product unit. Standard uncertainties have the
same unit as the associated value. Lengths, dimensions and modes are dimensionless.
Sample errors are independent. For convolution with uncertainty in both inputs,
the exact variance includes the product of the two variances. Deconvolution
propagates noise through the selected linear inverse filter; selection of a
regularization parameter is held fixed. No uncertainty in that selection is included.
GCV score uncertainty uses the first derivative. Inverse calls propagate sample
uncertainty with the selected regularization held fixed. Their values have the
observed-sample unit divided by the kernel unit; GCV scores have squared
observed-sample units. SNR and NSR are dimensionless.
The current C header exposes real f64 and f32 samples. It does not expose complex
uncertainty or amplitude/phase helpers.

`std_dev` and `std_dev_k` accept a scalar or one value per sample. Values must be
finite and nonnegative. Errors name `std_dev` (or `std_dev_k` for kernel errors).
The `_u` calls produce the same value bits as their ordinary counterparts.
Zero input uncertainties give zero output uncertainty.

Use optional `std_dev` and `std_dev_k` on ordinary convolution calls. The result is a list with `value` and `std_dev`. `conv_tikhonov_lcurve` returns the solution and lambda.

Every header function also has an explicit `conv_c_` interface in `R/native.R`, with the C argument order and caller-supplied numeric output buffers; omit only `detail`. The result is a named list of output buffers. Integer 64-bit inputs and outputs of exact convolution are decimal character vectors, preserving every bit. Scratch is a numeric vector sized in complex elements.

```r
r <- conv_convolve(c(1, 2, 3), c(1, 2), std_dev = 0.125)
cat(r$value[1], "+/-", r$std_dev[1], "\n")
```

- `conv_c_fft_len(nx, nk, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_fft_len_f32(nx, nk, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_fft_scratch_len(nx, nk, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_fft_scratch_len_f32(nx, nk, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_oa_block_len(nx, nk, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_oa_block_len_f32(nx, nk, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_oa_scratch_len(nx, nk, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_oa_scratch_len_f32(nx, nk, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_stream_scratch_len(nk, block, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_stream_scratch_len_f32(nk, block, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_wiener_scratch_len(ny, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_wiener_scratch_len_f32(ny, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_circular_convolve(x, nx, k, nk, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_circular_convolve_f32(x, nx, k, nk, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_circular_correlate(x, nx, k, nk, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_circular_correlate_f32(x, nx, k, nk, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_circular_convolve_2d(x, nx, rows, k, nk, k_rows, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_circular_convolve_2d_f32(x, nx, rows, k, nk, k_rows, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_circular_correlate_2d(x, nx, rows, k, nk, k_rows, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_circular_correlate_2d_f32(x, nx, rows, k, nk, k_rows, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_convolve(x, nx, k, nk, mode, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_convolve_f32(x, nx, k, nk, mode, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_correlate(x, nx, k, nk, mode, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_correlate_f32(x, nx, k, nk, mode, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_fftconvolve(x, nx, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_fftconvolve_f32(x, nx, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_fftcorrelate(x, nx, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_fftcorrelate_f32(x, nx, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_output_len(nx, nk, mode, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_output_len_f32(nx, nk, mode, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_method_cost(method, nx, nk, complex, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_method_cost_f32(method, nx, nk, complex, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_choose_method(nx, nk, complex, finite, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_choose_method_f32(nx, nk, complex, finite, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_oaconvolve(x, nx, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_oaconvolve_f32(x, nx, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_oacorrelate(x, nx, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_oacorrelate_f32(x, nx, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_convolve_auto(x, nx, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_convolve_auto_f32(x, nx, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_correlate_auto(x, nx, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_correlate_auto_f32(x, nx, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_convolve_batch(x, nx, lens, nlens, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_convolve_batch_f32(x, nx, lens, nlens, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_correlate_batch(x, nx, lens, nlens, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_correlate_batch_f32(x, nx, lens, nlens, k, nk, mode, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_convolve_axis(x, nx, shape, axis, k, nk, mode, scratch, nscratch, lane, nlane, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_convolve_axis_f32(x, nx, shape, axis, k, nk, mode, scratch, nscratch, lane, nlane, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_correlate_axis(x, nx, shape, axis, k, nk, mode, scratch, nscratch, lane, nlane, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_correlate_axis_f32(x, nx, shape, axis, k, nk, mode, scratch, nscratch, lane, nlane, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_overlap_save(x, nx, k, nk, block, scratch, nscratch, history, nhistory, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_overlap_save_f32(x, nx, k, nk, block, scratch, nscratch, history, nhistory, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_direct_fir(x, nx, k, nk, history, nhistory, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_direct_fir_f32(x, nx, k, nk, history, nhistory, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_wiener_deconvolve(y, ny, k, nk, snr, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_wiener_deconvolve_f32(y, ny, k, nk, snr, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_wiener_deconvolve_nsr(y, ny, k, nk, nsr, nnsr, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_wiener_deconvolve_nsr_f32(y, ny, k, nk, nsr, nnsr, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_tikhonov_gcv(y, ny, k, nk, lambda, scratch, nscratch, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_tikhonov_gcv_f32(y, ny, k, nk, lambda, scratch, nscratch, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_richardson_lucy(y, ny, k, nk, iterations, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_richardson_lucy_f32(y, ny, k, nk, iterations, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_u_work_len(nx, nk, mode, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_u_work_len_f32(nx, nk, mode, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_convolve_u(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_convolve_u_f32(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_correlate_u(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_correlate_u_f32(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_fftconvolve_u(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_fftconvolve_u_f32(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_fftcorrelate_u(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_fftcorrelate_u_f32(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_oaconvolve_u(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_oaconvolve_u_f32(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_oacorrelate_u(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_oacorrelate_u_f32(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_circular_convolve_u(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, out_std, nout_std, work, nwork, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_circular_convolve_u_f32(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, out_std, nout_std, work, nwork, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_circular_correlate_u(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, out_std, nout_std, work, nwork, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_circular_correlate_u_f32(x, nx, k, nk, std_dev, nstd_dev, std_dev_k, nstd_dev_k, out_std, nout_std, work, nwork, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_wiener_deconvolve_u(y, ny, k, nk, snr, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_wiener_deconvolve_u_f32(y, ny, k, nk, snr, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_wiener_deconvolve_nsr_u(y, ny, k, nk, nsr, nnsr, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_wiener_deconvolve_nsr_u_f32(y, ny, k, nk, nsr, nnsr, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_tikhonov_lcurve_u(y, ny, k, nk, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, lambda)`: returns the named output buffers (or metadata scalar).
- `conv_c_tikhonov_lcurve_u_f32(y, ny, k, nk, std_dev, nstd_dev, out_std, nout_std, work, nwork, scratch, nscratch, out, nout, lambda)`: returns the named output buffers (or metadata scalar).
- `conv_c_tikhonov_lcurve(y, ny, k, nk, scratch, nscratch, out, nout, lambda)`: returns the named output buffers (or metadata scalar).
- `conv_c_tikhonov_lcurve_f32(y, ny, k, nk, scratch, nscratch, out, nout, lambda)`: returns the named output buffers (or metadata scalar).
- `conv_c_tikhonov_gcv_u(y, ny, k, nk, lambda, std_dev, nstd_dev, work, nwork, scratch, nscratch, score, score_std)`: returns the named output buffers (or metadata scalar).
- `conv_c_tikhonov_gcv_u_f32(y, ny, k, nk, lambda, std_dev, nstd_dev, work, nwork, scratch, nscratch, score, score_std)`: returns the named output buffers (or metadata scalar).
- `conv_c_output_len_3d(shape, k_shape, mode, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_output_len_3d_f32(shape, k_shape, mode, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_u3_work_len(shape, k_shape, mode, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_u3_work_len_f32(shape, k_shape, mode, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_circular_convolve_3d(x, nx, shape, k, nk, k_shape, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_circular_convolve_3d_f32(x, nx, shape, k, nk, k_shape, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_convolve_3d(x, nx, shape, k, nk, k_shape, mode, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_convolve_3d_f32(x, nx, shape, k, nk, k_shape, mode, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_convolve_3d_u(x, nx, shape, k, nk, k_shape, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_convolve_3d_u_f32(x, nx, shape, k, nk, k_shape, std_dev, nstd_dev, std_dev_k, nstd_dev_k, mode, out_std, nout_std, work, nwork, out, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_exact_scratch_len(nx, nk, out)`: returns the named output buffers (or metadata scalar).
- `conv_c_convolve_exact(x, nx, k, nk, scratch, nscratch, out_lo, out_hi, nout, written)`: returns the named output buffers (or metadata scalar).
- `conv_c_error_kind(code)`: returns the named output buffers (or metadata scalar).
- `conv_c_error_kind_name(code)`: returns the named output buffers (or metadata scalar).
- `conv_c_version()`: returns the named output buffers (or metadata scalar).


### `tikhonov_lcurve`

**In plain words:** Estimates a record before a known filter blurred it, and picks the smoothing strength itself. Use it when you have no good value for the strength.

**Purpose:** Call the C tikhonov_lcurve operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `tikhonov_lcurve_u`

**In plain words:** Does the same as `tikhonov_lcurve` and also tells you how uncertain each estimated sample is. Use it when each observation has a known uncertainty.

**Purpose:** Call the C tikhonov_lcurve_u operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `convolve_exact`

**In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

**Purpose:** Call the C convolve_exact operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `exact_scratch_len`

**In plain words:** Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.

**Purpose:** Call the C exact_scratch_len operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `circular_convolve_3d`

**In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

**Purpose:** Call the C circular_convolve_3d operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `convolve_3d`

**In plain words:** Filters a block of values in three directions. Use it for a volume of measurements.

**Purpose:** Call the C convolve_3d operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `convolve_3d_u`

**In plain words:** Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when each sample has a known uncertainty.

**Purpose:** Call the C convolve_3d_u operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `output_len_3d`

**In plain words:** Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.

**Purpose:** Call the C output_len_3d operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `u3_work_len`

**In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

**Purpose:** Call the C u3_work_len operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.
