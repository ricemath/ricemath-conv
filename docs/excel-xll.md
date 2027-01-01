# Excel XLL

The XLL adds native `CONV` functions to Excel.

| Function | Arguments | C function |
|---|---|---|
| `CONV.VERSION` | None; `=CONV.VERSION()` returns the linked library version as text. | `rm_conv_version` |

## Install

The XLL supports **64-bit Excel for Windows desktop only**. It is not published.
The add-in is not signed and is never code-signed.

To build the XLL, see [Build](#build).

### Install and unblock

Do these steps by hand on your Windows computer, after reviewing the build and source:

1. Copy `ricemath_conv.xll` into a trusted folder that you control.
2. If the file was downloaded, right-click it, choose **Properties**, tick
   **Unblock**, then select **Apply** and **OK**. If Unblock is absent, Windows may
   not have marked this copy as downloaded. Do this before adding the file to Excel.
3. In 64-bit Excel for Windows, select **File > Options > Add-ins**. At **Manage**,
   choose **Excel Add-ins**, select **Go**, then **Browse**. Select the copied XLL
   and enable it in the list.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. The XLL is never
   signed; there is no certificate to install or signing step to perform.
   Follow your organization's add-in policy; Unblock does not override that policy.
5. Load only one of the XLL and Office.js routes, since both register `CONV` names.

## Which route

Use the Office.js add-in where it exists for Excel on the web, Mac and Windows.
Use this XLL for Windows desktop without a web server. The native route is intended
to be faster on large sheets; this repository does not provide a measured speedup.
Both routes use the same names, `CONV.<ID>`. Load only one route at a time.
See the [Excel user guide](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) for each function, worksheet formulas, and the Office add-in install steps.

## Functions

All samples are real double-precision numbers. `x`, `y` and `k` are numeric ranges;
range cells are flattened in row order. Results are horizontal arrays, except the
length helpers, cost, method choice and GCV score, which return scalars. Allocate
space for spilled results in Excel. The wrapper owns its output and work buffers;
worksheet formulas do not take the C output, scratch or detail pointers.

Lengths (`nx`, `nk`, `ny`, `block` and entries of `lens` or `shape`) are counts in
samples, not seconds. `rows` and `k_rows` count matrix rows; columns follow from
the flattened lengths. `axis` is a zero-based axis index (0 or 1 for the 2-D wrapper).
Sample amplitudes have the units of the supplied data; there is no sample-interval
factor. Ratios, flags, mode/method codes, iteration counts and costs are unitless.

Enums: `mode` = 0 full, 1 same, 2 valid; `method` = 0 direct, 1 FFT, 2 overlap-add.
`complex` and `finite` are flags: 0 false, 1 true. The cost helpers can model complex
samples even though the worksheet sample functions take real ranges. `snr` is a
positive signal-to-noise power ratio; `nsr` is a nonnegative noise-to-signal power
ratio range, one entry per frequency bin. `lambda` is nonnegative regularization;
`iterations` is a positive integer. The C column names the f64 entry point in the
[C library](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md), whose buffers are supplied by the XLL.

| Excel name | Arguments, in order (units as above) | C function |
|---|---|---|
| `CONV.OUTPUT_LEN` | nx, nk, mode; returns samples | `rm_conv_output_len` |
| `CONV.FFT_LEN` | nx, nk; returns samples | `rm_conv_fft_len` |
| `CONV.FFT_SCRATCH_LEN` | nx, nk; returns complex-value count | `rm_conv_fft_scratch_len` |
| `CONV.OA_BLOCK_LEN` | nx, nk; returns FFT length in samples | `rm_conv_oa_block_len` |
| `CONV.OA_SCRATCH_LEN` | nx, nk; returns complex-value count | `rm_conv_oa_scratch_len` |
| `CONV.STREAM_SCRATCH_LEN` | nk, block; returns complex-value count | `rm_conv_stream_scratch_len` |
| `CONV.WIENER_SCRATCH_LEN` | ny; returns complex-value count | `rm_conv_wiener_scratch_len` |
| `CONV.CIRCULAR_CONVOLVE` | x, k | `rm_conv_circular_convolve` |
| `CONV.CIRCULAR_CORRELATE` | x, k | `rm_conv_circular_correlate` |
| `CONV.CIRCULAR_CONVOLVE_2D` | x, rows, k, k_rows | `rm_conv_circular_convolve_2d` |
| `CONV.CIRCULAR_CORRELATE_2D` | x, rows, k, k_rows | `rm_conv_circular_correlate_2d` |
| `CONV.CONVOLVE` | x, k, mode | `rm_conv_convolve` |
| `CONV.CORRELATE` | x, k, mode | `rm_conv_correlate` |
| `CONV.FFTCONVOLVE` | x, k, mode | `rm_conv_fftconvolve` |
| `CONV.FFTCORRELATE` | x, k, mode | `rm_conv_fftcorrelate` |
| `CONV.OACONVOLVE` | x, k, mode | `rm_conv_oaconvolve` |
| `CONV.OACORRELATE` | x, k, mode | `rm_conv_oacorrelate` |
| `CONV.CONVOLVE_AUTO` | x, k, mode | `rm_conv_convolve_auto` |
| `CONV.CORRELATE_AUTO` | x, k, mode | `rm_conv_correlate_auto` |
| `CONV.METHOD_COST` | method, nx, nk, complex; returns operation cost | `rm_conv_method_cost` |
| `CONV.CHOOSE_METHOD` | nx, nk, complex, finite; returns method code | `rm_conv_choose_method` |
| `CONV.CONVOLVE_BATCH` | x, lens, k, mode | `rm_conv_convolve_batch` |
| `CONV.CORRELATE_BATCH` | x, lens, k, mode | `rm_conv_correlate_batch` |
| `CONV.CONVOLVE_AXIS` | x, shape, axis, k, mode | `rm_conv_convolve_axis` |
| `CONV.CORRELATE_AXIS` | x, shape, axis, k, mode | `rm_conv_correlate_axis` |
| `CONV.OVERLAP_SAVE` | x, k, block | `rm_conv_overlap_save` |
| `CONV.DIRECT_FIR` | x, k | `rm_conv_direct_fir` |
| `CONV.WIENER_DECONVOLVE` | y, k, snr | `rm_conv_wiener_deconvolve` |
| `CONV.WIENER_DECONVOLVE_NSR` | y, k, nsr | `rm_conv_wiener_deconvolve_nsr` |
| `CONV.TIKHONOV_GCV` | y, k, lambda; returns GCV score | `rm_conv_tikhonov_gcv` |
| `CONV.RICHARDSON_LUCY` | y, k, iterations | `rm_conv_richardson_lucy` |

For linear functions, full returns `nx + nk - 1` samples, same returns `nx`,
and valid requires `nk <= nx`. Circular functions return the signal length.
Batch functions concatenate the outputs for the lengths in `lens`. Axis functions
take a two-entry `shape` and apply the kernel along the chosen axis. Streaming and
FIR calls start with zero history and return the full output, including the tail;
they do not keep state between worksheet calls.

## Resampling and smoothing

These functions take and give doubles only. Excel cells hold doubles, so the `_f32` forms of the C library have no UDF.

Not in this language: gaussian_kernel_len_ratio, gaussian_kernel_len_i64

The ratio and integer forms of this language come with its own task. Use
`CONV.GAUSSIAN_KERNEL_LEN` with double values for now.

Whole-number arguments (`up`, `down`, `half_width`, `window`, `degree`, `deriv`, `order`, `nout`, `edge`) must be whole numbers; samples keep your units; `sigma` is in samples; `delta` is the sample spacing.
Range arguments are flattened in row order. A result is one row of values; the `_u` forms add a second row of standard uncertainties. Length helpers return one number.
Bad input (for example `up` or `down` is 0, a length is 0, `sigma` is negative, or a range holds text) returns `#NUM!`; a length that cannot be represented returns `#NUM!` too.

| Function | Arguments | Result |
|---|---|---|
| `CONV.UPFIRDN_LEN` | nx, nh, up, down (whole numbers) | Scalar: the number of samples `upfirdn` writes. |
| `CONV.UPFIRDN` | x, h, up, down | One row: the full up-sample, filter and down-sample result; the filter delay stays. |
| `CONV.UPFIRDN_U` | x, h, up, down, std_dev | Two rows: values, then standard uncertainties (sample units, independent errors). |
| `CONV.RESAMPLE_POLY_LEN` | nx, up, down | Scalar: the number of samples `resample_poly` writes. |
| `CONV.KAISER_FILTER_LEN` | up, down, half_width | Scalar: the length of the Kaiser filter. |
| `CONV.KAISER_LOWPASS` | up, down, half_width, beta | One row: the Kaiser low-pass taps (`beta` has no unit, 0 to 100). |
| `CONV.RESAMPLE_POLY` | x, up, down, h | One row: the signal resampled by `up / down` with your filter `h`; sample 0 stays at time 0. |
| `CONV.RESAMPLE_POLY_U` | x, up, down, h, std_dev | Two rows: values, then standard uncertainties. |
| `CONV.RESAMPLE_POLY_KAISER` | x, up, down, half_width, beta | One row: the resampled values. The designed filter is not returned; call `CONV.KAISER_LOWPASS` for it (a range cannot hold two lengths). |
| `CONV.RESAMPLE_FOURIER` | x, nout | One row of `nout` samples of a periodic signal resampled by the Fourier method. |
| `CONV.RESAMPLE_FOURIER_U` | x, nout, std_dev | Two rows: values, then standard uncertainties. |
| `CONV.SAVGOL_COEFFS_WORK_LEN` | window, degree | Scalar: the work length of `savgol_coeffs` in double words (the UDF allocates it). |
| `CONV.SAVGOL_FILTER_WORK_LEN` | window, degree | Scalar: the work length of `savgol_filter` in double words (the UDF allocates it). |
| `CONV.SAVGOL_COEFFS` | window, degree, deriv, delta | One row: the Savitzky-Golay weights; `delta` is the sample spacing. |
| `CONV.SAVGOL_FILTER` | x, window, degree, deriv, delta, edge, cval | One row: the smoothed or differentiated signal. `edge` 0 reflect, 1 nearest, 2 constant, 3 periodic, 4 polynomial; `cval` is the constant edge value. |
| `CONV.SAVGOL_FILTER_U` | x, window, degree, deriv, delta, edge, cval, std_dev | Two rows: values, then standard uncertainties. |
| `CONV.GAUSSIAN_KERNEL_LEN` | sigma, truncate | Scalar: the kernel length for `sigma` (samples) and `truncate` (widths of sigma). |
| `CONV.GAUSSIAN_KERNEL` | sigma, order, truncate | One row: the Gaussian kernel or its derivative of the given `order`. |
| `CONV.GAUSSIAN_FILTER_1D` | x, sigma, order, truncate, edge, cval | One row: the Gaussian-filtered signal. `edge` 0 reflect, 1 nearest, 2 constant, 3 periodic. |
| `CONV.GAUSSIAN_FILTER_1D_U` | x, sigma, order, truncate, edge, cval, std_dev | Two rows: values, then standard uncertainties. |
| `CONV.GAUSSIAN_FILTER_2D` | x, shape, sigma, order, truncate, edge, cval | One row: the row-major grid, filtered along both axes. `shape`, `sigma` and `order` have two entries. |
| `CONV.GAUSSIAN_FILTER_3D` | x, shape, sigma, order, truncate, edge, cval | One row: the row-major grid, filtered along three axes. `shape`, `sigma` and `order` have three entries. |


## Errors

Invalid input and lengths that cannot be represented return `#NUM!`, including a
fractional count, an invalid mode, or a valid-mode kernel longer than the signal.
Non-numeric range cells also produce `#NUM!`. Other C failures (such as an internal
panic or unexpected error kind) return `#VALUE!`. The worksheet does not expose the
C error-detail struct. IEEE non-finite arithmetic results can still occur; the
underlying core rules are described in the C API and Rust function documentation.

## Standard uncertainties, volumes and exact integers

The following functions extend the C library interface. Ranges contain real samples;
`std_dev` and `std_dev_k` contain one standard uncertainty for all samples or one per sample,
in the corresponding input unit. Each value must be finite and nonnegative.
Sample errors are independent. Each `_U` result spills two rows: values first, then
standard uncertainties in the same output unit. The value row has the same bits as the
base function. Linear propagation is exact; GCV uses a first derivative approximation.
For deconvolution, the kernel and regularisation are fixed and the result does not include
regularisation bias. L-curve calls append a row holding the selected lambda.
Shapes are three positive integer dimensions; volumes are flattened in row-major order.
Modes are 0 full, 1 same and 2 valid. Length results are counts without a physical unit.
Convolution outputs have signal units times kernel units. Recovered samples have signal
units divided by kernel units; lambda has squared kernel units.

| Function | Inputs | Result |
|---|---|---|
| `CONV.U_WORK_LEN` | `nx, nk, mode` | Buffer length in samples; exact_scratch_len counts uint64 words. |
| `CONV.EXACT_SCRATCH_LEN` | `nx, nk` | Buffer length in samples; exact_scratch_len counts uint64 words. |
| `CONV.CONVOLVE_U` | `x, k, std_dev, std_dev_k, mode` | Sample values and standard uncertainties. |
| `CONV.CORRELATE_U` | `x, k, std_dev, std_dev_k, mode` | Sample values and standard uncertainties. |
| `CONV.FFTCONVOLVE_U` | `x, k, std_dev, std_dev_k, mode` | Sample values and standard uncertainties. |
| `CONV.FFTCORRELATE_U` | `x, k, std_dev, std_dev_k, mode` | Sample values and standard uncertainties. |
| `CONV.OACONVOLVE_U` | `x, k, std_dev, std_dev_k, mode` | Sample values and standard uncertainties. |
| `CONV.OACORRELATE_U` | `x, k, std_dev, std_dev_k, mode` | Sample values and standard uncertainties. |
| `CONV.CIRCULAR_CONVOLVE_U` | `x, k, std_dev, std_dev_k` | Sample values and standard uncertainties. |
| `CONV.CIRCULAR_CORRELATE_U` | `x, k, std_dev, std_dev_k` | Sample values and standard uncertainties. |
| `CONV.WIENER_DECONVOLVE_U` | `y, k, snr, std_dev` | Sample values and standard uncertainties. |
| `CONV.WIENER_DECONVOLVE_NSR_U` | `y, k, nsr, std_dev` | Sample values and standard uncertainties. |
| `CONV.TIKHONOV_LCURVE_U` | `y, k, std_dev` | Sample values and standard uncertainties. |
| `CONV.TIKHONOV_LCURVE` | `y, k` | Samples. |
| `CONV.TIKHONOV_GCV_U` | `y, k, lambda, std_dev` | Sample values and standard uncertainties. |
| `CONV.OUTPUT_LEN_3D` | `shape, k_shape, mode` | Buffer length in samples; exact_scratch_len counts uint64 words. |
| `CONV.U3_WORK_LEN` | `shape, k_shape, mode` | Buffer length in samples; exact_scratch_len counts uint64 words. |
| `CONV.CIRCULAR_CONVOLVE_3D` | `x, shape, k, k_shape` | Samples. |
| `CONV.CONVOLVE_3D` | `x, shape, k, k_shape, mode` | Samples. |
| `CONV.CONVOLVE_3D_U` | `x, shape, k, k_shape, std_dev, std_dev_k, mode` | Sample values and standard uncertainties. |
| `CONV.CONVOLVE_EXACT` | `x, k` | Two rows of exact decimal strings: signed high limb, unsigned low limb. Value = high * 2^64 + low. Inputs are int64 decimal strings or exact integers within ±(2^53 - 1). |
| `CONV.BASELINE_ASLS_WORK_LEN` | `n` | Length of the work buffer in double values for a curve of n samples. |
| `CONV.BASELINE_TWO_RANGES` | `x, y, left, right` | Two rows: the baseline, then the corrected curve. `left` and `right` are each a range of 2 cells, low and high x of a quiet part. |
| `CONV.BASELINE_POLYNOMIAL` | `x, y, degree, clips` | Two rows: the baseline, then the corrected curve. Degree is 0 to 8; `clips` is the number of clipping rounds. |
| `CONV.BASELINE_ASLS` | `y, lambda, weight, max_iter, tol` | Two rows: the baseline, then the corrected curve. `weight` is the asymmetry p, unitless. |
| `CONV.BASELINE_BLANK` | `y, blank, scale` | Two rows: the baseline (scale times blank), then the corrected curve. |
| `CONV.BASELINE_BLANK_U` | `y, blank, scale, std_y, std_blank` | Three rows: the baseline, the corrected curve, then the standard uncertainty of the corrected curve. `std_y` and `std_blank` are one cell each, or one cell for each sample. |
| `CONV.FIND_PEAKS_WORK_LEN` | `n` | Length of the work buffer in whole numbers for a curve of n samples. |
| `CONV.FIND_PEAKS` | `x, y, limits` | One row for each peak (at most 512), 10 columns: index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x. `limits` is 5 cells: min_height, min_prominence, min_distance, min_width, width_fraction; a cell that is NaN means no limit. A curve with no peak gives #NUM!. |
| `CONV.PEAK_AREA` | `x, y, lo, hi` | Area of the curve between lo and hi, in units of y times units of x. |
| `CONV.PEAK_AREA_BASELINE` | `x, y, lo, hi` | Area above the chord between the curve values at lo and hi. |
| `CONV.PEAK_AREA_U` | `x, y, std_y, lo, hi` | One row of two cells: value, then standard uncertainty (std_dev). `std_y` is one cell, or one cell for each sample. |
| `CONV.PEAK_AREA_BASELINE_U` | `x, y, std_y, lo, hi` | One row of two cells: value, then standard uncertainty (std_dev). |
| `CONV.PEAK_RESOLUTION` | `peak_a, peak_b` | Resolution of two peaks, unitless. A peak is a range of 10 cells, in the column order of FIND_PEAKS; one row of its result is such a range. |
| `CONV.PEAK_RESOLUTION_U` | `peak_a, peak_b, std_position, std_width` | One row of two cells: value, then standard uncertainty (std_dev). `std_position` and `std_width` are 2 cells each, one for each peak. |
| `CONV.NOISE_STD` | `y` | Standard deviation of a curve without a peak, in units of y. |
| `CONV.PEAK_SNR` | `peak, noise` | Prominence divided by noise, unitless. `peak` is a range of 10 cells. |
| `CONV.PEAK_SNR_U` | `peak, noise, std_prominence, std_noise` | One row of two cells: value, then standard uncertainty (std_dev). |

For example, put 2 in A1, 3 in B1, 0.5 in C1 and 0 in D1.
`=CONV.CONVOLVE_U(A1,B1,C1,D1,0)` returns 6 in its first row and 1.5 in
its second row: the value with its standard uncertainty.

## Technical notes

### The declarations

`excel-xll/src/xll_abi.h` contains our own interoperability declarations, based on
public Excel C API interface facts as recorded in [PROVENANCE.md](https://github.com/ricemath/ricemath-conv/blob/main/PROVENANCE.md).
No Microsoft SDK file, header or sample code is in the tree or fetched by the build.
No Microsoft documentation text is copied. These declarations are original project
text under the project's MIT OR Apache-2.0 licence; no Microsoft SDK licence is
required for copied SDK code, because none is used. This is not a claim that
Microsoft documentation itself has that licence.

The compile-time size checks pin the 64-bit `XLOPER12` layout: 32 bytes total and
the type field at byte offset 24. Harness checks also pin callback, registration
and error numbers. This is deliberately limited to the supported 64-bit ABI.

### Example

These are test numbers, not physical measurements. The harness calls exported UDFs
for three different modules: direct convolution, circular correlation and Wiener
deconvolution. Use `x = [1, 2, 3, 4]` and `k = [0.5, 0.25]` for the first two;
convolution uses mode 0 (full). Wiener uses `k = [1]` and `snr = 1`. The error case
uses `x = [1]`, a two-sample kernel and mode 2 (valid). In Excel these correspond to
`CONV.CONVOLVE(x,k,0)`, `CONV.CIRCULAR_CORRELATE(x,k)` and
`CONV.WIENER_DECONVOLVE(x,k,1)` with the stated ranges. Each number is formatted
with 12 significant digits (`%.12g`, without forced trailing zeroes).

<!-- expected output of the XLL harness example -->
```text
convolve: 0.5 1.25 2 2.75 1
circular_correlate: 1 1.75 2.5 2.25
wiener_deconvolve: 0.5 1 1.5 2
convolve: #NUM!
```


### Build

There is no signing step or certificate placeholder in the build.

Run from the repository root. The gate uses mingw-w64
(`x86_64-w64-mingw32-gcc`) and the installed Rust `x86_64-pc-windows-gnu` target:

```sh
nice -n 10 tools/gate.sh
```

Its XLL stages build the static C library with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-conv-capi
```

The gate links `excel-xll/src/xll.c` to that static library and its Rust native
system libraries, producing **`target/xll/ricemath_conv.xll`**. It also builds
`target/xll/harness.exe`. There is no publish or signing operation. A complete XLL check needs mingw-w64, that target, Wine and the lint tools below.

### Lint and tests

The gate compiles the XLL and harness as C11 with GCC `-O2`, `-Wall -Wextra
-Wpedantic -Werror`, `-Wconversion -Wsign-conversion -Wshadow`,
`-Wstrict-prototypes -Wmissing-prototypes`, `-Wcast-qual -Wcast-align -Wformat=2`,
`-Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer`.
It runs clang-tidy with `excel-xll/.clang-tidy` and cppcheck for the win64 platform,
with warning, style, performance and portability checks. Exceptions use only
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

The Wine harness provides the Excel callback, loads the actual XLL, checks all 91
registrations and UDFs, and replays supported real-f64 fixture rows against core
results. Complex, f32 and unsupported large-index rows are excluded by the existing
replay routes. `docs.inc` is included in `harness.c` so the same gate build also checks
that every registered Excel ID has one function-table row and that the example
below matches exported UDF results. A mismatch prints the first differing line.
The generated fixtures remain unchanged.

The gate uses the Wine prefix `target/xll/wine` and disables Mono/HTML DLL loading:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all \
WINEDLLOVERRIDES="mscoree,mshtml=" \
wine target/xll/harness.exe target/xll/ricemath_conv.xll \
  target/xll/fixture_results.tsv tests/fixtures
```

Run this from the repository root, after the gate has generated
`target/xll/fixture_results.tsv`. `docs/excel-xll.md` is resolved relative to that
working directory. A successful full gate ends with `GATE GREEN`.

Example. The gate evaluates these UDF calls through the harness and compares the printed lines with the block below:

<!-- expected output of the XLL resample example -->
```text
upfirdn: 1 1 2 2
resample_poly_len: 15
gaussian_kernel_len: 9
savgol_coeffs: -0.0857142857143 0.342857142857 0.485714285714 0.342857142857 -0.0857142857143
resample_poly: #NUM!
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.
