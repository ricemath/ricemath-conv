# ricemathconv: ricemath-conv for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#vb)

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

**In plain words:** Filters a signal with a set of weights. Use it to smooth measurements or model a known effect.

**Call:** `conv_convolve(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector in U·V. Its length is `conv_output_len(length(x), length(k), mode)`.

### correlate

**In plain words:** Scores how closely a pattern matches each part of a signal. Use it to find a repeated shape or a delay.

**Call:** `conv_correlate(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector of scores in U·V, with the length that `mode` gives.

### fftconvolve

**In plain words:** Filters a signal using frequency components. It can save time for long signals and long filters.

**Call:** `conv_fftconvolve(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector in U·V, with the length that `mode` gives.

### fftcorrelate

**In plain words:** Matches a pattern using frequency components. It can save time for long signals and patterns.

**Call:** `conv_fftcorrelate(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector of scores in U·V, with the length that `mode` gives.

### oaconvolve

**In plain words:** Filters a long signal in smaller groups and adds their overlapping parts. It suits a short filter applied to a long record.

**Call:** `conv_oaconvolve(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector in U·V, with the length that `mode` gives.

### oacorrelate

**In plain words:** Finds pattern matches by processing a long signal in smaller groups. It suits a short pattern and a long record.

**Call:** `conv_oacorrelate(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector of scores in U·V, with the length that `mode` gives.

### convolve_auto

**In plain words:** Chooses a suitable filtering method from the input sizes. Use it when you do not want to choose direct sums or frequency components yourself.

**Call:** `conv_convolve_auto(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector in U·V, with the length that `mode` gives.

### correlate_auto

**In plain words:** Chooses a suitable method for finding pattern matches from the input sizes.

**Call:** `conv_correlate_auto(x, k, mode = "full")`

**Inputs:** `x` in U, `k` in V, `mode`.

**Result:** A numeric vector of scores in U·V, with the length that `mode` gives.

### circular_convolve

**In plain words:** Filters a repeating signal, treating its end as joined to its start. A daily cycle can use this boundary.

**Call:** `conv_circular_convolve(x, k)`

**Inputs:** `x` in U, `k` in V, no longer than `x`.

**Result:** A numeric vector in U·V, as long as `x`.

### circular_correlate

**In plain words:** Finds a pattern in a repeating signal. A match can begin near the end and continue at the start.

**Call:** `conv_circular_correlate(x, k)`

**Inputs:** `x` in U, `k` in V, no longer than `x`.

**Result:** A numeric vector of scores in U·V, as long as `x`.

### circular_convolve_2d

**In plain words:** Filters a repeating grid, such as a tiled image. Each edge joins the opposite edge.

**Call:** `conv_circular_convolve_2d(x, k)`

**Inputs:** `x`: a numeric matrix in U. `k`: a numeric matrix in V, no larger than `x` in either direction.

**Result:** A matrix in U·V with the shape of `x`.

### circular_correlate_2d

**In plain words:** Finds a small pattern in a repeating grid. A match can cross an edge and continue on the other side.

**Call:** `conv_circular_correlate_2d(x, k)`

**Inputs:** `x`: a numeric matrix in U. `k`: a numeric matrix in V, no larger than `x` in either direction.

**Result:** A matrix of scores in U·V with the shape of `x`.

### convolve_batch

**In plain words:** Applies one filter to several separate signals packed together. Each signal keeps its own start and end.

**Call:** `conv_convolve_batch(x, k, mode = "full")`

**Inputs:** `x`: a list of numeric vectors in U, none empty. `k` in V, `mode`.

**Result:** A list with one vector in U·V for each record of `x`, with the same names.

### correlate_batch

**In plain words:** Looks for one pattern in several separate signals. It does not combine values across record edges.

**Call:** `conv_correlate_batch(x, k, mode = "full")`

**Inputs:** `x`: a list of numeric vectors in U, none empty. `k` in V, `mode`.

**Result:** A list with one vector of scores in U·V for each record of `x`, with the same names.

### convolve_axis

**In plain words:** Filters every row or every column of a grid. The other direction stays separate.

**Call:** `conv_convolve_axis(x, k, axis, mode = "full")`

**Inputs:** `x`: a numeric matrix in U. `k` in V. `axis`: `0` filters each column, `1` filters each row. `mode`.

**Result:** A matrix in U·V. The filtered direction has the length that `mode` gives.

### correlate_axis

**In plain words:** Looks for one pattern along every row or every column of a grid.

**Call:** `conv_correlate_axis(x, k, axis, mode = "full")`

**Inputs:** `x`: a numeric matrix in U. `k` in V. `axis`: `0` searches each column, `1` searches each row. `mode`.

**Result:** A matrix of scores in U·V. The searched direction has the length that `mode` gives.

### overlap_save

**In plain words:** Filters a complete record through small groups. It returns the start, middle, and ending tail.

**Call:** `conv_overlap_save(x, k, block)`

**Inputs:** `x` in U, `k` in V. `block`: group length in samples, at least 1.

**Result:** `length(x) + length(k) - 1` samples in U·V.

### direct_fir

**In plain words:** Filters a complete record with direct sums and includes its ending tail.

**Call:** `conv_direct_fir(x, k)`

**Inputs:** `x` in U, `k` in V.

**Result:** `length(x) + length(k) - 1` samples in U·V.

### wiener_deconvolve

**In plain words:** Estimates the signal before a known circular filter changed it. A chosen signal-to-noise level limits noise growth.

**Call:** `conv_wiener_deconvolve(y, k, snr)`

**Inputs:** `y`: observed samples in U; the length is a power of two. `k`: weights with no unit, no longer than `y`. `snr`: signal-to-noise power ratio, finite and above zero.

**Result:** `length(y)` estimated samples in U.

### wiener_deconvolve_nsr

**In plain words:** Recovers a signal while using a different noise level at each frequency. Use it when some frequencies are noisier than others.

**Call:** `conv_wiener_deconvolve_nsr(y, k, nsr)`

**Inputs:** `y` and `k` as for `wiener_deconvolve`. `nsr`: `length(y)` noise-to-signal power ratios, finite and above zero.

**Result:** `length(y)` estimated samples in U.

### tikhonov_gcv

**In plain words:** Scores a smoothing strength used during signal recovery. Compare scores from several strengths to choose one.

**Call:** `conv_tikhonov_gcv(y, k, lambda)`

**Inputs:** `y` and `k` as for `wiener_deconvolve`. `lambda`: smoothing strength, no unit, finite and above zero.

**Result:** One score in U². A smaller score shows a better setting by this rule.

### richardson_lucy

**In plain words:** Improves an estimate through repeated corrections. Use it for nonnegative measurements affected by a known nonnegative filter.

**Call:** `conv_richardson_lucy(y, k, iterations)`

**Inputs:** `y`: samples in U, finite and not negative. `k`: weights with no unit, finite, not negative, sum above zero, no longer than `y`. `iterations`: at least 1.

**Result:** `length(y)` estimated samples in U.

### method_cost

**In plain words:** Estimates the amount of work for a method. Use the estimate to compare choices for one problem size.

**Call:** `conv_method_cost(method, nx, nk, complex = FALSE)`

**Inputs:** `method`: `"direct"`, `"fft"` or `"overlap_add"`. `nx` and `nk`: signal and kernel lengths in samples, at least 1. `complex`: TRUE for complex samples.

**Result:** An estimated count of operations, with no unit. It is not a time.

### choose_method

**In plain words:** Chooses the method with the smallest estimated work.

**Call:** `conv_choose_method(nx, nk, complex = FALSE, finite = TRUE)`

**Inputs:** `nx` and `nk`: signal and kernel lengths in samples, at least 1. `complex`: TRUE for complex samples. `finite`: TRUE when every sample is finite.

**Result:** `"direct"`, `"fft"` or `"overlap_add"`.

### output_len

**In plain words:** Tells you how many output samples a filtering or pattern-matching call will make.

**Call:** `conv_output_len(nx, nk, mode = "full")`

**Inputs:** `nx` and `nk`: signal and kernel lengths in samples, at least 1. `mode`.

**Result:** The number of output samples.

### fft_len

**In plain words:** Finds a transform length large enough to keep the filter ends separate.

**Call:** `conv_fft_len(nx, nk)`

**Inputs:** `nx` and `nk`: signal and kernel lengths in samples, at least 1.

**Result:** A transform length in samples.

### fft_scratch_len

**In plain words:** Tells you how much temporary work space frequency filtering needs.

**Call:** `conv_fft_scratch_len(nx, nk)`

**Inputs:** `nx` and `nk`: signal and kernel lengths in samples, at least 1.

**Result:** A number of complex work elements.

### oa_block_len

**In plain words:** Chooses the transform size for processing a long signal in groups.

**Call:** `conv_oa_block_len(nx, nk)`

**Inputs:** `nx` and `nk`: signal and kernel lengths in samples, at least 1.

**Result:** A block length in samples.

### oa_scratch_len

**In plain words:** Tells you how much temporary work space the grouped method needs.

**Call:** `conv_oa_scratch_len(nx, nk)`

**Inputs:** `nx` and `nk`: signal and kernel lengths in samples, at least 1.

**Result:** A number of complex work elements.

### stream_scratch_len

**In plain words:** Tells you how much work space a stream filter needs for its largest input group.

**Call:** `conv_stream_scratch_len(nk, block)`

**Inputs:** `nk`: kernel length. `block`: group length. Both in samples, at least 1.

**Result:** A number of complex work elements.

### wiener_scratch_len

**In plain words:** Tells you how much work space signal recovery needs.

**Call:** `conv_wiener_scratch_len(ny)`

**Inputs:** `ny`: signal length in samples, a power of two.

**Result:** A number of complex work elements.

Not in this language: `OverlapSave::new`, `OverlapSave::process`, `OverlapSave::flush`, `DirectFir::new`, `DirectFir::process`, `DirectFir::flush`, `Complex::new`, `Complex::conj`, `Complex::scale`, `Complex::norm_sqr`, `Complex::abs`, `Complex::is_finite`, `Float::from_f64`, `Float::to_f64`, `Float::abs`, `Float::sqrt`, `Float::hypot`, `Float::is_finite`, `Sample::conj`, `Sample::to_complex`, `Sample::from_complex`, `Sample::scale`, `Sample::modulus`, `Sample::is_finite`

## Release notes

- 0.1.1: first R package.

## Source

The source folder is <https://github.com/ricemath/ricemath-conv/tree/main/r>.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
