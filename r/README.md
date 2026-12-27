# ricemathconv: ricemath-conv for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#vb)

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

## Resampling and smoothing

Each example below starts with `library(ricemathconv)` and this helper, which prints six significant digits:

```r
show <- function(v) cat(signif(v, 6), "\n")
```

### upfirdn_len

**In plain words:** Tells you how many samples `upfirdn` writes.

**Call:** `conv_upfirdn_len(nx, nh, up, down)`

**Inputs:** `nx`: number of samples in `x`; `nh`: number of filter taps; `up`: integer, at least 1: the factor that inserts zeros; `down`: integer, at least 1: keep one sample in each group of `down`. Add `single = TRUE` to call the 32-bit function.

**Result:** A number: the length of the `upfirdn` result.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
print(conv_upfirdn_len(3, 3, 2, 1))
```

Printed result:

```text
[1] 7
```

**Method:** It applies the closed-form length of the zero-stuffed convolution.

### upfirdn

**In plain words:** Inserts zeros, filters, and keeps one sample in each group. Use it with a filter of your own.

**Call:** `conv_upfirdn(x, h, up = 1, down = 1)`

**Inputs:** `x`: signal samples in `U`, not empty; `h`: filter taps, not empty; `up`: integer, at least 1: the factor that inserts zeros; `down`: integer, at least 1: keep one sample in each group of `down`. Add `single = TRUE` to call the 32-bit function.

**Result:** A numeric vector of `upfirdn_len(..)` samples.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(conv_upfirdn(c(1, 2), c(1, 1), 2, 1))
```

Printed result:

```text
1 1 2 2 
```

**Method:** Each output is one ordered sum over the taps that overlap a sample of `x`.

### upfirdn_u

**In plain words:** Does the same as `upfirdn` and also gives the uncertainty of each output.

**Call:** `conv_upfirdn(x, h, up, down, std_dev = s)`

**Inputs:** `x`: signal samples in `U`; `h`: filter taps; `up`: integer, at least 1: the factor that inserts zeros; `down`: integer, at least 1: keep one sample in each group of `down`; `std_dev`: one standard uncertainty for each sample of `x`; R also takes one number for all samples. Add `single = TRUE` to call the 32-bit function.

**Result:** A list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(conv_upfirdn(c(1, 2), c(1, 1), 2, 1, std_dev = 0.5)$std_dev)
```

Printed result:

```text
0.5 0.5 0.5 0.5 
```

**Method:** Independent errors add in quadrature with the squared taps as weights.

### resample_poly_len

**In plain words:** Tells you how many samples the polyphase resampler writes.

**Call:** `conv_resample_poly_len(nx, up, down)`

**Inputs:** `nx`: number of samples in `x`; `up`: integer, at least 1: the factor that inserts zeros; `down`: integer, at least 1: keep one sample in each group of `down`. Add `single = TRUE` to call the 32-bit function.

**Result:** A number.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
print(conv_resample_poly_len(10, 3, 2))
```

Printed result:

```text
[1] 15
```

**Method:** The length is `ceil(nx * up / down)` after the ratio is reduced.

### kaiser_filter_len

**In plain words:** Tells you how many taps the designed low-pass filter has.

**Call:** `conv_kaiser_filter_len(up, down, half_width)`

**Inputs:** `up`: integer, at least 1: the factor that inserts zeros; `down`: integer, at least 1: keep one sample in each group of `down`; `half_width`: integer, at least 1: taps on each side per unit of the larger factor. Add `single = TRUE` to call the 32-bit function.

**Result:** A number.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
print(conv_kaiser_filter_len(2, 1, 4))
```

Printed result:

```text
[1] 17
```

**Method:** The length is `2 * half_width * max(up, down) + 1` after the ratio is reduced.

### kaiser_lowpass

**In plain words:** Designs the low-pass filter that `resample_poly_kaiser` uses.

**Call:** `conv_kaiser_lowpass(up, down, half_width, beta)`

**Inputs:** `up`: integer, at least 1: the factor that inserts zeros; `down`: integer, at least 1: keep one sample in each group of `down`; `half_width`: integer, at least 1; `beta`: Kaiser shape number from 0 to 100. Add `single = TRUE` to call the 32-bit function.

**Result:** A numeric vector of taps with gain `up`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(length(conv_kaiser_lowpass(2, 1, 4, 6)))
```

Printed result:

```text
17 
```

**Method:** The taps are a windowed sinc with a Kaiser window.

### resample_poly

**In plain words:** Changes the sample rate by `up / down` with a filter of your own and keeps sample 0 at time 0.

**Call:** `conv_resample_poly(x, up, down, h)`

**Inputs:** `x`: signal samples in `U`, not empty; `up`: integer, at least 1: the factor that inserts zeros; `down`: integer, at least 1: keep one sample in each group of `down`; `h`: filter taps with an odd count. Add `single = TRUE` to call the 32-bit function.

**Result:** A numeric vector of `resample_poly_len(..)` samples.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(conv_resample_poly(c(1, 2, 3), 2, 1, c(0.5, 1, 0.5)))
```

Printed result:

```text
1 1.5 2 2.5 3 1.5 
```

**Method:** It sums only the taps that meet a sample of `x`, after it removes the filter delay.

### resample_poly_u

**In plain words:** Does the same as `resample_poly` and also gives the uncertainty of each output.

**Call:** `conv_resample_poly(x, up, down, h, std_dev = s)`

**Inputs:** `x`: signal samples in `U`; `up`: integer, at least 1: the factor that inserts zeros; `down`: integer, at least 1: keep one sample in each group of `down`; `h`: filter taps with an odd count; `std_dev`: one standard uncertainty for each sample of `x`; R also takes one number for all samples. Add `single = TRUE` to call the 32-bit function.

**Result:** A list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(conv_resample_poly(c(1, 2, 3), 2, 1, c(0.5, 1, 0.5), std_dev = 0.1)$std_dev)
```

Printed result:

```text
0.1 0.0707107 0.1 0.0707107 0.1 0.05 
```

**Method:** Independent errors add in quadrature with the squared taps as weights.

### resample_poly_kaiser

**In plain words:** Changes the sample rate by `up / down` with a Kaiser low-pass filter that the library designs. This is the plain call.

**Call:** `conv_resample_poly_kaiser(x, up, down, half_width = 8, beta = 8.6)`

**Inputs:** `x`: signal samples in `U`, not empty; `up`: integer, at least 1: the factor that inserts zeros; `down`: integer, at least 1: keep one sample in each group of `down`; `half_width`: integer, at least 1; `beta`: Kaiser shape number from 0 to 100. Add `single = TRUE` to call the 32-bit function.

**Result:** A numeric vector of `resample_poly_len(..)` samples.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(conv_resample_poly_kaiser(c(1, 2, 3), 2, 1, 2, 5))
```

Printed result:

```text
1 1.51102 2 2.71406 3 1.55994 
```

**Method:** It designs the filter with `kaiser_lowpass` and calls `resample_poly`.

### resample_fourier

**In plain words:** Resamples a periodic signal to a new length.

**Call:** `conv_resample_fourier(x, n_out)`

**Inputs:** `x`: samples of one period in `U`, not empty; `out`: output space: its length is the new sample count (Perl); `n_out` is the new count (R). Add `single = TRUE` to call the 32-bit function.

**Result:** A numeric vector of `n_out` samples.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(conv_resample_fourier(c(1, 2, 3, 4), 6))
```

Printed result:

```text
1 1.38397 2.38397 3 4.11603 3.11603 
```

**Method:** It sums the Fourier terms of the signal at the new sample times.

### resample_fourier_u

**In plain words:** Does the same as `resample_fourier` and also gives the uncertainty of each output.

**Call:** `conv_resample_fourier(x, n_out, std_dev = s)`

**Inputs:** `x`: samples of one period in `U`; `std_dev`: one standard uncertainty for each sample; R also takes one number for all samples. Add `single = TRUE` to call the 32-bit function.

**Result:** A list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(conv_resample_fourier(c(1, 2, 3, 4), 6, std_dev = 0.1)$std_dev)
```

Printed result:

```text
0.1 0.0901388 0.0901388 0.1 0.0901388 0.0901388 
```

**Method:** Independent errors add in quadrature with the squared terms as weights.

### savgol_coeffs_work_len

**In plain words:** Tells you how many `f64` work values `savgol_coeffs` needs.

**Call:** `conv_savgol_coeffs_work_len(window, degree)`

**Inputs:** `window`: odd integer: the number of samples in the window; `degree`: integer below `window`: the polynomial degree. Add `single = TRUE` to call the 32-bit function.

**Result:** A number.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
print(conv_savgol_coeffs_work_len(5, 2))
```

Printed result:

```text
[1] 23
```

**Method:** It is the size of the least-squares system.

### savgol_filter_work_len

**In plain words:** Tells you how many `f64` work values `savgol_filter` and `savgol_filter_u` need.

**Call:** `conv_savgol_filter_work_len(window, degree)`

**Inputs:** `window`: odd integer: the number of samples in the window; `degree`: integer below `window`: the polynomial degree. Add `single = TRUE` to call the 32-bit function.

**Result:** A number.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
print(conv_savgol_filter_work_len(5, 2))
```

Printed result:

```text
[1] 28
```

**Method:** It is the size of the weights plus the edge fits.

### savgol_coeffs

**In plain words:** Gives the weights of a Savitzky-Golay window, for smoothing or for a derivative.

**Call:** `conv_savgol_coeffs(window, degree, deriv = 0, delta = 1)`

**Inputs:** `window`: odd integer: the number of samples in the window; `degree`: integer below `window`: the polynomial degree; `deriv`: integer, at most `degree`: the derivative order; `delta`: sample spacing, above 0. Add `single = TRUE` to call the 32-bit function.

**Result:** A numeric vector of `window` weights.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(conv_savgol_coeffs(5, 2))
```

Printed result:

```text
-0.0857143 0.342857 0.485714 0.342857 -0.0857143 
```

**Method:** It solves the least-squares problem in `double` arithmetic.

### savgol_filter

**In plain words:** Smooths a signal, or takes its derivative, and keeps the height and width of peaks.

**Call:** `conv_savgol_filter(x, window, degree, deriv = 0, delta = 1, edge = "reflect", cval = 0)`

**Inputs:** `x`: samples in `U`, not empty; `window`: odd integer: the number of samples in the window; `degree`: integer below `window`: the polynomial degree; `deriv`: derivative order; `delta`: sample spacing; `edge`: integer `0` reflect, `1` nearest, `2` constant, `3` periodic or `4` polynomial in Perl; the name of the rule in R; `cval`: the value for the constant rule. Add `single = TRUE` to call the 32-bit function.

**Result:** A numeric vector with the length of `x`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(conv_savgol_filter(c(1, 2, 3, 5, 4, 3, 2, 1), 5, 2))
```

Printed result:

```text
1.08571 1.82857 3.42857 4.4 4.25714 3 1.91429 1.08571 
```

**Method:** It sums the window weights in `double` arithmetic.

### savgol_filter_u

**In plain words:** Does the same as `savgol_filter` and also gives the uncertainty of each output.

**Call:** `conv_savgol_filter(x, window, degree, std_dev = s)`

**Inputs:** `x`: samples in `U`; `window`: odd integer: the number of samples in the window; `degree`: integer below `window`: the polynomial degree; `deriv, delta, edge, cval`: as for `savgol_filter`; `std_dev`: one standard uncertainty for each sample; R also takes one number. Add `single = TRUE` to call the 32-bit function.

**Result:** A list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(conv_savgol_filter(c(1, 2, 3, 5, 4, 3, 2, 1), 5, 2, std_dev = 0.1)$std_dev)
```

Printed result:

```text
0.087178 0.0653406 0.0696932 0.0696932 0.0696932 0.0696932 0.0653406 0.087178 
```

**Method:** Independent errors add in quadrature with the squared weights.

### gaussian_kernel_len

**In plain words:** Tells you how many taps a Gaussian kernel has.

**Call:** `conv_gaussian_kernel_len(sigma, truncate = 4)`

**Inputs:** `sigma`: standard deviation of the Gaussian in samples, above 0; `truncate`: radius of the kernel in standard deviations, above 0. Add `single = TRUE` to call the 32-bit function.

**Result:** A number.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
print(conv_gaussian_kernel_len(1, 4))
```

Printed result:

```text
[1] 9
```

**Method:** The length is `2 * floor(truncate * sigma + 0.5) + 1`.

### gaussian_kernel

**In plain words:** Gives the sampled Gaussian kernel or its first or second derivative.

**Call:** `conv_gaussian_kernel(sigma, order = 0, truncate = 4)`

**Inputs:** `sigma`: standard deviation of the Gaussian in samples, above 0; `order`: `0`, `1` or `2`: the derivative order; `truncate`: radius of the kernel in standard deviations, above 0. Add `single = TRUE` to call the 32-bit function.

**Result:** A numeric vector of taps.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(conv_gaussian_kernel(1, 0, 4))
```

Printed result:

```text
0.000133831 0.00443186 0.0539911 0.241971 0.398943 0.241971 0.0539911 0.00443186 0.000133831 
```

**Method:** The taps sample the Gaussian and are scaled to sum to 1 for order 0.

### gaussian_filter_1d

**In plain words:** Blurs a signal with a Gaussian, or takes its smoothed derivative.

**Call:** `conv_gaussian_filter_1d(x, sigma, order = 0, truncate = 4, edge = "reflect", cval = 0)`

**Inputs:** `x`: samples in `U`, not empty; `sigma`: standard deviation of the Gaussian in samples, above 0; `order`: derivative order; `truncate`: radius of the kernel in standard deviations, above 0; `edge`: `0` reflect, `1` nearest, `2` constant, `3` periodic in Perl; the name in R; `cval`: the value for the constant rule. Add `single = TRUE` to call the 32-bit function.

**Result:** A numeric vector with the length of `x`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(conv_gaussian_filter_1d(c(0, 0, 1, 0, 0, 0), 1, 0, 4, "nearest"))
```

Printed result:

```text
0.0539911 0.241971 0.398943 0.241971 0.0539911 0.00443186 
```

**Method:** It convolves with the sampled kernel and the chosen edge rule.

### gaussian_filter_1d_u

**In plain words:** Does the same as `gaussian_filter_1d` and also gives the uncertainty of each output.

**Call:** `conv_gaussian_filter_1d(x, sigma, std_dev = s)`

**Inputs:** `x`: samples in `U`; `sigma`: standard deviation of the Gaussian in samples, above 0; `order, truncate, edge, cval`: as for `gaussian_filter_1d`; `std_dev`: one standard uncertainty for each sample; R also takes one number. Add `single = TRUE` to call the 32-bit function.

**Result:** A list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(conv_gaussian_filter_1d(c(0, 0, 1, 0, 0, 0), 1, 0, 4, "nearest", std_dev = 0.1)$std_dev)
```

Printed result:

```text
0.0742122 0.0557636 0.0531621 0.0531621 0.0557636 0.0742122 
```

**Method:** Independent errors add in quadrature with the squared taps.

### gaussian_filter_2d

**In plain words:** Blurs an image with a Gaussian, or takes a smoothed derivative along one axis.

**Call:** `conv_gaussian_filter(x, sigma, order = NULL, truncate = 4, edge = "reflect", cval = 0)`

**Inputs:** `x`: samples in `U`: a flat list in row-major order in Perl; a matrix in R; `shape`: 2 integers: the axis lengths (Perl; R uses `dim(x)`); `sigma`: 2 standard deviations, above 0 (R accepts one number); `order`: 2 derivative orders; `truncate`: radius of the kernel in standard deviations, above 0; `edge`: `0` reflect, `1` nearest, `2` constant, `3` periodic in Perl; the name in R; `cval`: the value for the constant rule. Add `single = TRUE` to call the 32-bit function.

**Result:** A matrix with the shape of `x`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(conv_gaussian_filter(matrix(2, 3, 4), 1, truncate = 2, edge = "nearest"))
```

Printed result:

```text
2 2 2 2 2 2 2 2 2 2 2 2 
```

**Method:** It filters along each axis in turn with the same kernel rule.

### gaussian_filter_3d

**In plain words:** Blurs a volume with a Gaussian, or takes a smoothed derivative along one axis.

**Call:** `conv_gaussian_filter(x, sigma, order = NULL, truncate = 4, edge = "reflect", cval = 0)`

**Inputs:** `x`: samples in `U`: a flat list in row-major order in Perl; a 3-d array in R; `shape`: 3 integers: the axis lengths (Perl; R uses `dim(x)`); `sigma`: 3 standard deviations, above 0 (R accepts one number); `order`: 3 derivative orders; `truncate`: radius of the kernel in standard deviations, above 0; `edge`: `0` reflect, `1` nearest, `2` constant, `3` periodic in Perl; the name in R; `cval`: the value for the constant rule. Add `single = TRUE` to call the 32-bit function.

**Result:** A 3-d array with the shape of `x`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
show(conv_gaussian_filter(array(2, c(2, 2, 2)), 1, truncate = 2, edge = "nearest"))
```

Printed result:

```text
2 2 2 2 2 2 2 2 
```

**Method:** It filters along each axis in turn with the same kernel rule.

## Baselines and peaks

These functions bind the baseline, peak, noise and peak-area functions of the C library. `conv_find_peaks` returns a matrix with one row for each peak and the columns `index`, `position`, `height`, `fit_height`, `prominence`, `left_base`, `right_base`, `width`, `left_x` and `right_x`; `NA` for a limit means no limit.

### baseline_asls_work_len

**In plain words:** Tells you how many `f64` work values `baseline_asls` needs.

**Call:** `conv_baseline_asls_work_len(n)`

**Inputs:**

- `n`: number of points.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns the number of `f64` values. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
cat(conv_baseline_asls_work_len(5), "\n")
```

Printed result:

```text
30 
```

**Method:** Integer arithmetic with an overflow check.

### baseline_two_ranges

**In plain words:** Draws the best straight line through two stretches of the curve that hold no peak, and subtracts it.

**Call:** `conv_baseline_two_ranges(x, y, left, right)`

**Inputs:**

- `x`, `y`: axis and curve, same length, not empty, finite.
- `left`, `right`: `[low, high]` ranges of `x`, ends included, `low <= high`. Together they need at least 2 points with two different `x`.
- `baseline`, `corrected`: outputs, at least `x.len()` long.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns `x.len()`. The unit of both outputs is the unit of `y`. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
x <- c(0, 1, 2, 3, 4, 5)
y <- c(1, 2, 8, 4, 5, 6)
r <- conv_baseline_two_ranges(x, y, c(0, 1), c(3, 5))
cat(signif(r$corrected, 4), "\n")
```

Printed result:

```text
0 0 5 0 0 0 
```

**Method:** Normal equations of a line, `s = Sxy / Sxx`.

### baseline_polynomial

**In plain words:** Fits a low-degree polynomial under the curve, ignoring points that stick up into peaks, and subtracts it.

**Call:** `conv_baseline_polynomial(x, y, degree, clips = 0)`

**Inputs:**

- `x`, `y`: axis and curve, same length, not empty, finite.
- `degree`: 0 to 8 and less than `x.len()`.
- `clips`: number of clip rounds, 0 for a plain fit.
- `baseline`, `corrected`: outputs, at least `x.len()` long.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns `x.len()`. The unit of both outputs is the unit of `y`. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
x <- c(0, 1, 2, 3, 4, 5)
y <- c(1, 2, 8, 4, 5, 6)
r <- conv_baseline_polynomial(x, y, 1, 0)
cat(signif(r$baseline, 4), "\n")
```

Printed result:

```text
2.19 3.048 3.905 4.762 5.619 6.476 
```

**Method:** Normal equations in `f64`, solved in place.

### baseline_asls

**In plain words:** Finds a smooth baseline that stays under the peaks, and subtracts it.

**Call:** `conv_baseline_asls(y, lambda, p, max_iter = 100, tol = 1e-6)`

**Inputs:**

- `y`: curve, at least 3 points, finite.
- `lambda`: smoothness, positive; larger gives a straighter baseline.
- `p`: asymmetry, between 0 and 1 (not included); small values let peaks pull the baseline less.
- `max_iter`: most solves, at least 1.
- `tol`: stop when the largest change of the baseline is at most `tol` times the largest `|y|`; not negative.
- `baseline`, `corrected`: outputs, at least `y.len()` long.
- `work`: at least `baseline_asls_work_len(y.len())` `f64` values.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns the number of solves done. The unit of both outputs is the unit of `y`. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
y <- 2 + 0.1 * (0:9)
r <- conv_baseline_asls(y, 1e3, 0.01, 100, 1e-9)
cat(sprintf('%.3f', abs(r$corrected)), "\n")
```

Printed result:

```text
0.000 0.000 0.000 0.000 0.000 0.000 0.000 0.000 0.000 0.000 
```

**Method:** `L D L^T` factorization of the symmetric five-diagonal matrix in `work`; tests agree with a dense mpmath solve.

### baseline_blank

**In plain words:** Subtracts a curve measured without the sample, times a scale factor.

**Call:** `conv_baseline_blank(y, blank, scale)`

**Inputs:**

- `y`, `blank`: curves of the same length, not empty, finite, same unit.
- `scale`: finite, no unit (for example the ratio of the measuring times).
- `baseline`, `corrected`: outputs, at least `y.len()` long.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns `y.len()`. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
r <- conv_baseline_blank(c(3, 4, 5), c(1, 1, 1), 2)
cat(r$corrected, "\n")
```

Printed result:

```text
1 2 3 
```

**Method:** One multiplication and one subtraction for each point.

### baseline_blank_u

**In plain words:** Does the same as `baseline_blank` and also gives the uncertainty of each corrected value.

**Call:** `conv_baseline_blank(y, blank, scale, std_y = s, std_blank = t)`

**Inputs:**

- `y`, `blank`, `scale`, `baseline`, `corrected`: as for the function without `_u`.
- `std_y`, `std_blank`: standard uncertainties in the unit of `y`: one value or one for each sample, finite and not negative.
- `out_std`: output, at least `y.len()` long.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns `y.len()` with `out_std`. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
r <- conv_baseline_blank(c(3, 4, 5), c(1, 1, 1), 2, std_y = 0.3, std_blank = 0.1)
cat(signif(r$std_dev, 4), "\n")
```

Printed result:

```text
0.3606 0.3606 0.3606 
```

**Method:** Exact first-order rule; `scale` has no error.

### find_peaks_work_len

**In plain words:** Tells you how many `usize` work values `find_peaks` needs.

**Call:** `conv_find_peaks_work_len(n)`

**Inputs:**

- `n`: number of samples.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns `2 n`. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
cat(conv_find_peaks_work_len(9), "\n")
```

Printed result:

```text
18 
```

**Method:** Integer arithmetic with an overflow check.

### find_peaks

**In plain words:** Finds the peaks of a curve and measures position, height, prominence, bases and width.

**Call:** `conv_find_peaks(x, y, min_height = NA, min_prominence = NA, min_distance = NA, min_width = NA, width_fraction = 0.5)`

**Inputs:**

- `x`, `y`: axis (strictly increasing) and curve, same length, not empty, finite. A curve with NaN is an error.
- `limits`: smallest height (any finite value), smallest prominence, distance and width (finite, not negative), and the width fraction in `(0, 1]`.
- `peaks`: output, at least as long as the number of peaks found.
- `work`: at least `find_peaks_work_len(x.len())` values.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns the number of peaks, written in the order of the index. A flat curve gives 0. The `x` unit is the unit of the axis and the `y` unit the unit of the curve. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
y <- c(0, 1, 0, 2, 5, 2, 0, 1, 0)
x <- 0:8
p <- conv_find_peaks(x, y)
cat(nrow(p), "peaks; index", p[1, "index"], "height", p[1, "height"], "prominence", p[1, "prominence"], "\n")
```

Printed result:

```text
3 peaks; index 1 height 1 prominence 1 
```

**Method:** Local maxima, then the prominence search on each side (time `O(n m)` for `m` peaks), then the filters.

### peak_area

**In plain words:** Gives the area under the curve between two axis values.

**Call:** `conv_peak_area(x, y, lo, hi)`

**Inputs:**

- `x`, `y`: axis and curve as for `find_peaks`.
- `lo`, `hi`: limits, finite, `x[0] <= lo < hi <= last x`.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns the area. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
cat(conv_peak_area(c(0, 1, 2, 3, 4), c(0, 1, 2, 1, 0), 0, 4), "\n")
```

Printed result:

```text
4 
```

**Method:** Sum over the segments of `(t - s) (y(s) + y(t)) / 2`.

### peak_area_baseline

**In plain words:** Gives the area of a peak above the straight line between its two limits.

**Call:** `conv_peak_area_baseline(x, y, lo, hi)`

**Inputs:**

- `x`, `y`, `lo`, `hi`: as for `peak_area`.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns the area above the line. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
cat(conv_peak_area_baseline(c(0, 1, 2, 3, 4), c(1, 2, 3, 2, 1), 0, 4), "\n")
```

Printed result:

```text
4 
```

**Method:** The area of `peak_area` minus the area of the line.

### peak_area_u

**In plain words:** Does the same as `peak_area` and also gives the uncertainty of the area.

**Call:** `conv_peak_area(x, y, lo, hi, std_y = s)`

**Inputs:**

- `x`, `y`, `lo`, `hi`: as for `peak_area`.
- `std_y`: standard uncertainties in the unit of `y`: one value or one for each sample, finite and not negative.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns `(area, std)`. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
r <- conv_peak_area(c(0, 1, 2, 3, 4), c(0, 1, 2, 1, 0), 0, 4, std_y = 0.1)
cat(signif(c(r$value, r$std_dev), 4), "\n")
```

Printed result:

```text
4 0.1871 
```

**Method:** Weights of the trapezoid rule, including the cut at the limits.

### peak_area_baseline_u

**In plain words:** Does the same as `peak_area_baseline` and also gives the uncertainty of the area.

**Call:** `conv_peak_area_baseline(x, y, lo, hi, std_y = s)`

**Inputs:**

- `x`, `y`, `lo`, `hi`, `std_y`: as for `peak_area_u`.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns `(area, std)`. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
r <- conv_peak_area_baseline(c(0, 1, 2, 3, 4), c(1, 2, 3, 2, 1), 0, 4, std_y = 0.1)
cat(signif(c(r$value, r$std_dev), 4), "\n")
```

Printed result:

```text
4 0.2739 
```

**Method:** Weights of the trapezoid rule minus the weights of the line.

### peak_resolution

**In plain words:** Tells how well two neighbour peaks are separated.

**Call:** `conv_peak_resolution(a, b)`

**Inputs:**

- `a`, `b`: peaks with a finite position and a width above 0.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns `R`, without unit. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
a <- c(0, 1, 0, 0, 0, 0, 0, 0.5, 0, 0)
b <- c(0, 2, 0, 0, 0, 0, 0, 0.5, 0, 0)
cat(conv_peak_resolution(a, b), "\n")
```

Printed result:

```text
2 
```

**Method:** One division.

### peak_resolution_u

**In plain words:** Does the same as `peak_resolution` and also gives the uncertainty of `R`.

**Call:** `conv_peak_resolution(a, b, std_position = s, std_width = t)`

**Inputs:**

- `a`, `b`: as for `peak_resolution`.
- `std_position`, `std_width`: standard uncertainties of the two positions and of the two widths, finite and not negative.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns `(R, std)`. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
a <- c(0, 1, 0, 0, 0, 0, 0, 0.5, 0, 0)
b <- c(0, 2, 0, 0, 0, 0, 0, 0.5, 0, 0)
r <- conv_peak_resolution(a, b, std_position = c(0.01, 0.01), std_width = c(0.02, 0.02))
cat(signif(c(r$value, r$std_dev), 4), "\n")
```

Printed result:

```text
2 0.06325 
```

**Method:** First-order rule.

### noise_std

**In plain words:** Measures the noise of a stretch of the curve that holds no peak.

**Call:** `conv_noise_std(y)`

**Inputs:**

- `y`: at least 2 finite samples.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns the standard deviation. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
cat(signif(conv_noise_std(c(1, 2, 1, 2, 1, 2)), 4), "\n")
```

Printed result:

```text
0.5477 
```

**Method:** Two passes: the mean, then the sum of squares.

### peak_snr

**In plain words:** Gives the signal-to-noise ratio of a peak.

**Call:** `conv_peak_snr(peak, noise)`

**Inputs:**

- `peak`: a found peak.
- `noise`: standard deviation in the unit of `y`, finite and above 0.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns the ratio. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
cat(conv_peak_snr(c(0, 0, 0, 0, 9, 0, 0, 0, 0, 0), 3), "\n")
```

Printed result:

```text
3 
```

**Method:** One division.

### peak_snr_u

**In plain words:** Does the same as `peak_snr` and also gives the uncertainty of the ratio.

**Call:** `conv_peak_snr(peak, noise, std_prominence = s, std_noise = t)`

**Inputs:**

- `peak`, `noise`: as for `peak_snr`.
- `std_prominence`, `std_noise`: standard uncertainties, finite and not negative.

Add `single = TRUE` to call the 32-bit function. A peak is a numeric vector of ten values, one row of the matrix that `conv_find_peaks` returns.

**Result:** Returns `(S/N, std)`. A function with a standard uncertainty argument returns a list with `value` and `std_dev`.

**Errors:** An invalid input stops with a `ricemath_error` that names the argument.

**Example:**

```r
r <- conv_peak_snr(c(0, 0, 0, 0, 9, 0, 0, 0, 0, 0), 3, std_prominence = 0.6, std_noise = 0.3)
cat(signif(c(r$value, r$std_dev), 4), "\n")
```

Printed result:

```text
3 0.3606 
```

**Method:** First-order rule.


## Release notes

- 0.1.1: first R package.

## Source

The source folder is <https://github.com/ricemath/ricemath-conv/tree/main/r>.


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

## Technical notes

The bindings call the C library through `.Call`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
