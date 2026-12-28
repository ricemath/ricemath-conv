# PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conv/blob/main/vb/README.md)

This package lets a PHP program call the ricemath-conv C library.
It smooths lists of numbers, finds patterns in them, finds peaks, and undoes blurring.
It uses the FFI extension of PHP (PHP 8.2 or later). It has no other package to install.
Each function is a static method of the class `RiceMath\Conv\Conv`.

## Install

The package is not on a package index. Do these steps:

1. Copy the `php/` folder of this repository into your project, for example to `libs/ricemath-conv`.
2. Build the C library with cargo: `cargo build --release -p ricemath-conv-capi`. The file is
   `target/release/libricemath_conv_capi.so` (`.dylib` on macOS, `ricemath_conv_capi.dll` on Windows).
3. Tell the package where the library is. It looks in this order: the environment variable
   `RICEMATH_CONV_LIB`, then the folder `lib/` of the package (copy the library there), then the
   system search path. When none works, the exception names each place that it tried.
4. Add the folder to Composer as a path repository in your `composer.json`, and require the package:

```json
{
    "repositories": [{ "type": "path", "url": "libs/ricemath-conv" }],
    "require": { "ricemath/conv": "*@dev" }
}
```

Then run `composer update`. Without Composer, use `require 'libs/ricemath-conv/src/autoload.php';`.

### The FFI extension and a web server

The FFI extension must be on. In `php.ini` the setting `ffi.enable` has three values:
`true` (always), `false` (never) and `preload` (the default). With `preload`, FFI works only
in the command line program; a web server needs the value `true`, or a preload script
(`opcache.preload`) that loads the package. A preload script runs once when the server starts, so
the library file and the `declarations.h` file are read at that time. Use `true` only on a server
where all PHP code is trusted. The code needs `error_reporting(E_ALL)` and prints no message.

## Example

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Conv\Conv;
use RiceMath\Conv\ConvException;

$signal = [1.0, 2.0, 3.0];
$kernel = [1.0, 1.0];

// Combine the signal with the kernel. The output has outputLen() samples (mode 0 is full).
$full = Conv::convolve($signal, $kernel, 0, Conv::outputLen(3, 2, 0));
echo 'convolve: ', implode(' ', $full), "\n";

// The same with a standard deviation for each output sample.
$result = Conv::convolveU($signal, $kernel, [0.1], [0.0], 0, 4, Conv::uWorkLen(3, 2, 0), 4);
echo 'value: ', implode(' ', $result->value), "\n";
echo 'standard deviation: ', implode(' ', array_map(fn (float $v): string => sprintf('%.4f', $v), $result->stdDev)), "\n";

// A call that fails: the output space is too short.
try {
    Conv::convolve($signal, $kernel, 0, 1);
} catch (ConvException $e) {
    echo 'error: ', $e->kind->name, ' in ', $e->field, "\n";
}
```

The output:

```text
convolve: 1 3 5 3
value: 1 3 5 3
standard deviation: 0.1000 0.1414 0.1414 0.1414
error: InvalidInput in out
```

## Samples, lengths and units

`array` arguments are lists of PHP `int` or `float` numbers. The package copies them to C memory,
and it knows their length. The `F32` forms (for example `convolveF32`) compute in single precision
(`float`); the other forms use double precision. Mode 0 is full, 1 is same and 2 is valid.
Method 0 is direct, 1 is FFT and 2 is overlap-add. Flags are 0 or 1.
A signal has the unit `U`, a kernel has the unit `V`, and an output of convolution or correlation has the
unit `U·V`. No sample spacing is applied.

A name that starts with `n` and has a buffer name (`nout`, `nscratch`, `nwork`, `nhistory`) is the
number of elements that the C function may write. The helper functions (`fftScratchLen`,
`uWorkLen`, `outputLen`) give the sizes. A scratch size counts complex numbers.
The `history` buffer of `overlapSave` and `directFir` is internal: each call starts with a history of zeros.

## How to read an error

Each fault throws `RiceMath\Conv\ConvException`. It is the one exception class of the package.

- `$e->kind` is the enum `ErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`,
  or `LibraryNotFound` (the loader could not load the C library).
- `$e->position` is the position of the argument in the C call (1 is the first); 0 when there is none.
- `$e->field` and `$e->reason` are the name of the input and the reason, as text.
- `$e->set` is a bit mask: 1 `expected`, 2 `found`, 4 `index`, 8 `expectedValue`, 16 `foundValue`.
  Read a numeric field only when its bit is set.

When a call fails, PHP returns no partial result. PHP also rejects an argument of the wrong kind
(text in a list of numbers, a number below zero for a size) before the call, with `field` set.

## How to read a result with a standard deviation

A name that ends in `U` (for example `convolveU`) takes the standard deviation of the inputs
(`stdDev` for the signal, `stdDevK` for the kernel: one value for all samples, or one for each sample)
and returns `RiceMath\Conv\Uncertain`. Its `value` is the same as the result of the call without `U`,
bit for bit. Its `stdDev` has the same shape and the same unit as `value`.

Note: the standard deviations are from the propagation of independent errors, for real samples.
They are not a confidence range. A function with several results returns `RiceMath\Conv\Result`;
its `fields` array holds each part by name. Peaks are `RiceMath\Conv\Peak` objects.

## Functions

The table has one line for each function. The `F32` and `U` forms share the line of their function.
The words are the same as in the [function guide](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/functions.md).

<!-- functions:begin -->

Not in this language: OverlapSave::new, OverlapSave::process, OverlapSave::flush, DirectFir::new, DirectFir::process, DirectFir::flush, tikhonov_lcurve_u, convolve_3d_u, Complex::new, Complex::conj, Complex::scale, Complex::norm_sqr, Complex::abs, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::sqrt, Float::hypot, Float::is_finite, Sample::conj, Sample::to_complex, Sample::from_complex, Sample::scale, Sample::modulus, Sample::is_finite, convolve_u, correlate_u, fftconvolve_u, fftcorrelate_u, oaconvolve_u, oacorrelate_u, circular_convolve_u, circular_correlate_u, wiener_deconvolve_u, wiener_deconvolve_nsr_u, tikhonov_gcv_u, upfirdn_u, resample_poly_u, resample_fourier_u, savgol_filter_u, gaussian_filter_1d_u, baseline_blank_u, peak_area_u, peak_area_baseline_u, peak_resolution_u, peak_snr_u

| Function | Inputs | Result |
| --- | --- | --- |
| `fftLen`, `fftLenF32` | `nx`: signal length in samples; `nk`: kernel length in samples | `int`: `out`. Returns the smallest power of two at least `nx + nk - 1`, in samples. |
| `fftScratchLen`, `fftScratchLenF32` | `nx`: signal length in samples; `nk`: kernel length in samples | `int`: `out`. Returns `2 * L + L / 2` complex elements, where `L = fft_len(nx, nk)`. |
| `oaBlockLen`, `oaBlockLenF32` | `nx`: signal length in samples; `nk`: kernel length in samples | `int`: `out`. Returns an FFT length `N` in samples. |
| `oaScratchLen`, `oaScratchLenF32` | `nx`: signal length in samples; `nk`: kernel length in samples | `int`: `out`. Returns `2 * N + N / 2` complex elements, where `N = oa_block_len(nx, nk)`. |
| `streamScratchLen`, `streamScratchLenF32` | `nk`: kernel length in samples; `block`: maximum group length in samples | `int`: `out`. Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`. |
| `wienerScratchLen`, `wienerScratchLenF32` | `ny`: observed signal length in samples | `int`: `out`. Returns `2 * ny + ny / 2` complex elements. |
| `circularConvolve`, `circularConvolveF32`, `circularConvolveU`, `circularConvolveUF32` | `x`: signal samples in `U`; `k`: weights in `V`; `out`: output space in `U·V` | `array`: `out` in `U·V`. Writes and returns `x.len()` samples in `U·V`. |
| `circularCorrelate`, `circularCorrelateF32`, `circularCorrelateU`, `circularCorrelateUF32` | `x`: signal samples in `U`; `k`: weights in `V`; `out`: output space in `U·V` | `array`: `out` in `U·V`. Writes and returns `x.len()` samples in `U·V`. |
| `circularConvolve2d`, `circularConvolve2dF32` | `x`: nonempty row-major grid in `U`; `k`: nonempty row-major weights in `V`; `out`: output space in `U·V`; `rows`: signal row count; `k_rows`: kernel row count | `array`: `out` in `U·V`. Writes and returns `x.len()` samples in `U·V`. |
| `circularCorrelate2d`, `circularCorrelate2dF32` | `x`: nonempty row-major grid in `U`; `k`: nonempty row-major weights in `V`; `out`: output space in `U·V`; `rows`: signal row count; `k_rows`: kernel row count | `array`: `out` in `U·V`. Writes and returns `x.len()` samples in `U·V`. |
| `convolve`, `convolveF32`, `convolveU`, `convolveUF32` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V` | `array`: `out` in `U·V`. Returns the number of samples written to `out`, for the chosen mode. |
| `correlate`, `correlateF32`, `correlateU`, `correlateUF32` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V` | `array`: `out` in `U·V`. Returns the number of samples written to `out`, for the chosen mode. |
| `fftconvolve`, `fftconvolveF32`, `fftconvolveU`, `fftconvolveUF32` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V`; `scratch`: temporary complex elements | `array`: `out` in `U·V`. Returns the number of samples written to `out`, for the chosen mode. |
| `fftcorrelate`, `fftcorrelateF32`, `fftcorrelateU`, `fftcorrelateUF32` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V`; `scratch`: temporary complex elements | `array`: `out` in `U·V`. Returns the number of samples written to `out`, for the chosen mode. |
| `outputLen`, `outputLenF32` | `nx`: signal length in samples; `nk`: kernel length in samples; `mode`: `Full`, `Same`, or `Valid` | `int`: `out`. Returns a sample count: `nx + nk - 1` for Full, `nx` for Same, or `nx - nk + 1` for Valid. |
| `methodCost`, `methodCostF32` | `method`: `Direct`, `Fft`, or `OverlapAdd`; `nx`: signal length in samples; `nk`: kernel length in samples; `complex`: true for complex samples, false for real samples | `int`: `written`. Returns an estimated real-operation count, capped at `usize::MAX`; it is not a time in seconds. |
| `chooseMethod`, `chooseMethodF32` | `nx`: signal length in samples; `nk`: kernel length in samples; `complex`: true for complex samples, false for real samples; `finite`: true only when all input samples are finite | `int`: `written`. Returns `Direct`, `Fft`, or `OverlapAdd`; ties prefer them in that order. |
| `oaconvolve`, `oaconvolveF32`, `oaconvolveU`, `oaconvolveUF32` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V`; `scratch`: temporary complex elements | `array`: `out` in `U·V`. Returns the number of samples written to `out`, for the chosen mode. |
| `oacorrelate`, `oacorrelateF32`, `oacorrelateU`, `oacorrelateUF32` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V`; `scratch`: temporary complex elements | `array`: `out` in `U·V`. Returns the number of samples written to `out`, for the chosen mode. |
| `convolveAuto`, `convolveAutoF32` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V`; `scratch`: temporary complex elements | `array`: `out` in `U·V`. Returns the number of samples written to `out`, for the chosen mode. |
| `correlateAuto`, `correlateAutoF32` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V`; `scratch`: temporary complex elements | `array`: `out` in `U·V`. Returns the number of samples written to `out`, for the chosen mode. |
| `convolveBatch`, `convolveBatchF32` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: samples in `U·V`; `lens`: sample counts for consecutive records within `x`; `scratch`: complex work elements | `array`: `out` in `U·V`. Writes each record result in record order and returns their total sample count. |
| `correlateBatch`, `correlateBatchF32` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: samples in `U·V`; `lens`: sample counts for consecutive records within `x`; `scratch`: complex work elements | `array`: `out` in `U·V`. Writes each record result in record order and returns their total sample count. |
| `convolveAxis`, `convolveAxisF32` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: samples in `U·V`; `shape`: `[rows, cols]`, in samples; `axis`: `0` for columns or `1` for rows.; `scratch`: complex work elements; `lane`: temporary samples | `array`: `out` in `U·V`. Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count. |
| `correlateAxis`, `correlateAxisF32` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: samples in `U·V`; `shape`: `[rows, cols]`, in samples; `axis`: `0` for columns or `1` for rows.; `scratch`: complex work elements; `lane`: temporary samples | `array`: `out` in `U·V`. Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count. |
| `overlapSave`, `overlapSaveF32` | `x`: signal samples in `U`; `k`: weights in `V`; `out`: output space in `U·V`; `history`: temporary samples in `U`; `block`: input group length in samples; `scratch`: complex work elements | `array`: `out` in `U·V`. Writes and returns `x.len() + k.len() - 1` samples and resets history. |
| `directFir`, `directFirF32` | `x`: signal samples in `U`; `k`: weights in `V`; `out`: output space in `U·V`; `history`: temporary samples in `U` | `array`: `out` in `U·V`. Writes and returns `x.len() + k.len() - 1` samples and resets history. |
| `wienerDeconvolve`, `wienerDeconvolveF32`, `wienerDeconvolveU`, `wienerDeconvolveUF32` | `y`: observations in `U`; `k`: weights with no unit; `snr`: signal-to-noise power ratio; `out`: space in `U`; `scratch`: complex work elements | `array`: `out` in `U`. Writes and returns `y.len()` estimated samples in `U`; the model joins the end to the start. |
| `wienerDeconvolveNsr`, `wienerDeconvolveNsrF32`, `wienerDeconvolveNsrU`, `wienerDeconvolveNsrUF32` | `y`: observations in `U`; `k`: weights with no unit; `nsr`: noise-to-signal power ratios; `out`: space in `U`; `scratch`: complex work elements | `array`: `out` in `U`. Writes and returns `y.len()` estimated samples in `U`; the model joins the end to the start. |
| `tikhonovGcv`, `tikhonovGcvF32`, `tikhonovGcvU`, `tikhonovGcvUF32` | `y`: observations in `U`; `k`: weights with no unit; `lambda`: smoothing strength; `scratch`: complex work elements | `float`: `written`. Returns one GCV score in squared observation units (`U²`); smaller scores indicate a better setting by this rule. |
| `richardsonLucy`, `richardsonLucyF32` | `y`: real `f32` or `f64` samples in `U`; `k`: real weights with no unit; `iterations`: correction count; `out`: space in `U`; `scratch`: real work elements | `array`: `out` in `U`. Writes and returns `y.len()` estimated samples in `U` for a circular filter model. |
| `uWorkLen`, `uWorkLenF32` | `nx`, `nk`: signal and kernel lengths.; `mode`: `Full`, `Same`, or `Valid`. | `int`: `written`. Returns `2 nx + 2 nk + nout` work samples. |
| `tikhonovLcurveU`, `tikhonovLcurveUF32`, `tikhonovLcurve`, `tikhonovLcurveF32` | `y`: observations in `U`; `k`: weights with no unit; `out`: space in `U`; `scratch`: complex work elements | `Result`: `out` in `U`, `lambda`, `outStd`. Writes `y.len()` estimated samples and returns the chosen strength, with no unit. |
| `outputLen3d`, `outputLen3dF32` | `shape`: three signal sizes | `int`: `out`. Returns the product of the output sizes of the three axes. |
| `u3WorkLen`, `u3WorkLenF32` | `shape`: three signal sizes | `int`: `out`. Returns `2 * nx + 2 * nk + nout` elements, with `nx` and `nk` the sample counts of the signal and the kernel. |
| `circularConvolve3d`, `circularConvolve3dF32` | `x`: signal samples in row-major order, with the last index fastest; `shape`: three positive sizes whose product is `x.len()`.; `k`: weights, nonempty; `out`: space | `array`: `out`. Writes and returns `x.len()` samples with the shape of `x`. |
| `convolve3d`, `convolve3dF32`, `convolve3dU`, `convolve3dUF32` | `x`, `shape`, `k`, `k_shape`: as for `circular_convolve_3d`.; `mode`: `Full`, `Same` or `Valid`, applied on each axis as `convolve_axis` does.; `out`: space | `array`: `out`. Writes and returns the number of output samples in row-major order. |
| `upfirdnLen`, `upfirdnLenF32` | `nx`, `nh`: lengths of the signal and of the filter, at least 1.; `up`, `down`: integer factors, at least 1. | `int`: `out`. Returns the number of output samples. |
| `resamplePolyLen`, `resamplePolyLenF32` | `nx`: signal length, at least 1.; `up`, `down`: integers, at least 1. | `int`: `out`. Returns the number of output samples. |
| `kaiserFilterLen`, `kaiserFilterLenF32` | `up`, `down`: integers, at least 1.; `half_width`: filter half width in samples of the slower rate, at least 1. | `int`: `out`. Returns `2 half_width m + 1`. |
| `upfirdn`, `upfirdnF32`, `upfirdnU`, `upfirdnUF32` | `x`: signal, not empty (any unit).; `h`: filter taps, not empty.; `up`, `down`: integers, at least 1.; `out`: at least `upfirdn_len(..)` elements. | `array`: `out`. Writes `y[n] = sum_i x[i] h[n down - i up]` and returns the length. |
| `kaiserLowpass`, `kaiserLowpassF32` | `up`, `down`, `half_width`: as for `kaiser_filter_len`.; `beta`: window shape, finite, `0` to `100` (no unit).; `h`: at least `kaiser_filter_len(..)` elements. | `array`: `h`. Writes the taps and returns the length. |
| `resamplePoly`, `resamplePolyF32`, `resamplePolyU`, `resamplePolyUF32` | `x`: signal, not empty.; `up`, `down`: integers, at least 1.; `h`: odd number of taps, pass-band gain `up`, for the reduced ratio.; `out`: at least `resample_poly_len(..)` elements. | `array`: `out`. Writes `y[n] = sum_i x[i] h[n down + D - i up]` and returns `ceil(nx up / down)`. |
| `resamplePolyKaiser`, `resamplePolyKaiserF32` | `x`, `up`, `down`, `out`: as for `resample_poly`.; `half_width`, `beta`: filter design.; `filter`: work memory, at least `kaiser_filter_len(..)` elements. | `Result`: `out`, `filter`. Returns `ceil(nx up / down)`. |
| `resampleFourier`, `resampleFourierF32`, `resampleFourierU`, `resampleFourierUF32` | `x`: one period, not empty.; `out`: the new period, not empty | `array`: `out`. Returns `out.len()`. |
| `savgolCoeffsWorkLen`, `savgolCoeffsWorkLenF32` | `window`: odd, at least 1.; `degree`: less than `window`. | `int`: `out`. Returns the number of `f64` values. |
| `savgolFilterWorkLen`, `savgolFilterWorkLenF32` | `window`: odd, at least 1.; `degree`: less than `window`. | `int`: `out`. Returns the number of `f64` values. |
| `gaussianKernelLen`, `gaussianKernelLenF32` | `sigma`: standard deviation in samples, finite and positive.; `truncate`: radius in standard deviations, finite and positive. | `int`: `out`. Returns the number of taps. |
| `savgolCoeffs`, `savgolCoeffsF32` | `window`: odd, at least 1 (samples).; `degree`: polynomial degree, less than `window`.; `deriv`: derivative order, at most `degree`.; `delta`: distance between samples, finite and positive; `coeffs`: output, at least `window` long.; `work`: at least `savgol_coeffs_work_len(window, degree)` values. | `array`: `coeffs`. Returns `window`. |
| `savgolFilter`, `savgolFilterF32`, `savgolFilterU`, `savgolFilterUF32` | `x`: samples, not empty.; `spec`: `SavgolSpec { window, degree, deriv, delta }` (see `savgol_coeffs`).; `edge`: `Reflect`, `Nearest`, `Constant`, `Periodic` or `Polynomial` (needs `x.len() >= window`).; `cval`: the value for `Constant`.; `out`: at least `x.len()` long.; `work`: at least `savgol_filter_work_len(window, degree)` `f64` values. | `array`: `out`. Returns `x.len()`. |
| `gaussianKernel`, `gaussianKernelF32` | `sigma`: standard deviation in samples; `order`: 0, 1 or 2.; `kernel`: at least `gaussian_kernel_len(sigma, truncate)` long. | `array`: `kernel`. Returns the number of taps. |
| `gaussianFilter1d`, `gaussianFilter1dF32`, `gaussianFilter1dU`, `gaussianFilter1dUF32` | `x`: samples, not empty.; `sigma`, `order`, `truncate`: as for `gaussian_kernel`.; `edge`, `cval`: `Reflect`, `Nearest`, `Constant` (with `cval`) or `Periodic`; `kernel`: work memory, at least `gaussian_kernel_len(sigma, truncate)` long.; `out`: at least `x.len()` long. | `array`: `out`. Returns `x.len()`. |
| `gaussianFilter2d`, `gaussianFilter2dF32` | `x`: row-major image, at least `rows cols` samples; `spec`: `GaussianSpec { sigma: [s0, s1], order: [o0, o1], truncate }`.; `edge`, `cval`: as for `gaussian_filter_1d`; `kernel`: at least the larger `gaussian_kernel_len` of the axes.; `work`, `out`: at least `rows cols` long. | `array`: `out`. Returns `rows cols`. |
| `gaussianFilter3d`, `gaussianFilter3dF32` | `x`: row-major volume, element `(p, r, c)` at `(p rows + r) cols + c`; `spec`: `GaussianSpec { sigma: [s0, s1, s2], order: [o0, o1, o2], truncate }`.; `edge`, `cval`, `kernel`: as for `gaussian_filter_2d`.; `work`, `out`: at least `planes rows cols` long. | `array`: `out`. Returns `planes rows cols`. |
| `baselineAslsWorkLen`, `baselineAslsWorkLenF32` | `n`: number of points. | `int`: `out`. Returns the number of `f64` values. |
| `baselineTwoRanges`, `baselineTwoRangesF32` | `x`, `y`: axis and curve, same length, not empty, finite.; `left`, `right`: `[low, high]` ranges of `x`, ends included, `low <= high`. Together they need at least 2 points with two different `x`.; `baseline`, `corrected`: outputs, at least `x.len()` long. | `Result`: `baseline`, `corrected`. Returns `x.len()`. |
| `baselinePolynomial`, `baselinePolynomialF32` | `x`, `y`: axis and curve, same length, not empty, finite.; `degree`: 0 to 8 and less than `x.len()`.; `clips`: number of clip rounds, 0 for a plain fit.; `baseline`, `corrected`: outputs, at least `x.len()` long. | `Result`: `baseline`, `corrected`. Returns `x.len()`. |
| `baselineAsls`, `baselineAslsF32` | `y`: curve, at least 3 points, finite.; `lambda`: smoothness, positive; `p`: asymmetry, between 0 and 1 (not included); `max_iter`: most solves, at least 1.; `tol`: stop when the largest change of the baseline is at most `tol` times the largest `/y/`; `baseline`, `corrected`: outputs, at least `y.len()` long.; `work`: at least `baseline_asls_work_len(y.len())` `f64` values. | `Result`: `baseline`, `corrected`. Returns the number of solves done. |
| `baselineBlank`, `baselineBlankF32`, `baselineBlankU`, `baselineBlankUF32` | `y`, `blank`: curves of the same length, not empty, finite, same unit.; `scale`: finite, no unit (for example the ratio of the measuring times).; `baseline`, `corrected`: outputs, at least `y.len()` long. | `Result`: `baseline`, `corrected`. Returns `y.len()`. |
| `findPeaksWorkLen`, `findPeaksWorkLenF32` | `n`: number of samples. | `int`: `out`. Returns `2 n`. |
| `findPeaks`, `findPeaksF32` | `x`, `y`: axis (strictly increasing) and curve, same length, not empty, finite. A curve with NaN is an error.; `limits`: smallest height (any finite value), smallest prominence, distance and width (finite, not negative), and the width fraction in `(0, 1]`.; `peaks`: output, at least as long as the number of peaks found.; `work`: at least `find_peaks_work_len(x.len())` values. | `array`: `peaks`. Returns the number of peaks, written in the order of the index. |
| `peakArea`, `peakAreaF32`, `peakAreaU`, `peakAreaUF32` | `x`, `y`: axis and curve as for `find_peaks`.; `lo`, `hi`: limits, finite, `x[0] <= lo < hi <= last x`. | `float`: `value`. Returns the area. |
| `peakAreaBaseline`, `peakAreaBaselineF32`, `peakAreaBaselineU`, `peakAreaBaselineUF32` | `x`, `y`, `lo`, `hi`: as for `peak_area`. | `float`: `value`. Returns the area above the line. |
| `peakResolution`, `peakResolutionF32`, `peakResolutionU`, `peakResolutionUF32` | `a`, `b`: peaks with a finite position and a width above 0. | `float`: `value`. Returns `R`, without unit. |
| `noiseStd`, `noiseStdF32` | `y`: at least 2 finite samples. | `float`: `value`. Returns the standard deviation. |
| `peakSnr`, `peakSnrF32`, `peakSnrU`, `peakSnrUF32` | `peak`: a found peak.; `noise`: standard deviation in the unit of `y`, finite and above 0. | `float`: `value`. Returns the ratio. |
| `exactScratchLen` | `nx`: signal length in samples; `nk`: kernel length in samples | `int`: `out`. Returns 0 when direct sums are used, else `2 * L + 5 * (nx + nk - 1)` elements, where `L` is the smallest power of two at least `nx + nk - 1`. |
| `convolveExact` | `x`: `i64` signal values; `k`: `i64` weights; `out`: `i128` space; `scratch`: `u64` work elements | `Result`: `outLo`, `outHi`. Writes and returns `x.len() + k.len() - 1` exact sums as `i128`. |
| `errorKind` | none | `Result`: . . |
| `errorKindName` | code: error code, no unit | string: the name of the error kind |
| `version` | none | string: the version of the C library |

### fft_len

**In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

**Call:** `Conv::fftLen(int $nx, int $nk)`. The other forms: `fftLenF32`.

### fft_scratch_len

**In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

**Call:** `Conv::fftScratchLen(int $nx, int $nk)`. The other forms: `fftScratchLenF32`.

### oa_block_len

**In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

**Call:** `Conv::oaBlockLen(int $nx, int $nk)`. The other forms: `oaBlockLenF32`.

### oa_scratch_len

**In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

**Call:** `Conv::oaScratchLen(int $nx, int $nk)`. The other forms: `oaScratchLenF32`.

### stream_scratch_len

**In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

**Call:** `Conv::streamScratchLen(int $nk, int $block)`. The other forms: `streamScratchLenF32`.

### wiener_scratch_len

**In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

**Call:** `Conv::wienerScratchLen(int $ny)`. The other forms: `wienerScratchLenF32`.

### circular_convolve

**In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

**Call:** `Conv::circularConvolve(array $x, array $k, int $nout)`. The other forms: `circularConvolveF32`, `circularConvolveU`, `circularConvolveUF32`.

### circular_correlate

**In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

**Call:** `Conv::circularCorrelate(array $x, array $k, int $nout)`. The other forms: `circularCorrelateF32`, `circularCorrelateU`, `circularCorrelateUF32`.

### circular_convolve_2d

**In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

**Call:** `Conv::circularConvolve2d(array $x, int $rows, array $k, int $kRows, int $nout)`. The other forms: `circularConvolve2dF32`.

### circular_correlate_2d

**In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

**Call:** `Conv::circularCorrelate2d(array $x, int $rows, array $k, int $kRows, int $nout)`. The other forms: `circularCorrelate2dF32`.

### convolve

**In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

**Call:** `Conv::convolve(array $x, array $k, int $mode, int $nout)`. The other forms: `convolveF32`, `convolveU`, `convolveUF32`.

### correlate

**In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

**Call:** `Conv::correlate(array $x, array $k, int $mode, int $nout)`. The other forms: `correlateF32`, `correlateU`, `correlateUF32`.

### fftconvolve

**In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

**Call:** `Conv::fftconvolve(array $x, array $k, int $mode, int $nscratch, int $nout)`. The other forms: `fftconvolveF32`, `fftconvolveU`, `fftconvolveUF32`.

### fftcorrelate

**In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

**Call:** `Conv::fftcorrelate(array $x, array $k, int $mode, int $nscratch, int $nout)`. The other forms: `fftcorrelateF32`, `fftcorrelateU`, `fftcorrelateUF32`.

### output_len

**In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

**Call:** `Conv::outputLen(int $nx, int $nk, int $mode)`. The other forms: `outputLenF32`.

### method_cost

**In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

**Call:** `Conv::methodCost(int $method, int $nx, int $nk, int $complex)`. The other forms: `methodCostF32`.

### choose_method

**In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

**Call:** `Conv::chooseMethod(int $nx, int $nk, int $complex, int $finite)`. The other forms: `chooseMethodF32`.

### oaconvolve

**In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

**Call:** `Conv::oaconvolve(array $x, array $k, int $mode, int $nscratch, int $nout)`. The other forms: `oaconvolveF32`, `oaconvolveU`, `oaconvolveUF32`.

### oacorrelate

**In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

**Call:** `Conv::oacorrelate(array $x, array $k, int $mode, int $nscratch, int $nout)`. The other forms: `oacorrelateF32`, `oacorrelateU`, `oacorrelateUF32`.

### convolve_auto

**In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

**Call:** `Conv::convolveAuto(array $x, array $k, int $mode, int $nscratch, int $nout)`. The other forms: `convolveAutoF32`.

### correlate_auto

**In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

**Call:** `Conv::correlateAuto(array $x, array $k, int $mode, int $nscratch, int $nout)`. The other forms: `correlateAutoF32`.

### convolve_batch

**In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

**Call:** `Conv::convolveBatch(array $x, array $lens, array $k, int $mode, int $nscratch, int $nout)`. The other forms: `convolveBatchF32`.

### correlate_batch

**In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

**Call:** `Conv::correlateBatch(array $x, array $lens, array $k, int $mode, int $nscratch, int $nout)`. The other forms: `correlateBatchF32`.

### convolve_axis

**In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

**Call:** `Conv::convolveAxis(array $x, array $shape, int $axis, array $k, int $mode, int $nscratch, int $nlane, int $nout)`. The other forms: `convolveAxisF32`.

### correlate_axis

**In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

**Call:** `Conv::correlateAxis(array $x, array $shape, int $axis, array $k, int $mode, int $nscratch, int $nlane, int $nout)`. The other forms: `correlateAxisF32`.

### overlap_save

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Call:** `Conv::overlapSave(array $x, array $k, int $block, int $nscratch, int $nhistory, int $nout)`. The other forms: `overlapSaveF32`.

### direct_fir

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Call:** `Conv::directFir(array $x, array $k, int $nhistory, int $nout)`. The other forms: `directFirF32`.

### wiener_deconvolve

**In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

**Call:** `Conv::wienerDeconvolve(array $y, array $k, float $snr, int $nscratch, int $nout)`. The other forms: `wienerDeconvolveF32`, `wienerDeconvolveU`, `wienerDeconvolveUF32`.

### wiener_deconvolve_nsr

**In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

**Call:** `Conv::wienerDeconvolveNsr(array $y, array $k, array $nsr, int $nscratch, int $nout)`. The other forms: `wienerDeconvolveNsrF32`, `wienerDeconvolveNsrU`, `wienerDeconvolveNsrUF32`.

### tikhonov_gcv

**In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

**Call:** `Conv::tikhonovGcv(array $y, array $k, float $lambda, int $nscratch)`. The other forms: `tikhonovGcvF32`, `tikhonovGcvU`, `tikhonovGcvUF32`.

### richardson_lucy

**In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

**Call:** `Conv::richardsonLucy(array $y, array $k, int $iterations, int $nscratch, int $nout)`. The other forms: `richardsonLucyF32`.

### u_work_len

**In plain words:** Gives the size of the work space that the `_u` functions need.

**Call:** `Conv::uWorkLen(int $nx, int $nk, int $mode)`. The other forms: `uWorkLenF32`.

### tikhonov_lcurve

**In plain words:** Estimates a record before a known filter blurred it, and picks the smoothing strength itself. Use it when you have no good value for the strength.

**Call:** `Conv::tikhonovLcurveU(array $y, array $k, array $stdDev, int $noutStd, int $nwork, int $nscratch, int $nout)`. The other forms: `tikhonovLcurveUF32`, `tikhonovLcurve`, `tikhonovLcurveF32`.

### output_len_3d

**In plain words:** Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.

**Call:** `Conv::outputLen3d(array $shape, array $kShape, int $mode)`. The other forms: `outputLen3dF32`.

### u3_work_len

**In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

**Call:** `Conv::u3WorkLen(array $shape, array $kShape, int $mode)`. The other forms: `u3WorkLenF32`.

### circular_convolve_3d

**In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

**Call:** `Conv::circularConvolve3d(array $x, array $shape, array $k, array $kShape, int $nout)`. The other forms: `circularConvolve3dF32`.

### convolve_3d

**In plain words:** Filters a block of values in three directions. Use it for a volume of measurements.

**Call:** `Conv::convolve3d(array $x, array $shape, array $k, array $kShape, int $mode, int $nout)`. The other forms: `convolve3dF32`, `convolve3dU`, `convolve3dUF32`.

### upfirdn_len

**In plain words:** Tells you how many samples `upfirdn` writes.

**Call:** `Conv::upfirdnLen(int $nx, int $nh, int $up, int $down)`. The other forms: `upfirdnLenF32`.

### resample_poly_len

**In plain words:** Tells you how many samples the polyphase resampler writes.

**Call:** `Conv::resamplePolyLen(int $nx, int $up, int $down)`. The other forms: `resamplePolyLenF32`.

### kaiser_filter_len

**In plain words:** Tells you how many taps the designed low-pass filter has.

**Call:** `Conv::kaiserFilterLen(int $up, int $down, int $halfWidth)`. The other forms: `kaiserFilterLenF32`.

### upfirdn

**In plain words:** Inserts zeros, filters, and keeps one sample in each group. Use it with a filter of your own.

**Call:** `Conv::upfirdn(array $x, array $h, int $up, int $down, int $nout)`. The other forms: `upfirdnF32`, `upfirdnU`, `upfirdnUF32`.

### kaiser_lowpass

**In plain words:** Designs the low-pass filter that `resample_poly_kaiser` uses.

**Call:** `Conv::kaiserLowpass(int $up, int $down, int $halfWidth, float $beta, int $nh)`. The other forms: `kaiserLowpassF32`.

### resample_poly

**In plain words:** Changes the sample rate by `up / down` with a filter of your own and keeps sample 0 at time 0.

**Call:** `Conv::resamplePoly(array $x, int $up, int $down, array $h, int $nout)`. The other forms: `resamplePolyF32`, `resamplePolyU`, `resamplePolyUF32`.

### resample_poly_kaiser

**In plain words:** Changes the sample rate by `up / down` with a Kaiser low-pass filter that the library designs. This is the plain call.

**Call:** `Conv::resamplePolyKaiser(array $x, int $up, int $down, int $halfWidth, float $beta, int $nout, int $nfilter)`. The other forms: `resamplePolyKaiserF32`.

### resample_fourier

**In plain words:** Resamples a periodic signal to a new length.

**Call:** `Conv::resampleFourier(array $x, int $nout)`. The other forms: `resampleFourierF32`, `resampleFourierU`, `resampleFourierUF32`.

### savgol_coeffs_work_len

**In plain words:** Tells you how many `f64` work values `savgol_coeffs` needs.

**Call:** `Conv::savgolCoeffsWorkLen(int $window, int $degree)`. The other forms: `savgolCoeffsWorkLenF32`.

### savgol_filter_work_len

**In plain words:** Tells you how many `f64` work values `savgol_filter` and `savgol_filter_u` need.

**Call:** `Conv::savgolFilterWorkLen(int $window, int $degree)`. The other forms: `savgolFilterWorkLenF32`.

### gaussian_kernel_len

**In plain words:** Tells you how many taps a Gaussian kernel has.

**Call:** `Conv::gaussianKernelLen(float $sigma, float $truncate)`. The other forms: `gaussianKernelLenF32`.

### savgol_coeffs

**In plain words:** Gives the weights of a Savitzky-Golay window, for smoothing or for a derivative.

**Call:** `Conv::savgolCoeffs(int $window, int $degree, int $deriv, float $delta, int $ncoeffs, int $nwork)`. The other forms: `savgolCoeffsF32`.

### savgol_filter

**In plain words:** Smooths a signal, or takes its derivative, and keeps the height and width of peaks.

**Call:** `Conv::savgolFilter(array $x, int $window, int $degree, int $deriv, float $delta, int $edge, float $cval, int $nout, int $nwork)`. The other forms: `savgolFilterF32`, `savgolFilterU`, `savgolFilterUF32`.

### gaussian_kernel

**In plain words:** Gives the sampled Gaussian kernel or its first or second derivative.

**Call:** `Conv::gaussianKernel(float $sigma, int $order, float $truncate, int $nkernel)`. The other forms: `gaussianKernelF32`.

### gaussian_filter_1d

**In plain words:** Blurs a signal with a Gaussian, or takes its smoothed derivative.

**Call:** `Conv::gaussianFilter1d(array $x, float $sigma, int $order, float $truncate, int $edge, float $cval, int $nkernel, int $nout)`. The other forms: `gaussianFilter1dF32`, `gaussianFilter1dU`, `gaussianFilter1dUF32`.

### gaussian_filter_2d

**In plain words:** Blurs an image with a Gaussian, or takes a smoothed derivative along one axis.

**Call:** `Conv::gaussianFilter2d(array $x, array $shape, array $sigma, array $order, float $truncate, int $edge, float $cval, int $nkernel, int $nwork, int $nout)`. The other forms: `gaussianFilter2dF32`.

### gaussian_filter_3d

**In plain words:** Blurs a volume with a Gaussian, or takes a smoothed derivative along one axis.

**Call:** `Conv::gaussianFilter3d(array $x, array $shape, array $sigma, array $order, float $truncate, int $edge, float $cval, int $nkernel, int $nwork, int $nout)`. The other forms: `gaussianFilter3dF32`.

### baseline_asls_work_len

**In plain words:** Tells you how many `f64` work values `baseline_asls` needs.

**Call:** `Conv::baselineAslsWorkLen(int $n)`. The other forms: `baselineAslsWorkLenF32`.

### baseline_two_ranges

**In plain words:** Draws the best straight line through two stretches of the curve that hold no peak, and subtracts it.

**Call:** `Conv::baselineTwoRanges(array $x, array $y, array $left, array $right, int $nbaseline, int $ncorrected)`. The other forms: `baselineTwoRangesF32`.

### baseline_polynomial

**In plain words:** Fits a low-degree polynomial under the curve, ignoring points that stick up into peaks, and subtracts it.

**Call:** `Conv::baselinePolynomial(array $x, array $y, int $degree, int $clips, int $nbaseline, int $ncorrected)`. The other forms: `baselinePolynomialF32`.

### baseline_asls

**In plain words:** Finds a smooth baseline that stays under the peaks, and subtracts it.

**Call:** `Conv::baselineAsls(array $y, float $lambda, float $p, int $maxIter, float $tol, int $nbaseline, int $ncorrected, int $nwork)`. The other forms: `baselineAslsF32`.

### baseline_blank

**In plain words:** Subtracts a curve measured without the sample, times a scale factor.

**Call:** `Conv::baselineBlank(array $y, array $blank, float $scale, int $nbaseline, int $ncorrected)`. The other forms: `baselineBlankF32`, `baselineBlankU`, `baselineBlankUF32`.

### find_peaks_work_len

**In plain words:** Tells you how many `usize` work values `find_peaks` needs.

**Call:** `Conv::findPeaksWorkLen(int $n)`. The other forms: `findPeaksWorkLenF32`.

### find_peaks

**In plain words:** Finds the peaks of a curve and measures position, height, prominence, bases and width.

**Call:** `Conv::findPeaks(array $x, array $y, array $limits, int $npeaks, int $nwork)`. The other forms: `findPeaksF32`.

### peak_area

**In plain words:** Gives the area under the curve between two axis values.

**Call:** `Conv::peakArea(array $x, array $y, float $lo, float $hi)`. The other forms: `peakAreaF32`, `peakAreaU`, `peakAreaUF32`.

### peak_area_baseline

**In plain words:** Gives the area of a peak above the straight line between its two limits.

**Call:** `Conv::peakAreaBaseline(array $x, array $y, float $lo, float $hi)`. The other forms: `peakAreaBaselineF32`, `peakAreaBaselineU`, `peakAreaBaselineUF32`.

### peak_resolution

**In plain words:** Tells how well two neighbour peaks are separated.

**Call:** `Conv::peakResolution(Peak $a, Peak $b)`. The other forms: `peakResolutionF32`, `peakResolutionU`, `peakResolutionUF32`.

### noise_std

**In plain words:** Measures the noise of a stretch of the curve that holds no peak.

**Call:** `Conv::noiseStd(array $y)`. The other forms: `noiseStdF32`.

### peak_snr

**In plain words:** Gives the signal-to-noise ratio of a peak.

**Call:** `Conv::peakSnr(Peak $peak, float $noise)`. The other forms: `peakSnrF32`, `peakSnrU`, `peakSnrUF32`.

### exact_scratch_len

**In plain words:** Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.

**Call:** `Conv::exactScratchLen(int $nx, int $nk)`. The other forms: .

### convolve_exact

**In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

**Call:** `Conv::convolveExact(array $x, array $k, int $nscratch, int $nout)`. The other forms: .

<!-- functions:end -->

## Release notes

This is the first version of the PHP package. It is not on a package index; install it as the Install section says.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
