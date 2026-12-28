# Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conv/blob/main/vb/README.md)

This library smooths measurements, finds pattern matches, and estimates a signal before filtering.
It provides convolution, correlation, and regularized deconvolution of real samples.
The Swift package calls the C library of this project. It is for Swift 6 on Linux.
The parts for iPhone and Mac are not in this release.

## Install

The package is not on a package index yet. Build the C library with cargo, then use the `swift/`
folder as a path dependency:

```sh
cargo build --release -p ricemath-conv-capi
```

In the `Package.swift` of your program, write:

```swift
dependencies: [.package(path: "path/to/ricemath-conv/swift")],
targets: [.executableTarget(name: "App", dependencies: [.product(name: "RiceMathConv", package: "swift")])]
```

Tell the linker where the library is, and the loader where to find it when the program runs:

```sh
swift build -Xlinker -L/path/to/ricemath-conv/target/release \
  -Xlinker -rpath -Xlinker /path/to/ricemath-conv/target/release
```

## Example

This complete program is in `swift/Sources/RiceMathConvExample/main.swift`:

```swift
import RiceMathConv

do {
    let x: [Double] = [1, 2, 3, 4]
    let k: [Double] = [0.5, 0.25]
    var out = [Double](repeating: 0, count: try outputLen(nx: x.count, nk: k.count, mode: 0))
    let written = try convolve(x: x, k: k, out: &out)
    print(written, out)
    _ = try outputLen(nx: 4, nk: 2, mode: 99)
} catch let error as ConvError {
    print(error.kind, error.field)
    print(error.reason)
} catch {
    print(error)
}
```

Output:

```text
5 [0.5, 1.25, 2.0, 2.75, 1.0]
invalidInput mode
must be 0, 1 or 2
```

## Errors

Every call that can fail `throws` a `ConvError`. Use `catch let error as ConvError`.
`error.kind` is one of `invalidInput`, `noValue`, `nullPointer`, `panic` or `unknownError`.
`error.position` is the one-based place of the argument in the C call (0 when the package found
the fault before the call). `error.field` is the name of the argument and `error.reason` is the
text of the fault. A call that fails does not change your output arrays.

## Results with a standard deviation

A function with the ending `U` (for example `convolveU`) gives the same values as the function
without it, and also a standard uncertainty for each value. The standard uncertainty is a standard
deviation, in the unit of the value. You pass the standard deviation of each input in `stdDev`
(one value for all, or one for each sample) and read the result in two arrays: `out` holds the
values, and `outStd` holds the standard deviation of each value. Read `outStd[i]` as the
uncertainty of `out[i]`. Errors of different samples are independent. A value of `NaN` or a
negative value in `stdDev` is an error that names `std_dev`. A function that gives one number
and its uncertainty returns `Uncertain` with the fields `value` and `standardDeviation`. The
note of each function says how its uncertainty is made.

## Functions

Every function is a top-level function of the module `RiceMathConv`. `[Double]` holds f64
samples; the `[Float]` form of the same name holds f32 samples. Use mode 0 for full, 1 for same,
and 2 for valid; `mode` is 0 when you leave it out. An output array is an `inout` argument: make
it long enough before the call. A `scratch` array holds two `Double` (or `Float`) for each
complex element. A function that has only integer inputs has an `F32` form with a different name,
for example `fftLenF32`. Peaks come back as `Peak` (or `PeakF32`) with the fields `index`,
`position`, `height`, `fitHeight`, `prominence`, `leftBase`, `rightBase`, `width`, `leftX` and
`rightX`. Signals have unit `U`, kernels unit `V`, and convolution and correlation outputs unit
`U·V`. Each `bulk` and `batch` call, for example `convolveBatch`, has its own line in the table.
Functions that are not in this package are in `swift/not-in-this-package.tsv`.

<!-- functions:begin -->
| Function | Inputs | Result |
| --- | --- | --- |
| `fftLen` | `nx`: signal length in samples; `nk`: kernel length in samples | Returns the smallest power of two at least `nx + nk - 1`, in samples. |
| `fftScratchLen` | `nx`: signal length in samples; `nk`: kernel length in samples | Returns `2 * L + L / 2` complex elements, where `L = fft_len(nx, nk)`. |
| `oaBlockLen` | `nx`: signal length in samples; `nk`: kernel length in samples | Returns an FFT length `N` in samples. |
| `oaScratchLen` | `nx`: signal length in samples; `nk`: kernel length in samples | Returns `2 * N + N / 2` complex elements, where `N = oa_block_len(nx, nk)`. |
| `streamScratchLen` | `nk`: kernel length in samples; `block`: maximum group length in samples | Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`. |
| `wienerScratchLen` | `ny`: observed signal length in samples | Returns `2 * ny + ny / 2` complex elements. |
| `circularConvolve` | `x`: signal samples in `U`; `k`: weights in `V`; `out`: output space in `U·V` | Writes and returns `x.count` samples in `U·V`. |
| `circularCorrelate` | `x`: signal samples in `U`; `k`: weights in `V`; `out`: output space in `U·V` | Writes and returns `x.count` samples in `U·V`. |
| `circularConvolve2d` | `x`: nonempty row-major grid in `U`; `k`: nonempty row-major weights in `V`; `out`: output space in `U·V`; `rows`: signal row count; `k_rows`: kernel row count | Writes and returns `x.count` samples in `U·V`. |
| `circularCorrelate2d` | `x`: nonempty row-major grid in `U`; `k`: nonempty row-major weights in `V`; `out`: output space in `U·V`; `rows`: signal row count; `k_rows`: kernel row count | Writes and returns `x.count` samples in `U·V`. |
| `convolve` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V` | Returns the number of samples written to `out`, for the chosen mode. |
| `correlate` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V` | Returns the number of samples written to `out`, for the chosen mode. |
| `fftconvolve` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V`; `scratch`: temporary complex elements | Returns the number of samples written to `out`, for the chosen mode. |
| `fftcorrelate` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V`; `scratch`: temporary complex elements | Returns the number of samples written to `out`, for the chosen mode. |
| `outputLen` | `nx`: signal length in samples; `nk`: kernel length in samples; `mode`: `Full`, `Same`, or `Valid` | Returns a sample count: `nx + nk - 1` for Full, `nx` for Same, or `nx - nk + 1` for Valid. |
| `methodCost` | `method`: `Direct`, `Fft`, or `OverlapAdd`; `nx`: signal length in samples; `nk`: kernel length in samples; `complex`: true for complex samples, false for real samples | Returns an estimated real-operation count, capped at `usize::MAX`; it is not a time in seconds. |
| `chooseMethod` | `nx`: signal length in samples; `nk`: kernel length in samples; `complex`: true for complex samples, false for real samples; `finite`: true only when all input samples are finite | Returns `Direct`, `Fft`, or `OverlapAdd`; ties prefer them in that order. |
| `oaconvolve` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V`; `scratch`: temporary complex elements | Returns the number of samples written to `out`, for the chosen mode. |
| `oacorrelate` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V`; `scratch`: temporary complex elements | Returns the number of samples written to `out`, for the chosen mode. |
| `convolveAuto` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V`; `scratch`: temporary complex elements | Returns the number of samples written to `out`, for the chosen mode. |
| `correlateAuto` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: output space in `U·V`; `scratch`: temporary complex elements | Returns the number of samples written to `out`, for the chosen mode. |
| `convolveBatch` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: samples in `U·V`; `lens`: sample counts for consecutive records within `x`; `scratch`: complex work elements | Writes each record result in record order and returns their total sample count. |
| `correlateBatch` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: samples in `U·V`; `lens`: sample counts for consecutive records within `x`; `scratch`: complex work elements | Writes each record result in record order and returns their total sample count. |
| `convolveAxis` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: samples in `U·V`; `shape`: `[rows, cols]`, in samples; `axis`: `0` for columns or `1` for rows; `scratch`: complex work elements; `lane`: temporary samples | Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count. |
| `correlateAxis` | `x`: signal samples in `U`; `k`: weights in `V`; `mode`: `Full`, `Same`, or `Valid`; `out`: samples in `U·V`; `shape`: `[rows, cols]`, in samples; `axis`: `0` for columns or `1` for rows; `scratch`: complex work elements; `lane`: temporary samples | Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count. |
| `overlapSave` | `x`: signal samples in `U`; `k`: weights in `V`; `out`: output space in `U·V`; `history`: temporary samples in `U`; `block`: input group length in samples; `scratch`: complex work elements | Writes and returns `x.count + k.count - 1` samples and resets history. |
| `directFir` | `x`: signal samples in `U`; `k`: weights in `V`; `out`: output space in `U·V`; `history`: temporary samples in `U` | Writes and returns `x.count + k.count - 1` samples and resets history. |
| `wienerDeconvolve` | `y`: observations in `U`; `k`: weights with no unit; `snr`: signal-to-noise power ratio; `out`: space in `U`; `scratch`: complex work elements | Writes and returns `y.count` estimated samples in `U`; the model joins the end to the start. |
| `wienerDeconvolveNsr` | `y`: observations in `U`; `k`: weights with no unit; `nsr`: noise-to-signal power ratios; `out`: space in `U`; `scratch`: complex work elements | Writes and returns `y.count` estimated samples in `U`; the model joins the end to the start. |
| `tikhonovGcv` | `y`: observations in `U`; `k`: weights with no unit; `lambda`: smoothing strength; `scratch`: complex work elements | Returns one GCV score in squared observation units (`U²`); smaller scores indicate a better setting by this rule. |
| `richardsonLucy` | `y`: real `f32` or `f64` samples in `U`; `k`: real weights with no unit; `iterations`: correction count; `out`: space in `U`; `scratch`: real work elements | Writes and returns `y.count` estimated samples in `U` for a circular filter model. |
| `uWorkLen` | `nx`, `nk`: signal and kernel lengths; `mode`: `Full`, `Same`, or `Valid` | Returns `2 nx + 2 nk + nout` work samples. |
| `convolveU` | `x`, `k`: signal and kernel as for the function without `_u`; `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; `out_std`, `work`: output uncertainty and work space | Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`). |
| `correlateU` | `x`, `k`: signal and kernel as for the function without `_u`; `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; `out_std`, `work`: output uncertainty and work space | Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`). |
| `fftconvolveU` | `x`, `k`: signal and kernel as for the function without `_u`; `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; `out_std`, `work`: output uncertainty and work space | Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`). |
| `fftcorrelateU` | `x`, `k`: signal and kernel as for the function without `_u`; `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; `out_std`, `work`: output uncertainty and work space | Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`). |
| `oaconvolveU` | `x`, `k`: signal and kernel as for the function without `_u`; `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; `out_std`, `work`: output uncertainty and work space | Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`). |
| `oacorrelateU` | `x`, `k`: signal and kernel as for the function without `_u`; `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; `out_std`, `work`: output uncertainty and work space | Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`). |
| `circularConvolveU` | `x`, `k`: signal and kernel as for the function without `_u`; `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; `out_std`, `work`: output uncertainty and work space | Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`). |
| `circularCorrelateU` | `x`, `k`: signal and kernel as for the function without `_u`; `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; `out_std`, `work`: output uncertainty and work space | Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`). |
| `wienerDeconvolveU` | `y`, `k`: measured signal and kernel as for the function without `_u`; `std_dev`: standard uncertainty of `y`, one value or one for each sample; `out_std` (not for the score) and `work`: output and work space; `scratch`: complex work elements | Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`). |
| `wienerDeconvolveNsrU` | `y`, `k`: measured signal and kernel as for the function without `_u`; `std_dev`: standard uncertainty of `y`, one value or one for each sample; `out_std` (not for the score) and `work`: output and work space; `scratch`: complex work elements | Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`). |
| `tikhonovLcurveU` | `y`, `k`: as for `tikhonov_lcurve`; `std_dev`: uncertainty of each observation in `U`; `out`, `out_std`: space in `U`; `work`: real work elements; `scratch`: complex work elements | Writes the same estimate as `tikhonov_lcurve`, with the same bits, and one standard uncertainty for each sample. |
| `tikhonovLcurve` | `y`: observations in `U`; `k`: weights with no unit; `out`: space in `U`; `scratch`: complex work elements | Writes `y.count` estimated samples and returns the chosen strength, with no unit. |
| `tikhonovGcvU` | `y`, `k`: measured signal and kernel as for the function without `_u`; `std_dev`: standard uncertainty of `y`, one value or one for each sample; `out_std` (not for the score) and `work`: output and work space; `scratch`: complex work elements | Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`). |
| `outputLen3d` | `shape`: three signal sizes | Returns the product of the output sizes of the three axes. |
| `u3WorkLen` | `shape`: three signal sizes | Returns `2 * nx + 2 * nk + nout` elements, with `nx` and `nk` the sample counts of the signal and the kernel. |
| `circularConvolve3d` | `x`: signal samples in row-major order, with the last index fastest; `shape`: three positive sizes whose product is `x.count`; `k`: weights, nonempty; `out`: space | Writes and returns `x.count` samples with the shape of `x`. |
| `convolve3d` | `x`, `shape`, `k`, `k_shape`: as for `circular_convolve_3d`; `mode`: `Full`, `Same` or `Valid`, applied on each axis as `convolve_axis` does; `out`: space | Writes and returns the number of output samples in row-major order. |
| `convolve3dU` | `x`, `shape`, `k`, `k_shape`, `mode`, `out`: as for `convolve_3d`; `sd`: `std_dev` for the signal and `std_dev_k` for the kernel; `out_std`: space for one uncertainty for each output; `work`: real work elements | Writes the same values as `convolve_3d`, with the same bits, and the standard uncertainty of each output. |
| `upfirdnLen` | `nx`, `nh`: lengths of the signal and of the filter, at least 1; `up`, `down`: integer factors, at least 1 | Returns the number of output samples. |
| `resamplePolyLen` | `nx`: signal length, at least 1; `up`, `down`: integers, at least 1 | Returns the number of output samples. |
| `kaiserFilterLen` | `up`, `down`: integers, at least 1; `half_width`: filter half width in samples of the slower rate, at least 1 | Returns `2 half_width m + 1`. |
| `upfirdn` | `x`: signal, not empty (any unit); `h`: filter taps, not empty; `up`, `down`: integers, at least 1; `out`: at least `upfirdn_len(..)` elements | Writes `y[n] = sum_i x[i] h[n down - i up]` and returns the length. |
| `upfirdnU` | `x`, `h`, `up`, `down`, `out`: as for the function without `_u`; `std_dev`: standard uncertainty of each sample of `x`, in the unit of `x`: one value or one for each sample, finite and not negative; `out_std`: output slice, at least the result length | Returns the output length; `out_std[n]` is the standard uncertainty of `out[n]`. |
| `kaiserLowpass` | `up`, `down`, `half_width`: as for `kaiser_filter_len`; `beta`: window shape, finite, `0` to `100` (no unit); `h`: at least `kaiser_filter_len(..)` elements | Writes the taps and returns the length. |
| `resamplePoly` | `x`: signal, not empty; `up`, `down`: integers, at least 1; `h`: odd number of taps, pass-band gain `up`, for the reduced ratio; `out`: at least `resample_poly_len(..)` elements | Writes `y[n] = sum_i x[i] h[n down + D - i up]` and returns `ceil(nx up / down)`. |
| `resamplePolyU` | `x`, `up`, `down`, `h`, `out`: as for the function without `_u`; `std_dev`: standard uncertainty of each sample of `x`, in the unit of `x`: one value or one for each sample, finite and not negative; `out_std`: output slice, at least the result length | Returns the output length with `out_std`. |
| `resamplePolyKaiser` | `x`, `up`, `down`, `out`: as for `resample_poly`; `half_width`, `beta`: filter design; `filter`: work memory, at least `kaiser_filter_len(..)` elements | Returns `ceil(nx up / down)`. |
| `resampleFourier` | `x`: one period, not empty; `out`: the new period, not empty | Returns `out.count`. |
| `resampleFourierU` | `x`, `out`: as for the function without `_u`; `std_dev`: standard uncertainty of each sample of `x`, in the unit of `x`: one value or one for each sample, finite and not negative; `out_std`: output slice, at least the result length | Returns `out.count` with `out_std`. |
| `savgolCoeffsWorkLen` | `window`: odd, at least 1; `degree`: less than `window` | Returns the number of `f64` values. |
| `savgolFilterWorkLen` | `window`: odd, at least 1; `degree`: less than `window` | Returns the number of `f64` values. |
| `gaussianKernelLen` | `sigma`: standard deviation in samples, finite and positive; `truncate`: radius in standard deviations, finite and positive | Returns the number of taps. |
| `savgolCoeffs` | `window`: odd, at least 1 (samples); `degree`: polynomial degree, less than `window`; `deriv`: derivative order, at most `degree`; `delta`: distance between samples, finite and positive; `coeffs`: output, at least `window` long; `work`: at least `savgol_coeffs_work_len(window, degree)` values | Returns `window`. |
| `savgolFilter` | `x`: samples, not empty; `spec`: `SavgolSpec { window, degree, deriv, delta }` (see `savgol_coeffs`); `edge`: `Reflect`, `Nearest`, `Constant`, `Periodic` or `Polynomial` (needs `x.count >= window`); `cval`: the value for `Constant`; `out`: at least `x.count` long; `work`: at least `savgol_filter_work_len(window, degree)` `f64` values | Returns `x.count`. |
| `savgolFilterU` | `x`, `spec`, `edge`, `cval`, `out`, `work`: as for the function without `_u`; `std_dev`: standard uncertainty of each sample, in the unit of `x`: one value or one for each sample, finite and not negative; `out_std`: output, at least `x.count` long | Returns `x.count` with `out_std`. |
| `gaussianKernel` | `sigma`: standard deviation in samples; `order`: 0, 1 or 2; `kernel`: at least `gaussian_kernel_len(sigma, truncate)` long | Returns the number of taps. |
| `gaussianFilter1d` | `x`: samples, not empty; `sigma`, `order`, `truncate`: as for `gaussian_kernel`; `edge`, `cval`: `Reflect`, `Nearest`, `Constant` (with `cval`) or `Periodic`; `kernel`: work memory, at least `gaussian_kernel_len(sigma, truncate)` long; `out`: at least `x.count` long | Returns `x.count`. |
| `gaussianFilter1dU` | `x`, `edge`, `cval`, `kernel`, `out`: as for the function without `_u`; `spec`: `GaussianSpec { sigma: [s], order: [o], truncate }`; `std_dev`: standard uncertainty of each sample, in the unit of `x`: one value or one for each sample, finite and not negative; `out_std`: output, at least `x.count` long | Returns `x.count` with `out_std`. |
| `gaussianFilter2d` | `x`: row-major image, at least `rows cols` samples; `spec`: `GaussianSpec { sigma: [s0, s1], order: [o0, o1], truncate }`; `edge`, `cval`: as for `gaussian_filter_1d`; `kernel`: at least the larger `gaussian_kernel_len` of the axes; `work`, `out`: at least `rows cols` long | Returns `rows cols`. |
| `gaussianFilter3d` | `x`: row-major volume, element `(p, r, c)` at `(p rows + r) cols + c`; `spec`: `GaussianSpec { sigma: [s0, s1, s2], order: [o0, o1, o2], truncate }`; `edge`, `cval`, `kernel`: as for `gaussian_filter_2d`; `work`, `out`: at least `planes rows cols` long | Returns `planes rows cols`. |
| `baselineAslsWorkLen` | `n`: number of points | Returns the number of `f64` values. |
| `baselineTwoRanges` | `x`, `y`: axis and curve, same length, not empty, finite; `left`, `right`: `[low, high]` ranges of `x`, ends included, `low <= high`. Together they need at least 2 points with two different `x`; `baseline`, `corrected`: outputs, at least `x.count` long | Returns `x.count`. |
| `baselinePolynomial` | `x`, `y`: axis and curve, same length, not empty, finite; `degree`: 0 to 8 and less than `x.count`; `clips`: number of clip rounds, 0 for a plain fit; `baseline`, `corrected`: outputs, at least `x.count` long | Returns `x.count`. |
| `baselineAsls` | `y`: curve, at least 3 points, finite; `lambda`: smoothness, positive; `p`: asymmetry, between 0 and 1 (not included); `max_iter`: most solves, at least 1; `tol`: stop when the largest change of the baseline is at most `tol` times the largest `/y/`; `baseline`, `corrected`: outputs, at least `y.count` long; `work`: at least `baseline_asls_work_len(y.count)` `f64` values | Returns the number of solves done. |
| `baselineBlank` | `y`, `blank`: curves of the same length, not empty, finite, same unit; `scale`: finite, no unit (for example the ratio of the measuring times); `baseline`, `corrected`: outputs, at least `y.count` long | Returns `y.count`. |
| `baselineBlankU` | `y`, `blank`, `scale`, `baseline`, `corrected`: as for the function without `_u`; `std_y`, `std_blank`: standard uncertainties in the unit of `y`: one value or one for each sample, finite and not negative; `out_std`: output, at least `y.count` long | Returns `y.count` with `out_std`. |
| `findPeaksWorkLen` | `n`: number of samples | Returns `2 n`. |
| `findPeaks` | `x`, `y`: axis (strictly increasing) and curve, same length, not empty, finite. A curve with NaN is an error; `limits`: smallest height (any finite value), smallest prominence, distance and width (finite, not negative), and the width fraction in `(0, 1]`; `peaks`: output, at least as long as the number of peaks found; `work`: at least `find_peaks_work_len(x.count)` values | Returns the number of peaks, written in the order of the index. |
| `peakArea` | `x`, `y`: axis and curve as for `find_peaks`; `lo`, `hi`: limits, finite, `x[0] <= lo < hi <= last x` | Returns the area. |
| `peakAreaBaseline` | `x`, `y`, `lo`, `hi`: as for `peak_area` | Returns the area above the line. |
| `peakAreaU` | `x`, `y`, `lo`, `hi`: as for `peak_area`; `std_y`: standard uncertainties in the unit of `y`: one value or one for each sample, finite and not negative | Returns `(area, std)`. |
| `peakAreaBaselineU` | `x`, `y`, `lo`, `hi`, `std_y`: as for `peak_area_u` | Returns `(area, std)`. |
| `peakResolution` | `a`, `b`: peaks with a finite position and a width above 0 | Returns `R`, without unit. |
| `peakResolutionU` | `a`, `b`: as for `peak_resolution`; `std_position`, `std_width`: standard uncertainties of the two positions and of the two widths, finite and not negative | Returns `(R, std)`. |
| `noiseStd` | `y`: at least 2 finite samples | Returns the standard deviation. |
| `peakSnr` | `peak`: a found peak; `noise`: standard deviation in the unit of `y`, finite and above 0 | Returns the ratio. |
| `peakSnrU` | `peak`, `noise`: as for `peak_snr`; `std_prominence`, `std_noise`: standard uncertainties, finite and not negative | Returns `(S/N, std)`. |
| `exactScratchLen` | `nx`: signal length in samples; `nk`: kernel length in samples | Returns 0 when direct sums are used, else `2 * L + 5 * (nx + nk - 1)` elements, where `L` is the smallest power of two at least `nx + nk - 1`. |
| `convolveExact` | `x`: `i64` signal values; `k`: `i64` weights; `out`: `i128` space; `scratch`: `u64` work elements | Writes and returns `x.count + k.count - 1` exact sums as `i128`. |
| `errorKind` | `code`: the native error code, from 0 to 5 | Returns the kind of the error. |
| `errorKindName` | `code`: the native error code, from 0 to 5 | Returns the name as text. |
| `version` | No input | Returns the version as text, for example `0.1.2`. |

### fftLen

**Call:** `func fftLen(nx: Int, nk: Int) throws -> Int`; `func fftLenF32(nx: Int, nk: Int) throws -> Int`

**In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

**Inputs:** - `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns the smallest power of two at least `nx + nk - 1`, in samples.

**It fails when:** Either length is zero or the full length or its next power of two exceeds `usize`.

### fftScratchLen

**Call:** `func fftScratchLen(nx: Int, nk: Int) throws -> Int`; `func fftScratchLenF32(nx: Int, nk: Int) throws -> Int`

**In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

**Inputs:** - `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns `2 * L + L / 2` complex elements, where `L = fft_len(nx, nk)`.

**It fails when:** Either length is zero or the transform or work length exceeds `usize`.

### oaBlockLen

**Call:** `func oaBlockLen(nx: Int, nk: Int) throws -> Int`; `func oaBlockLenF32(nx: Int, nk: Int) throws -> Int`

**In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

**Inputs:** - `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns an FFT length `N` in samples. It is the smaller of `fft_len(nx, nk)` and the next power of two at least `8 * nk`; if the latter cannot fit, it uses the full FFT length. Each block holds `N - nk + 1` input samples.

**It fails when:** Either length is zero or the full transform length exceeds `usize`.

### oaScratchLen

**Call:** `func oaScratchLen(nx: Int, nk: Int) throws -> Int`; `func oaScratchLenF32(nx: Int, nk: Int) throws -> Int`

**In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

**Inputs:** - `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns `2 * N + N / 2` complex elements, where `N = oa_block_len(nx, nk)`.

**It fails when:** Either length is zero or a required transform or work length exceeds `usize`.

### streamScratchLen

**Call:** `func streamScratchLen(nk: Int, block: Int) throws -> Int`; `func streamScratchLenF32(nk: Int, block: Int) throws -> Int`

**In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

**Inputs:** - `nk`: kernel length in samples; at least 1.
- `block`: maximum group length in samples; at least 1.

**Result:** Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`.

**It fails when:** Either input is zero or a required length exceeds `usize`.

### wienerScratchLen

**Call:** `func wienerScratchLen(ny: Int) throws -> Int`; `func wienerScratchLenF32(ny: Int) throws -> Int`

**In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

**Inputs:** - `ny`: observed signal length in samples; a nonzero power of two.

**Result:** Returns `2 * ny + ny / 2` complex elements.

**It fails when:** The length is zero, is not a power of two, or the work length exceeds `usize`.

### circularConvolve

**Call:** `func circularConvolve(x: [Double], k: [Double], out: inout [Double]) throws -> Int`; `func circularConvolve(x: [Float], k: [Float], out: inout [Float]) throws -> Int`

**In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; nonempty and no longer than `x`.
- `out`: output space in `U·V`; at least `x.count` samples.

**Result:** Writes and returns `x.count` samples in `U·V`.

**It fails when:** An input is empty, the kernel is longer than the signal, or output space is too short.

### circularCorrelate

**Call:** `func circularCorrelate(x: [Double], k: [Double], out: inout [Double]) throws -> Int`; `func circularCorrelate(x: [Float], k: [Float], out: inout [Float]) throws -> Int`

**In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; nonempty and no longer than `x`.
- `out`: output space in `U·V`; at least `x.count` samples.

**Result:** Writes and returns `x.count` samples in `U·V`.

**It fails when:** An input is empty, the kernel is longer than the signal, or output space is too short.

### circularConvolve2d

**Call:** `func circularConvolve2d(x: [Double], rows: Int, k: [Double], kRows: Int, out: inout [Double]) throws -> Int`; `func circularConvolve2d(x: [Float], rows: Int, k: [Float], kRows: Int, out: inout [Float]) throws -> Int`

**In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

**Inputs:** - `x`: nonempty row-major grid in `U`; sample values are not restricted.
- `k`: nonempty row-major weights in `V`; each grid dimension must fit inside the corresponding signal dimension.
- `out`: output space in `U·V`; at least `x.count` samples.
- `rows`: signal row count; positive and divides `x.count` exactly.
- `k_rows`: kernel row count; positive and divides `k.count` exactly.

**Result:** Writes and returns `x.count` samples in `U·V`.

**It fails when:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short.

### circularCorrelate2d

**Call:** `func circularCorrelate2d(x: [Double], rows: Int, k: [Double], kRows: Int, out: inout [Double]) throws -> Int`; `func circularCorrelate2d(x: [Float], rows: Int, k: [Float], kRows: Int, out: inout [Float]) throws -> Int`

**In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

**Inputs:** - `x`: nonempty row-major grid in `U`; sample values are not restricted.
- `k`: nonempty row-major weights in `V`; each grid dimension must fit inside the corresponding signal dimension.
- `out`: output space in `U·V`; at least `x.count` samples.
- `rows`: signal row count; positive and divides `x.count` exactly.
- `k_rows`: kernel row count; positive and divides `k.count` exactly.

**Result:** Writes and returns `x.count` samples in `U·V`.

**It fails when:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short.

### convolve

**Call:** `func convolve(x: [Double], k: [Double], mode: Int32 = 0, out: inout [Double]) throws -> Int`; `func convolve(x: [Float], k: [Float], mode: Int32 = 0, out: inout [Float]) throws -> Int`

**In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.count <= x.count`.
- `out`: output space in `U·V`; at least `output_len(x.count, k.count, mode)` samples.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`.

### correlate

**Call:** `func correlate(x: [Double], k: [Double], mode: Int32 = 0, out: inout [Double]) throws -> Int`; `func correlate(x: [Float], k: [Float], mode: Int32 = 0, out: inout [Float]) throws -> Int`

**In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.count <= x.count`.
- `out`: output space in `U·V`; at least `output_len(x.count, k.count, mode)` samples.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`.

### fftconvolve

**Call:** `func fftconvolve(x: [Double], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int`; `func fftconvolve(x: [Float], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.count <= x.count`.
- `out`: output space in `U·V`; at least `output_len(x.count, k.count, mode)` samples.
- `scratch`: temporary complex elements; at least `fft_scratch_len(x.count, k.count)`.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

### fftcorrelate

**Call:** `func fftcorrelate(x: [Double], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int`; `func fftcorrelate(x: [Float], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.count <= x.count`.
- `out`: output space in `U·V`; at least `output_len(x.count, k.count, mode)` samples.
- `scratch`: temporary complex elements; at least `fft_scratch_len(x.count, k.count)`.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

### outputLen

**Call:** `func outputLen(nx: Int, nk: Int, mode: Int32 = 0) throws -> Int`; `func outputLenF32(nx: Int, nk: Int, mode: Int32 = 0) throws -> Int`

**In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

**Inputs:** - `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` requires `nk <= nx`.

**Result:** Returns a sample count: `nx + nk - 1` for Full, `nx` for Same, or `nx - nk + 1` for Valid.

**It fails when:** Either length is zero, Valid has `nk > nx`, or the Full length exceeds `usize`.

### methodCost

**Call:** `func methodCost(method: Int32, nx: Int, nk: Int, complex: Int32) throws -> Int`; `func methodCostF32(method: Int32, nx: Int, nk: Int, complex: Int32) throws -> Int`

**In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

**Inputs:** - `method`: `Direct`, `Fft`, or `OverlapAdd`; no unit.
- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.
- `complex`: true for complex samples, false for real samples; no unit.

**Result:** Returns an estimated real-operation count, capped at `usize::MAX`; it is not a time in seconds.

**It fails when:** Either input length is zero, or the selected transform method needs a transform length that exceeds `usize`. Direct counts saturate without failure.

### chooseMethod

**Call:** `func chooseMethod(nx: Int, nk: Int, complex: Int32, finite: Int32) throws -> Int32`; `func chooseMethodF32(nx: Int, nk: Int, complex: Int32, finite: Int32) throws -> Int32`

**In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

**Inputs:** - `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.
- `complex`: true for complex samples, false for real samples; no unit.
- `finite`: true only when all input samples are finite; no unit.

**Result:** Returns `Direct`, `Fft`, or `OverlapAdd`; ties prefer them in that order. A false `finite` selects `Direct`.

**It fails when:** Either input length is zero; unavailable transform sizes are skipped.

### oaconvolve

**Call:** `func oaconvolve(x: [Double], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int`; `func oaconvolve(x: [Float], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.count <= x.count`.
- `out`: output space in `U·V`; at least `output_len(x.count, k.count, mode)` samples.
- `scratch`: temporary complex elements; at least `oa_scratch_len(x.count, k.count)`.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

### oacorrelate

**Call:** `func oacorrelate(x: [Double], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int`; `func oacorrelate(x: [Float], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.count <= x.count`.
- `out`: output space in `U·V`; at least `output_len(x.count, k.count, mode)` samples.
- `scratch`: temporary complex elements; at least `oa_scratch_len(x.count, k.count)`.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

### convolveAuto

**Call:** `func convolveAuto(x: [Double], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int`; `func convolveAuto(x: [Float], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.count <= x.count`.
- `out`: output space in `U·V`; at least `output_len(x.count, k.count, mode)` samples.
- `scratch`: temporary complex elements; at least `fft_scratch_len(x.count, k.count)`; required even for a direct choice.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

### correlateAuto

**Call:** `func correlateAuto(x: [Double], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int`; `func correlateAuto(x: [Float], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.count <= x.count`.
- `out`: output space in `U·V`; at least `output_len(x.count, k.count, mode)` samples.
- `scratch`: temporary complex elements; at least `fft_scratch_len(x.count, k.count)`; required even for a direct choice.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

### convolveBatch

**Call:** `func convolveBatch(x: [Double], lens: [Int], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int`; `func convolveBatch(x: [Float], lens: [Int], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs the kernel to fit every record.
- `out`: samples in `U·V`; space for the sum of `output_len` over all records.
- `lens`: sample counts for consecutive records within `x`; nonempty, all positive, with a checked sum equal to `x.count`.
- `scratch`: complex work elements; at least `fft_scratch_len(max(lens), k.count)`.

**Result:** Writes each record result in record order and returns their total sample count.

**It fails when:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.count` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `usize`.

### correlateBatch

**Call:** `func correlateBatch(x: [Double], lens: [Int], k: [Double], mode: Int32 = 0, scratch: inout [Double], out: inout [Double]) throws -> Int`; `func correlateBatch(x: [Float], lens: [Int], k: [Float], mode: Int32 = 0, scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs the kernel to fit every record.
- `out`: samples in `U·V`; space for the sum of `output_len` over all records.
- `lens`: sample counts for consecutive records within `x`; nonempty, all positive, with a checked sum equal to `x.count`.
- `scratch`: complex work elements; at least `fft_scratch_len(max(lens), k.count)`.

**Result:** Writes each record result in record order and returns their total sample count.

**It fails when:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.count` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `usize`.

### convolveAxis

**Call:** `func convolveAxis(x: [Double], shape: [Int], axis: Int, k: [Double], mode: Int32 = 0, scratch: inout [Double], lane: inout [Double], out: inout [Double]) throws -> Int`; `func convolveAxis(x: [Float], shape: [Int], axis: Int, k: [Float], mode: Int32 = 0, scratch: inout [Float], lane: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs the kernel to fit the selected axis.
- `out`: samples in `U·V`; at least the product of the unchanged dimension and `output_len(shape[axis], k.count, mode)`.
- `shape`: `[rows, cols]`, in samples; both positive; their checked product equals `x.count`.
- `axis`: `0` for columns or `1` for rows.
- `scratch`: complex work elements; at least `fft_scratch_len(shape[axis], k.count)`.
- `lane`: temporary samples; for axis 0, at least `shape[0] + m`, where `m = output_len(shape[0], k.count, mode)`; axis 1 accepts an empty buffer.

**Result:** Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.

**It fails when:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `x.count` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed `usize`.

### correlateAxis

**Call:** `func correlateAxis(x: [Double], shape: [Int], axis: Int, k: [Double], mode: Int32 = 0, scratch: inout [Double], lane: inout [Double], out: inout [Double]) throws -> Int`; `func correlateAxis(x: [Float], shape: [Int], axis: Int, k: [Float], mode: Int32 = 0, scratch: inout [Float], lane: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs the kernel to fit the selected axis.
- `out`: samples in `U·V`; at least the product of the unchanged dimension and `output_len(shape[axis], k.count, mode)`.
- `shape`: `[rows, cols]`, in samples; both positive; their checked product equals `x.count`.
- `axis`: `0` for columns or `1` for rows.
- `scratch`: complex work elements; at least `fft_scratch_len(shape[axis], k.count)`.
- `lane`: temporary samples; for axis 0, at least `shape[0] + m`, where `m = output_len(shape[0], k.count, mode)`; axis 1 accepts an empty buffer.

**Result:** Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.

**It fails when:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `x.count` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed `usize`.

### overlapSave

**Call:** `func overlapSave(x: [Double], k: [Double], block: Int, scratch: inout [Double], history: inout [Double], out: inout [Double]) throws -> Int`; `func overlapSave(x: [Float], k: [Float], block: Int, scratch: inout [Float], history: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `out`: output space in `U·V`; at least `x.count + k.count - 1` samples.
- `history`: temporary samples in `U`; exactly `k.count - 1` elements.
- `block`: input group length in samples; at least 1.
- `scratch`: complex work elements; at least `stream_scratch_len(k.count, block)`.

**Result:** Writes and returns `x.count + k.count - 1` samples and resets history.

**It fails when:** An input is empty, history has the wrong length, or output space is too short. Block can be zero or scratch can be too short. A required length can exceed `usize`.

### directFir

**Call:** `func directFir(x: [Double], k: [Double], history: inout [Double], out: inout [Double]) throws -> Int`; `func directFir(x: [Float], k: [Float], history: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Inputs:** - `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `out`: output space in `U·V`; at least `x.count + k.count - 1` samples.
- `history`: temporary samples in `U`; exactly `k.count - 1` elements.

**Result:** Writes and returns `x.count + k.count - 1` samples and resets history.

**It fails when:** An input is empty, history has the wrong length, or output space is too short. A required length can exceed `usize`.

### wienerDeconvolve

**Call:** `func wienerDeconvolve(y: [Double], k: [Double], snr: Double, scratch: inout [Double], out: inout [Double]) throws -> Int`; `func wienerDeconvolve(y: [Float], k: [Float], snr: Float, scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

**Inputs:** - `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.count` elements; sample values are not restricted.
- `snr`: signal-to-noise power ratio; no unit; finite and greater than zero.
- `out`: space in `U`; at least `y.count` samples.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.count)`.

**Result:** Writes and returns `y.count` estimated samples in `U`; the model joins the end to the start.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `usize`.

### wienerDeconvolveNsr

**Call:** `func wienerDeconvolveNsr(y: [Double], k: [Double], nsr: [Double], scratch: inout [Double], out: inout [Double]) throws -> Int`; `func wienerDeconvolveNsr(y: [Float], k: [Float], nsr: [Float], scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

**Inputs:** - `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.count` elements; sample values are not restricted.
- `nsr`: noise-to-signal power ratios; no unit; exactly `y.count` finite positive values in FFT bin order.
- `out`: space in `U`; at least `y.count` samples.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.count)`.

**Result:** Writes and returns `y.count` estimated samples in `U`; the model joins the end to the start.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range and array length. Scratch length can exceed `usize`.

### tikhonovGcv

**Call:** `func tikhonovGcv(y: [Double], k: [Double], lambda: Double, scratch: inout [Double]) throws -> Double`; `func tikhonovGcv(y: [Float], k: [Float], lambda: Float, scratch: inout [Float]) throws -> Float`

**In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

**Inputs:** - `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.count` elements; sample values are not restricted.
- `lambda`: smoothing strength; no unit; finite and greater than zero.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.count)`.

**Result:** Returns one GCV score in squared observation units (`U²`); smaller scores indicate a better setting by this rule.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `usize`.

### richardsonLucy

**Call:** `func richardsonLucy(y: [Double], k: [Double], iterations: Int, scratch: inout [Double], out: inout [Double]) throws -> Int`; `func richardsonLucy(y: [Float], k: [Float], iterations: Int, scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

**Inputs:** - `y`: real `f32` or `f64` samples in `U`; nonempty, finite, and nonnegative.
- `k`: real weights with no unit; nonempty, finite, nonnegative, no longer than `y`, and with sum greater than zero.
- `iterations`: correction count; at least 1; no unit.
- `out`: space in `U`; at least `y.count` samples.
- `scratch`: real work elements; at least `2 * y.count` samples.

**Result:** Writes and returns `y.count` estimated samples in `U` for a circular filter model.

**It fails when:** A sample or length violates the stated range, the kernel sum is not positive, the iteration count is zero, or a buffer is too short. Work length can exceed `usize`.

### uWorkLen

**Call:** `func uWorkLen(nx: Int, nk: Int, mode: Int32 = 0) throws -> Int`; `func uWorkLenF32(nx: Int, nk: Int, mode: Int32 = 0) throws -> Int`

**In plain words:** Gives the size of the work space that the `_u` functions need.

**Inputs:** - `nx`, `nk`: signal and kernel lengths.
- `mode`: `Full`, `Same`, or `Valid`.

**Result:** Returns `2 nx + 2 nk + nout` work samples.

**It fails when:** The mode rules of `output_len` fail.

### convolveU

**Call:** `func convolveU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], mode: Int32 = 0, outStd: inout [Double], work: inout [Double], out: inout [Double]) throws -> Int`; `func convolveU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], mode: Int32 = 0, outStd: inout [Float], work: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** - `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.count, k.count, mode)` (circular: `3 x.count + 2 k.count`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### correlateU

**Call:** `func correlateU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], mode: Int32 = 0, outStd: inout [Double], work: inout [Double], out: inout [Double]) throws -> Int`; `func correlateU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], mode: Int32 = 0, outStd: inout [Float], work: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** - `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.count, k.count, mode)` (circular: `3 x.count + 2 k.count`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### fftconvolveU

**Call:** `func fftconvolveU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], mode: Int32 = 0, outStd: inout [Double], work: inout [Double], scratch: inout [Double], out: inout [Double]) throws -> Int`; `func fftconvolveU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], mode: Int32 = 0, outStd: inout [Float], work: inout [Float], scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** - `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.count, k.count, mode)` (circular: `3 x.count + 2 k.count`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### fftcorrelateU

**Call:** `func fftcorrelateU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], mode: Int32 = 0, outStd: inout [Double], work: inout [Double], scratch: inout [Double], out: inout [Double]) throws -> Int`; `func fftcorrelateU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], mode: Int32 = 0, outStd: inout [Float], work: inout [Float], scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** - `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.count, k.count, mode)` (circular: `3 x.count + 2 k.count`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### oaconvolveU

**Call:** `func oaconvolveU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], mode: Int32 = 0, outStd: inout [Double], work: inout [Double], scratch: inout [Double], out: inout [Double]) throws -> Int`; `func oaconvolveU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], mode: Int32 = 0, outStd: inout [Float], work: inout [Float], scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** - `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.count, k.count, mode)` (circular: `3 x.count + 2 k.count`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### oacorrelateU

**Call:** `func oacorrelateU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], mode: Int32 = 0, outStd: inout [Double], work: inout [Double], scratch: inout [Double], out: inout [Double]) throws -> Int`; `func oacorrelateU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], mode: Int32 = 0, outStd: inout [Float], work: inout [Float], scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** - `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.count, k.count, mode)` (circular: `3 x.count + 2 k.count`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### circularConvolveU

**Call:** `func circularConvolveU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], outStd: inout [Double], work: inout [Double], out: inout [Double]) throws -> Int`; `func circularConvolveU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], outStd: inout [Float], work: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** - `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.count, k.count, mode)` (circular: `3 x.count + 2 k.count`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### circularCorrelateU

**Call:** `func circularCorrelateU(x: [Double], k: [Double], stdDev: [Double], stdDevK: [Double], outStd: inout [Double], work: inout [Double], out: inout [Double]) throws -> Int`; `func circularCorrelateU(x: [Float], k: [Float], stdDev: [Float], stdDevK: [Float], outStd: inout [Float], work: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** - `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.count, k.count, mode)` (circular: `3 x.count + 2 k.count`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### wienerDeconvolveU

**Call:** `func wienerDeconvolveU(y: [Double], k: [Double], snr: Double, stdDev: [Double], outStd: inout [Double], work: inout [Double], scratch: inout [Double], out: inout [Double]) throws -> Int`; `func wienerDeconvolveU(y: [Float], k: [Float], snr: Float, stdDev: [Float], outStd: inout [Float], work: inout [Float], scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** - `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.count` and `2 y.count`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.count)`.

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### wienerDeconvolveNsrU

**Call:** `func wienerDeconvolveNsrU(y: [Double], k: [Double], nsr: [Double], stdDev: [Double], outStd: inout [Double], work: inout [Double], scratch: inout [Double], out: inout [Double]) throws -> Int`; `func wienerDeconvolveNsrU(y: [Float], k: [Float], nsr: [Float], stdDev: [Float], outStd: inout [Float], work: inout [Float], scratch: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** - `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.count` and `2 y.count`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.count)`.

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### tikhonovLcurveU

**Call:** `func tikhonovLcurveU(y: [Double], k: [Double], stdDev: [Double], outStd: inout [Double], work: inout [Double], scratch: inout [Double], out: inout [Double]) throws -> Double`; `func tikhonovLcurveU(y: [Float], k: [Float], stdDev: [Float], outStd: inout [Float], work: inout [Float], scratch: inout [Float], out: inout [Float]) throws -> Float`

**In plain words:** Does the same as `tikhonov_lcurve` and also tells you how uncertain each estimated sample is. Use it when each observation has a known uncertainty.

**Inputs:** - `y`, `k`: as for `tikhonov_lcurve`.
- `std_dev`: uncertainty of each observation in `U`; one value for all or one for each; finite and not negative.
- `out`, `out_std`: space in `U`; at least `y.count` samples each.
- `work`: real work elements; at least `2 * y.count` samples.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.count)`.

**Result:** Writes the same estimate as `tikhonov_lcurve`, with the same bits, and one standard uncertainty for each sample. Returns the strength. Errors of two observations are independent, and the strength is treated as fixed.

**It fails when:** `tikhonov_lcurve` fails, or `std_dev` has a wrong length or a value that is negative or not finite (the error names `std_dev`), or a buffer is too short.

### tikhonovLcurve

**Call:** `func tikhonovLcurve(y: [Double], k: [Double], scratch: inout [Double], out: inout [Double]) throws -> Double`; `func tikhonovLcurve(y: [Float], k: [Float], scratch: inout [Float], out: inout [Float]) throws -> Float`

**In plain words:** Estimates a record before a known filter blurred it, and picks the smoothing strength itself. Use it when you have no good value for the strength.

**Inputs:** - `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.count` elements.
- `out`: space in `U`; at least `y.count` samples.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.count)`.

**Result:** Writes `y.count` estimated samples and returns the chosen strength, with no unit. The strength is at the corner of the L-curve, the point where the curve bends most.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. It also fails when the curve has no corner: a zero signal or kernel, a straight curve, or a bend at the end of the tested range.

### tikhonovGcvU

**Call:** `func tikhonovGcvU(y: [Double], k: [Double], lambda: Double, stdDev: [Double], work: inout [Double], scratch: inout [Double]) throws -> Uncertain<Double>`; `func tikhonovGcvU(y: [Float], k: [Float], lambda: Float, stdDev: [Float], work: inout [Float], scratch: inout [Float]) throws -> Uncertain<Float>`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Inputs:** - `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.count` and `2 y.count`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.count)`.

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### outputLen3d

**Call:** `func outputLen3d(shape: [Int], kShape: [Int], mode: Int32 = 0) throws -> Int`; `func outputLen3dF32(shape: [Int], kShape: [Int], mode: Int32 = 0) throws -> Int`

**In plain words:** Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.

**Inputs:** - `shape`: three signal sizes; `k_shape`: three kernel sizes; `mode`: `Full`, `Same` or `Valid`.

**Result:** Returns the product of the output sizes of the three axes.

**It fails when:** The size rules of `output_len` fail on an axis or the product exceeds `usize`.

### u3WorkLen

**Call:** `func u3WorkLen(shape: [Int], kShape: [Int], mode: Int32 = 0) throws -> Int`; `func u3WorkLenF32(shape: [Int], kShape: [Int], mode: Int32 = 0) throws -> Int`

**In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

**Inputs:** - `shape`: three signal sizes; `k_shape`: three kernel sizes; `mode`: `Full`, `Same` or `Valid`.

**Result:** Returns `2 * nx + 2 * nk + nout` elements, with `nx` and `nk` the sample counts of the signal and the kernel.

**It fails when:** `output_len_3d` fails or the sum exceeds `usize`.

### circularConvolve3d

**Call:** `func circularConvolve3d(x: [Double], shape: [Int], k: [Double], kShape: [Int], out: inout [Double]) throws -> Int`; `func circularConvolve3d(x: [Float], shape: [Int], k: [Float], kShape: [Int], out: inout [Float]) throws -> Int`

**In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

**Inputs:** - `x`: signal samples in row-major order, with the last index fastest; nonempty.
- `shape`: three positive sizes whose product is `x.count`.
- `k`: weights, nonempty; `k_shape`: three positive sizes whose product is `k.count`, none larger than `shape`.
- `out`: space; at least `x.count` samples.

**Result:** Writes and returns `x.count` samples with the shape of `x`.

**It fails when:** A size or product is wrong (the error names `shape` or `k_shape`), the kernel is larger on an axis, or `out` is too short.

### convolve3d

**Call:** `func convolve3d(x: [Double], shape: [Int], k: [Double], kShape: [Int], mode: Int32 = 0, out: inout [Double]) throws -> Int`; `func convolve3d(x: [Float], shape: [Int], k: [Float], kShape: [Int], mode: Int32 = 0, out: inout [Float]) throws -> Int`

**In plain words:** Filters a block of values in three directions. Use it for a volume of measurements.

**Inputs:** - `x`, `shape`, `k`, `k_shape`: as for `circular_convolve_3d`.
- `mode`: `Full`, `Same` or `Valid`, applied on each axis as `convolve_axis` does.
- `out`: space; at least `output_len_3d(shape, k_shape, mode)` samples.

**Result:** Writes and returns the number of output samples in row-major order.

**It fails when:** A size or product is wrong, the mode is `Valid` and the kernel is longer than the signal on an axis (the error names `k`), or `out` is too short.

### convolve3dU

**Call:** `func convolve3dU(x: [Double], shape: [Int], k: [Double], kShape: [Int], stdDev: [Double], stdDevK: [Double], mode: Int32 = 0, outStd: inout [Double], work: inout [Double], out: inout [Double]) throws -> Int`; `func convolve3dU(x: [Float], shape: [Int], k: [Float], kShape: [Int], stdDev: [Float], stdDevK: [Float], mode: Int32 = 0, outStd: inout [Float], work: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when each sample has a known uncertainty.

**Inputs:** - `x`, `shape`, `k`, `k_shape`, `mode`, `out`: as for `convolve_3d`.
- `sd`: `std_dev` for the signal and `std_dev_k` for the kernel; one value for all or one for each sample; finite and not negative.
- `out_std`: space for one uncertainty for each output.
- `work`: real work elements; at least `u3_work_len(shape, k_shape, mode)`.

**Result:** Writes the same values as `convolve_3d`, with the same bits, and the standard uncertainty of each output. Errors of two samples are independent.

**It fails when:** `convolve_3d` fails, a value of `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it), or a buffer is too short.

### upfirdnLen

**Call:** `func upfirdnLen(nx: Int, nh: Int, up: Int, down: Int) throws -> Int`; `func upfirdnLenF32(nx: Int, nh: Int, up: Int, down: Int) throws -> Int`

**In plain words:** Tells you how many samples `upfirdn` writes.

**Inputs:** - `nx`, `nh`: lengths of the signal and of the filter, at least 1.
- `up`, `down`: integer factors, at least 1.

**Result:** Returns the number of output samples.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`.

### resamplePolyLen

**Call:** `func resamplePolyLen(nx: Int, up: Int, down: Int) throws -> Int`; `func resamplePolyLenF32(nx: Int, up: Int, down: Int) throws -> Int`

**In plain words:** Tells you how many samples the polyphase resampler writes.

**Inputs:** - `nx`: signal length, at least 1.
- `up`, `down`: integers, at least 1.

**Result:** Returns the number of output samples.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`.

### kaiserFilterLen

**Call:** `func kaiserFilterLen(up: Int, down: Int, halfWidth: Int) throws -> Int`; `func kaiserFilterLenF32(up: Int, down: Int, halfWidth: Int) throws -> Int`

**In plain words:** Tells you how many taps the designed low-pass filter has.

**Inputs:** - `up`, `down`: integers, at least 1.
- `half_width`: filter half width in samples of the slower rate, at least 1.

**Result:** Returns `2 half_width m + 1`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`. `half_width` is 0.

### upfirdn

**Call:** `func upfirdn(x: [Double], h: [Double], up: Int, down: Int, out: inout [Double]) throws -> Int`; `func upfirdn(x: [Float], h: [Float], up: Int, down: Int, out: inout [Float]) throws -> Int`

**In plain words:** Inserts zeros, filters, and keeps one sample in each group. Use it with a filter of your own.

**Inputs:** - `x`: signal, not empty (any unit).
- `h`: filter taps, not empty.
- `up`, `down`: integers, at least 1.
- `out`: at least `upfirdn_len(..)` elements.

**Result:** Writes `y[n] = sum_i x[i] h[n down - i up]` and returns the length. Valid for `f32` and `f64`; no allocation.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`.

### upfirdnU

**Call:** `func upfirdnU(x: [Double], h: [Double], up: Int, down: Int, stdDev: [Double], out: inout [Double], outStd: inout [Double]) throws -> Int`; `func upfirdnU(x: [Float], h: [Float], up: Int, down: Int, stdDev: [Float], out: inout [Float], outStd: inout [Float]) throws -> Int`

**In plain words:** Does the same as `upfirdn` and also gives the uncertainty of each output.

**Inputs:** - `x`, `h`, `up`, `down`, `out`: as for the function without `_u`.
- `std_dev`: standard uncertainty of each sample of `x`, in the unit of `x`: one value or one for each sample, finite and not negative.
- `out_std`: output slice, at least the result length.

**Result:** Returns the output length; `out_std[n]` is the standard uncertainty of `out[n]`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`. `std_dev` has a wrong length or a value that is negative or not finite (`std_dev`); `out_std` is too short.

### kaiserLowpass

**Call:** `func kaiserLowpass(up: Int, down: Int, halfWidth: Int, beta: Double, h: inout [Double]) throws -> Int`; `func kaiserLowpass(up: Int, down: Int, halfWidth: Int, beta: Float, h: inout [Float]) throws -> Int`

**In plain words:** Designs the low-pass filter that `resample_poly_kaiser` uses.

**Inputs:** - `up`, `down`, `half_width`: as for `kaiser_filter_len`.
- `beta`: window shape, finite, `0` to `100` (no unit).
- `h`: at least `kaiser_filter_len(..)` elements.

**Result:** Writes the taps and returns the length. The centre tap is at `(L - 1) / 2`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`. `beta` is NaN, negative or above 100 (`beta`); `h` is too short.

### resamplePoly

**Call:** `func resamplePoly(x: [Double], up: Int, down: Int, h: [Double], out: inout [Double]) throws -> Int`; `func resamplePoly(x: [Float], up: Int, down: Int, h: [Float], out: inout [Float]) throws -> Int`

**In plain words:** Changes the sample rate by `up / down` with a filter of your own and keeps sample 0 at time 0.

**Inputs:** - `x`: signal, not empty.
- `up`, `down`: integers, at least 1.
- `h`: odd number of taps, pass-band gain `up`, for the reduced ratio.
- `out`: at least `resample_poly_len(..)` elements.

**Result:** Writes `y[n] = sum_i x[i] h[n down + D - i up]` and returns `ceil(nx up / down)`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`. `h` is empty or has an even length.

### resamplePolyU

**Call:** `func resamplePolyU(x: [Double], up: Int, down: Int, h: [Double], stdDev: [Double], out: inout [Double], outStd: inout [Double]) throws -> Int`; `func resamplePolyU(x: [Float], up: Int, down: Int, h: [Float], stdDev: [Float], out: inout [Float], outStd: inout [Float]) throws -> Int`

**In plain words:** Does the same as `resample_poly` and also gives the uncertainty of each output.

**Inputs:** - `x`, `up`, `down`, `h`, `out`: as for the function without `_u`.
- `std_dev`: standard uncertainty of each sample of `x`, in the unit of `x`: one value or one for each sample, finite and not negative.
- `out_std`: output slice, at least the result length.

**Result:** Returns the output length with `out_std`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`. `std_dev` is not valid (`std_dev`); `out_std` is too short.

### resamplePolyKaiser

**Call:** `func resamplePolyKaiser(x: [Double], up: Int, down: Int, halfWidth: Int, beta: Double, out: inout [Double], filter: inout [Double]) throws -> Int`; `func resamplePolyKaiser(x: [Float], up: Int, down: Int, halfWidth: Int, beta: Float, out: inout [Float], filter: inout [Float]) throws -> Int`

**In plain words:** Changes the sample rate by `up / down` with a Kaiser low-pass filter that the library designs. This is the plain call.

**Inputs:** - `x`, `up`, `down`, `out`: as for `resample_poly`.
- `half_width`, `beta`: filter design.
- `filter`: work memory, at least `kaiser_filter_len(..)` elements.

**Result:** Returns `ceil(nx up / down)`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`. `half_width` is 0 or `beta` is outside `0..=100`.

### resampleFourier

**Call:** `func resampleFourier(x: [Double], out: inout [Double]) throws -> Int`; `func resampleFourier(x: [Float], out: inout [Float]) throws -> Int`

**In plain words:** Resamples a periodic signal to a new length.

**Inputs:** - `x`: one period, not empty.
- `out`: the new period, not empty; its length is the new length.

**Result:** Returns `out.count`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`.

### resampleFourierU

**Call:** `func resampleFourierU(x: [Double], stdDev: [Double], out: inout [Double], outStd: inout [Double]) throws -> Int`; `func resampleFourierU(x: [Float], stdDev: [Float], out: inout [Float], outStd: inout [Float]) throws -> Int`

**In plain words:** Does the same as `resample_fourier` and also gives the uncertainty of each output.

**Inputs:** - `x`, `out`: as for the function without `_u`.
- `std_dev`: standard uncertainty of each sample of `x`, in the unit of `x`: one value or one for each sample, finite and not negative.
- `out_std`: output slice, at least the result length.

**Result:** Returns `out.count` with `out_std`.

**It fails when:** An argument is not valid: the error names it (`x`, `h`, `up`, `down`, `out`, ...). A length that does not fit in `usize` gives `NoValue`. `std_dev` is not valid (`std_dev`); `out_std` is too short.

### savgolCoeffsWorkLen

**Call:** `func savgolCoeffsWorkLen(window: Int, degree: Int) throws -> Int`; `func savgolCoeffsWorkLenF32(window: Int, degree: Int) throws -> Int`

**In plain words:** Tells you how many `f64` work values `savgol_coeffs` needs.

**Inputs:** - `window`: odd, at least 1.
- `degree`: less than `window`.

**Result:** Returns the number of `f64` values.

**It fails when:** `window` is even or 0, or `degree` is not less than `window` (the error names it). A length that does not fit in `usize` gives `NoValue`.

### savgolFilterWorkLen

**Call:** `func savgolFilterWorkLen(window: Int, degree: Int) throws -> Int`; `func savgolFilterWorkLenF32(window: Int, degree: Int) throws -> Int`

**In plain words:** Tells you how many `f64` work values `savgol_filter` and `savgol_filter_u` need.

**Inputs:** - `window`: odd, at least 1.
- `degree`: less than `window`.

**Result:** Returns the number of `f64` values.

**It fails when:** `window` is even or 0, or `degree` is not less than `window` (the error names it). A length that does not fit in `usize` gives `NoValue`.

### gaussianKernelLen

**Call:** `func gaussianKernelLen(sigma: Double, truncate: Double) throws -> Int`; `func gaussianKernelLen(sigma: Float, truncate: Float) throws -> Int`

**In plain words:** Tells you how many taps a Gaussian kernel has.

**Inputs:** - `sigma`: standard deviation in samples, finite and positive.
- `truncate`: radius in standard deviations, finite and positive.

**Result:** Returns the number of taps.

**It fails when:** `sigma` or `truncate` is not valid (the error names it). A length above 10 million gives `NoValue`.

### savgolCoeffs

**Call:** `func savgolCoeffs(window: Int, degree: Int, deriv: Int, delta: Double, coeffs: inout [Double], work: inout [Double]) throws -> Int`; `func savgolCoeffs(window: Int, degree: Int, deriv: Int, delta: Float, coeffs: inout [Float], work: inout [Double]) throws -> Int`

**In plain words:** Gives the weights of a Savitzky-Golay window, for smoothing or for a derivative.

**Inputs:** - `window`: odd, at least 1 (samples).
- `degree`: polynomial degree, less than `window`.
- `deriv`: derivative order, at most `degree`.
- `delta`: distance between samples, finite and positive; the weights then give the derivative per unit.
- `coeffs`: output, at least `window` long.
- `work`: at least `savgol_coeffs_work_len(window, degree)` values.

**Result:** Returns `window`.

**It fails when:** An argument is not valid: the error names it (`window`, `degree`, `deriv`, `delta`, `coeffs`, `work`).

### savgolFilter

**Call:** `func savgolFilter(x: [Double], window: Int, degree: Int, deriv: Int, delta: Double, edge: Int32, cval: Double, out: inout [Double], work: inout [Double]) throws -> Int`; `func savgolFilter(x: [Float], window: Int, degree: Int, deriv: Int, delta: Float, edge: Int32, cval: Float, out: inout [Float], work: inout [Double]) throws -> Int`

**In plain words:** Smooths a signal, or takes its derivative, and keeps the height and width of peaks.

**Inputs:** - `x`: samples, not empty.
- `spec`: `SavgolSpec { window, degree, deriv, delta }` (see `savgol_coeffs`).
- `edge`: `Reflect`, `Nearest`, `Constant`, `Periodic` or `Polynomial` (needs `x.count >= window`).
- `cval`: the value for `Constant`.
- `out`: at least `x.count` long.
- `work`: at least `savgol_filter_work_len(window, degree)` `f64` values.

**Result:** Returns `x.count`. The unit is the unit of `x` per unit of the axis to the power `deriv`.

**It fails when:** An argument is not valid: the error names it (`window`, `degree`, `deriv`, `delta`, `x`, `out`, `work`).

### savgolFilterU

**Call:** `func savgolFilterU(x: [Double], window: Int, degree: Int, deriv: Int, delta: Double, edge: Int32, cval: Double, stdDev: [Double], out: inout [Double], outStd: inout [Double], work: inout [Double]) throws -> Int`; `func savgolFilterU(x: [Float], window: Int, degree: Int, deriv: Int, delta: Float, edge: Int32, cval: Float, stdDev: [Float], out: inout [Float], outStd: inout [Float], work: inout [Double]) throws -> Int`

**In plain words:** Does the same as `savgol_filter` and also gives the uncertainty of each output.

**Inputs:** - `x`, `spec`, `edge`, `cval`, `out`, `work`: as for the function without `_u`.
- `std_dev`: standard uncertainty of each sample, in the unit of `x`: one value or one for each sample, finite and not negative.
- `out_std`: output, at least `x.count` long.

**Result:** Returns `x.count` with `out_std`.

**It fails when:** An input of the plain function is not valid, or `std_dev` or `out_std` is not valid (the error names it).

### gaussianKernel

**Call:** `func gaussianKernel(sigma: Double, order: Int, truncate: Double, kernel: inout [Double]) throws -> Int`; `func gaussianKernel(sigma: Float, order: Int, truncate: Float, kernel: inout [Float]) throws -> Int`

**In plain words:** Gives the sampled Gaussian kernel or its first or second derivative.

**Inputs:** - `sigma`: standard deviation in samples; `truncate`: radius in standard deviations.
- `order`: 0, 1 or 2.
- `kernel`: at least `gaussian_kernel_len(sigma, truncate)` long.

**Result:** Returns the number of taps.

**It fails when:** An argument is not valid: the error names it (`sigma`, `truncate`, `order`, `kernel`).

### gaussianFilter1d

**Call:** `func gaussianFilter1d(x: [Double], sigma: Double, order: Int, truncate: Double, edge: Int32, cval: Double, kernel: inout [Double], out: inout [Double]) throws -> Int`; `func gaussianFilter1d(x: [Float], sigma: Float, order: Int, truncate: Float, edge: Int32, cval: Float, kernel: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Blurs a signal with a Gaussian, or takes its smoothed derivative.

**Inputs:** - `x`: samples, not empty.
- `sigma`, `order`, `truncate`: as for `gaussian_kernel`.
- `edge`, `cval`: `Reflect`, `Nearest`, `Constant` (with `cval`) or `Periodic`; `Polynomial` is not allowed.
- `kernel`: work memory, at least `gaussian_kernel_len(sigma, truncate)` long.
- `out`: at least `x.count` long.

**Result:** Returns `x.count`.

**It fails when:** An argument is not valid: the error names it (`x`, `sigma`, `order`, `truncate`, `edge`, `kernel`, `out`).

### gaussianFilter1dU

**Call:** `func gaussianFilter1dU(x: [Double], sigma: Double, order: Int, truncate: Double, edge: Int32, cval: Double, stdDev: [Double], kernel: inout [Double], out: inout [Double], outStd: inout [Double]) throws -> Int`; `func gaussianFilter1dU(x: [Float], sigma: Float, order: Int, truncate: Float, edge: Int32, cval: Float, stdDev: [Float], kernel: inout [Float], out: inout [Float], outStd: inout [Float]) throws -> Int`

**In plain words:** Does the same as `gaussian_filter_1d` and also gives the uncertainty of each output.

**Inputs:** - `x`, `edge`, `cval`, `kernel`, `out`: as for the function without `_u`.
- `spec`: `GaussianSpec { sigma: [s], order: [o], truncate }`.
- `std_dev`: standard uncertainty of each sample, in the unit of `x`: one value or one for each sample, finite and not negative.
- `out_std`: output, at least `x.count` long.

**Result:** Returns `x.count` with `out_std`.

**It fails when:** An input of the plain function is not valid, or `std_dev` or `out_std` is not valid (the error names it).

### gaussianFilter2d

**Call:** `func gaussianFilter2d(x: [Double], shape: [Int], sigma: [Double], order: [Int], truncate: Double, edge: Int32, cval: Double, kernel: inout [Double], work: inout [Double], out: inout [Double]) throws -> Int`; `func gaussianFilter2d(x: [Float], shape: [Int], sigma: [Float], order: [Int], truncate: Float, edge: Int32, cval: Float, kernel: inout [Float], work: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Blurs an image with a Gaussian, or takes a smoothed derivative along one axis.

**Inputs:** - `x`: row-major image, at least `rows cols` samples; `shape`: `[rows, cols]`, each at least 1.
- `spec`: `GaussianSpec { sigma: [s0, s1], order: [o0, o1], truncate }`.
- `edge`, `cval`: as for `gaussian_filter_1d`; with `Constant` use `cval = 0` when the result must equal the direct 2-D sum.
- `kernel`: at least the larger `gaussian_kernel_len` of the axes.
- `work`, `out`: at least `rows cols` long.

**Result:** Returns `rows cols`.

**It fails when:** An argument is not valid: the error names it (`shape`, `x`, `sigma`, `order`, `truncate`, `edge`, `kernel`, `work`, `out`).

### gaussianFilter3d

**Call:** `func gaussianFilter3d(x: [Double], shape: [Int], sigma: [Double], order: [Int], truncate: Double, edge: Int32, cval: Double, kernel: inout [Double], work: inout [Double], out: inout [Double]) throws -> Int`; `func gaussianFilter3d(x: [Float], shape: [Int], sigma: [Float], order: [Int], truncate: Float, edge: Int32, cval: Float, kernel: inout [Float], work: inout [Float], out: inout [Float]) throws -> Int`

**In plain words:** Blurs a volume with a Gaussian, or takes a smoothed derivative along one axis.

**Inputs:** - `x`: row-major volume, element `(p, r, c)` at `(p rows + r) cols + c`; `shape`: `[planes, rows, cols]`, each at least 1.
- `spec`: `GaussianSpec { sigma: [s0, s1, s2], order: [o0, o1, o2], truncate }`.
- `edge`, `cval`, `kernel`: as for `gaussian_filter_2d`.
- `work`, `out`: at least `planes rows cols` long.

**Result:** Returns `planes rows cols`.

**It fails when:** An argument is not valid: the error names it (`shape`, `x`, `sigma`, `order`, `truncate`, `edge`, `kernel`, `work`, `out`).

### baselineAslsWorkLen

**Call:** `func baselineAslsWorkLen(n: Int) throws -> Int`; `func baselineAslsWorkLenF32(n: Int) throws -> Int`

**In plain words:** Tells you how many `f64` work values `baseline_asls` needs.

**Inputs:** - `n`: number of points.

**Result:** Returns the number of `f64` values.

**It fails when:** `6 n` does not fit in `usize` (`NoValue`).

### baselineTwoRanges

**Call:** `func baselineTwoRanges(x: [Double], y: [Double], left: [Double], right: [Double], baseline: inout [Double], corrected: inout [Double]) throws -> Int`; `func baselineTwoRanges(x: [Float], y: [Float], left: [Float], right: [Float], baseline: inout [Float], corrected: inout [Float]) throws -> Int`

**In plain words:** Draws the best straight line through two stretches of the curve that hold no peak, and subtracts it.

**Inputs:** - `x`, `y`: axis and curve, same length, not empty, finite.
- `left`, `right`: `[low, high]` ranges of `x`, ends included, `low <= high`. Together they need at least 2 points with two different `x`.
- `baseline`, `corrected`: outputs, at least `x.count` long.

**Result:** Returns `x.count`. The unit of both outputs is the unit of `y`.

**It fails when:** An argument is not valid: the error names it (`x`, `y`, `left`, `right`, `baseline`, `corrected`).

### baselinePolynomial

**Call:** `func baselinePolynomial(x: [Double], y: [Double], degree: Int, clips: Int, baseline: inout [Double], corrected: inout [Double]) throws -> Int`; `func baselinePolynomial(x: [Float], y: [Float], degree: Int, clips: Int, baseline: inout [Float], corrected: inout [Float]) throws -> Int`

**In plain words:** Fits a low-degree polynomial under the curve, ignoring points that stick up into peaks, and subtracts it.

**Inputs:** - `x`, `y`: axis and curve, same length, not empty, finite.
- `degree`: 0 to 8 and less than `x.count`.
- `clips`: number of clip rounds, 0 for a plain fit.
- `baseline`, `corrected`: outputs, at least `x.count` long.

**Result:** Returns `x.count`. The unit of both outputs is the unit of `y`.

**It fails when:** An argument is not valid (`x`, `y`, `degree`, `baseline`, `corrected`), or the fit has no value (`NoValue`).

### baselineAsls

**Call:** `func baselineAsls(y: [Double], lambda: Double, p: Double, maxIter: Int, tol: Double, baseline: inout [Double], corrected: inout [Double], work: inout [Double]) throws -> Int`; `func baselineAsls(y: [Float], lambda: Float, p: Float, maxIter: Int, tol: Float, baseline: inout [Float], corrected: inout [Float], work: inout [Double]) throws -> Int`

**In plain words:** Finds a smooth baseline that stays under the peaks, and subtracts it.

**Inputs:** - `y`: curve, at least 3 points, finite.
- `lambda`: smoothness, positive; larger gives a straighter baseline.
- `p`: asymmetry, between 0 and 1 (not included); small values let peaks pull the baseline less.
- `max_iter`: most solves, at least 1.
- `tol`: stop when the largest change of the baseline is at most `tol` times the largest `|y|`; not negative.
- `baseline`, `corrected`: outputs, at least `y.count` long.
- `work`: at least `baseline_asls_work_len(y.count)` `f64` values.

**Result:** Returns the number of solves done. The unit of both outputs is the unit of `y`.

**It fails when:** An argument is not valid (`y`, `lambda`, `p`, `max_iter`, `tol`, `baseline`, `corrected`, `work`). If the loop does not converge in `max_iter` solves, or the matrix is not positive definite, the call gives `NoValue`; after a missing convergence the last iterate is still in the outputs.

### baselineBlank

**Call:** `func baselineBlank(y: [Double], blank: [Double], scale: Double, baseline: inout [Double], corrected: inout [Double]) throws -> Int`; `func baselineBlank(y: [Float], blank: [Float], scale: Float, baseline: inout [Float], corrected: inout [Float]) throws -> Int`

**In plain words:** Subtracts a curve measured without the sample, times a scale factor.

**Inputs:** - `y`, `blank`: curves of the same length, not empty, finite, same unit.
- `scale`: finite, no unit (for example the ratio of the measuring times).
- `baseline`, `corrected`: outputs, at least `y.count` long.

**Result:** Returns `y.count`.

**It fails when:** An argument is not valid (`y`, `blank`, `scale`, `baseline`, `corrected`).

### baselineBlankU

**Call:** `func baselineBlankU(y: [Double], blank: [Double], scale: Double, stdY: [Double], stdBlank: [Double], baseline: inout [Double], corrected: inout [Double], outStd: inout [Double]) throws -> Int`; `func baselineBlankU(y: [Float], blank: [Float], scale: Float, stdY: [Float], stdBlank: [Float], baseline: inout [Float], corrected: inout [Float], outStd: inout [Float]) throws -> Int`

**In plain words:** Does the same as `baseline_blank` and also gives the uncertainty of each corrected value.

**Inputs:** - `y`, `blank`, `scale`, `baseline`, `corrected`: as for the function without `_u`.
- `std_y`, `std_blank`: standard uncertainties in the unit of `y`: one value or one for each sample, finite and not negative.
- `out_std`: output, at least `y.count` long.

**Result:** Returns `y.count` with `out_std`.

**It fails when:** An input of the plain function is not valid, or `std_y`, `std_blank` or `out_std` is not valid (the error names it).

### findPeaksWorkLen

**Call:** `func findPeaksWorkLen(n: Int) throws -> Int`; `func findPeaksWorkLenF32(n: Int) throws -> Int`

**In plain words:** Tells you how many `usize` work values `find_peaks` needs.

**Inputs:** - `n`: number of samples.

**Result:** Returns `2 n`.

**It fails when:** `2 n` does not fit in `usize` (`NoValue`).

### findPeaks

**Call:** `func findPeaks(x: [Double], y: [Double], limits: [Double], peaks: inout [Peak], work: inout [Int]) throws -> Int`; `func findPeaks(x: [Float], y: [Float], limits: [Float], peaks: inout [PeakF32], work: inout [Int]) throws -> Int`

**In plain words:** Finds the peaks of a curve and measures position, height, prominence, bases and width.

**Inputs:** - `x`, `y`: axis (strictly increasing) and curve, same length, not empty, finite. A curve with NaN is an error.
- `limits`: smallest height (any finite value), smallest prominence, distance and width (finite, not negative), and the width fraction in `(0, 1]`.
- `peaks`: output, at least as long as the number of peaks found.
- `work`: at least `find_peaks_work_len(x.count)` values.

**Result:** Returns the number of peaks, written in the order of the index. A flat curve gives 0. The `x` unit is the unit of the axis and the `y` unit the unit of the curve.

**It fails when:** An argument is not valid: the error names it (`x`, `y`, `min_height`, `min_prominence`, `min_distance`, `min_width`, `width_fraction`, `work`, `peaks`). Nothing is written then.

### peakArea

**Call:** `func peakArea(x: [Double], y: [Double], lo: Double, hi: Double) throws -> Double`; `func peakArea(x: [Float], y: [Float], lo: Float, hi: Float) throws -> Float`

**In plain words:** Gives the area under the curve between two axis values.

**Inputs:** - `x`, `y`: axis and curve as for `find_peaks`.
- `lo`, `hi`: limits, finite, `x[0] <= lo < hi <= last x`.

**Result:** Returns the area.

**It fails when:** An argument is not valid (`x`, `y`, `lo`, `hi`).

### peakAreaBaseline

**Call:** `func peakAreaBaseline(x: [Double], y: [Double], lo: Double, hi: Double) throws -> Double`; `func peakAreaBaseline(x: [Float], y: [Float], lo: Float, hi: Float) throws -> Float`

**In plain words:** Gives the area of a peak above the straight line between its two limits.

**Inputs:** - `x`, `y`, `lo`, `hi`: as for `peak_area`.

**Result:** Returns the area above the line.

**It fails when:** As for `peak_area`.

### peakAreaU

**Call:** `func peakAreaU(x: [Double], y: [Double], stdY: [Double], lo: Double, hi: Double) throws -> Uncertain<Double>`; `func peakAreaU(x: [Float], y: [Float], stdY: [Float], lo: Float, hi: Float) throws -> Uncertain<Float>`

**In plain words:** Does the same as `peak_area` and also gives the uncertainty of the area.

**Inputs:** - `x`, `y`, `lo`, `hi`: as for `peak_area`.
- `std_y`: standard uncertainties in the unit of `y`: one value or one for each sample, finite and not negative.

**Result:** Returns `(area, std)`.

**It fails when:** An input of `peak_area` is not valid, or `std_y` is (the error names it).

### peakAreaBaselineU

**Call:** `func peakAreaBaselineU(x: [Double], y: [Double], stdY: [Double], lo: Double, hi: Double) throws -> Uncertain<Double>`; `func peakAreaBaselineU(x: [Float], y: [Float], stdY: [Float], lo: Float, hi: Float) throws -> Uncertain<Float>`

**In plain words:** Does the same as `peak_area_baseline` and also gives the uncertainty of the area.

**Inputs:** - `x`, `y`, `lo`, `hi`, `std_y`: as for `peak_area_u`.

**Result:** Returns `(area, std)`.

**It fails when:** As for `peak_area_u`.

### peakResolution

**Call:** `func peakResolution(a: Peak, b: Peak) throws -> Double`; `func peakResolution(a: PeakF32, b: PeakF32) throws -> Float`

**In plain words:** Tells how well two neighbour peaks are separated.

**Inputs:** - `a`, `b`: peaks with a finite position and a width above 0.

**Result:** Returns `R`, without unit.

**It fails when:** `a` or `b` has no valid width or position.

### peakResolutionU

**Call:** `func peakResolutionU(a: Peak, b: Peak, stdPosition: [Double], stdWidth: [Double]) throws -> Uncertain<Double>`; `func peakResolutionU(a: PeakF32, b: PeakF32, stdPosition: [Float], stdWidth: [Float]) throws -> Uncertain<Float>`

**In plain words:** Does the same as `peak_resolution` and also gives the uncertainty of `R`.

**Inputs:** - `a`, `b`: as for `peak_resolution`.
- `std_position`, `std_width`: standard uncertainties of the two positions and of the two widths, finite and not negative.

**Result:** Returns `(R, std)`.

**It fails when:** An input of `peak_resolution` is not valid, or `std_position` or `std_width` is.

### noiseStd

**Call:** `func noiseStd(y: [Double]) throws -> Double`; `func noiseStd(y: [Float]) throws -> Float`

**In plain words:** Measures the noise of a stretch of the curve that holds no peak.

**Inputs:** - `y`: at least 2 finite samples.

**Result:** Returns the standard deviation.

**It fails when:** `y` has fewer than 2 samples or is not finite.

### peakSnr

**Call:** `func peakSnr(peak: Peak, noise: Double) throws -> Double`; `func peakSnr(peak: PeakF32, noise: Float) throws -> Float`

**In plain words:** Gives the signal-to-noise ratio of a peak.

**Inputs:** - `peak`: a found peak.
- `noise`: standard deviation in the unit of `y`, finite and above 0.

**Result:** Returns the ratio.

**It fails when:** `noise` is not valid.

### peakSnrU

**Call:** `func peakSnrU(peak: Peak, noise: Double, stdProminence: Double, stdNoise: Double) throws -> Uncertain<Double>`; `func peakSnrU(peak: PeakF32, noise: Float, stdProminence: Float, stdNoise: Float) throws -> Uncertain<Float>`

**In plain words:** Does the same as `peak_snr` and also gives the uncertainty of the ratio.

**Inputs:** - `peak`, `noise`: as for `peak_snr`.
- `std_prominence`, `std_noise`: standard uncertainties, finite and not negative.

**Result:** Returns `(S/N, std)`.

**It fails when:** An input of `peak_snr` is not valid, or `std_prominence` or `std_noise` is.

### exactScratchLen

**Call:** `func exactScratchLen(nx: Int, nk: Int) throws -> Int`

**In plain words:** Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.

**Inputs:** - `nx`: signal length in samples; at least 1.
- `nk`: kernel length in samples; at least 1.

**Result:** Returns 0 when direct sums are used, else `2 * L + 5 * (nx + nk - 1)` elements, where `L` is the smallest power of two at least `nx + nk - 1`.

**It fails when:** Either length is zero, a length exceeds `usize`, or the transform is longer than 2^23.

### convolveExact

**Call:** `func convolveExact(x: [Int64], k: [Int64], scratch: inout [UInt64], outLo: inout [UInt64], outHi: inout [Int64]) throws -> Int`

**In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

**Inputs:** - `x`: `i64` signal values; nonempty.
- `k`: `i64` weights; nonempty.
- `out`: `i128` space; at least `x.count + k.count - 1` elements.
- `scratch`: `u64` work elements; at least `exact_scratch_len(x.count, k.count)`.

**Result:** Writes and returns `x.count + k.count - 1` exact sums as `i128`.

**It fails when:** An input is empty, a buffer is too short, or the result could pass the `i128` range (the bound is the shorter length times the largest absolute value of each input). It fails before any work. A transform longer than 2^23 also fails.

### errorKind

**Call:** `errorKind(_ code: Int32) -> ConvErrorKind`

**In plain words:** Turns a native error code into its kind.

**Inputs:**

- `code`: the native error code, from 0 to 5.

**Result:** Returns the kind of the error.

### errorKindName

**Call:** `errorKindName() -> String`

**In plain words:** Gives the name of a native error code.

**Inputs:**

- `code`: the native error code, from 0 to 5.

**Result:** Returns the name as text.

### version

**Call:** `version() -> String`

**In plain words:** Tells the version of the native library.

**Inputs:**

- No input.

**Result:** Returns the version as text, for example `0.1.2`.

Not in this language: OverlapSave::new, OverlapSave::process, OverlapSave::flush, DirectFir::new, DirectFir::process, DirectFir::flush, Complex::new, Complex::conj, Complex::scale, Complex::norm_sqr, Complex::abs, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::sqrt, Float::hypot, Float::is_finite, Sample::conj, Sample::to_complex, Sample::from_complex, Sample::scale, Sample::modulus, Sample::is_finite
<!-- functions:end -->

## Release notes

No release yet. The package builds from the source folder.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
