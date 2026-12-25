# Excel XLL

## Status

The XLL supports **64-bit Excel for Windows desktop only**. It is not published.
The add-in is not signed and is never code-signed (owner decision D55).
There is no signing step or certificate placeholder in the build.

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

## Errors

Invalid input and lengths that cannot be represented return `#NUM!`, including a
fractional count, an invalid mode, or a valid-mode kernel longer than the signal.
Non-numeric range cells also produce `#NUM!`. Other C failures (such as an internal
panic or unexpected error kind) return `#VALUE!`. The worksheet does not expose the
C error-detail struct. IEEE non-finite arithmetic results can still occur; the
underlying core rules are described in the C API and Rust function documentation.

## Build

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

## Install and unblock (owner steps)

These are manual owner steps on Windows, after reviewing the build and source:

1. Copy `ricemath_conv.xll` into a trusted folder that you control.
2. If the file was downloaded, right-click it, choose **Properties**, tick
   **Unblock**, then select **Apply** and **OK**. If Unblock is absent, Windows may
   not have marked this copy as downloaded. Do this before adding the file to Excel.
3. In 64-bit Excel for Windows, select **File > Options > Add-ins**. At **Manage**,
   choose **Excel Add-ins**, select **Go**, then **Browse**. Select the copied XLL
   and enable it in the list.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. The XLL is never
   signed (D55); there is no certificate to install or signing step to perform.
   Follow your organization's add-in policy; Unblock does not override that policy.
5. Load only one of the XLL and Office.js routes, since both register `CONV` names.

## The declarations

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

## Lint and tests

The gate compiles the XLL and harness as C11 with GCC `-O2`, `-Wall -Wextra
-Wpedantic -Werror`, `-Wconversion -Wsign-conversion -Wshadow`,
`-Wstrict-prototypes -Wmissing-prototypes`, `-Wcast-qual -Wcast-align -Wformat=2`,
`-Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer`.
It runs clang-tidy with `excel-xll/.clang-tidy` and cppcheck for the win64 platform,
with warning, style, performance and portability checks. Exceptions use only
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

The Wine harness provides the Excel callback, loads the actual XLL, checks all 31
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

## Example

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

For example, put 2 in A1, 3 in B1, 0.5 in C1 and 0 in D1.
`=CONV.CONVOLVE_U(A1,B1,C1,D1,0)` returns 6 in its first row and 1.5 in
its second row: the value with its standard uncertainty.


Not in this language: baseline_asls_work_len, baseline_two_ranges, baseline_polynomial, baseline_asls, baseline_blank, baseline_blank_u, find_peaks_work_len, find_peaks, peak_area, peak_area_baseline, peak_area_u, peak_area_baseline_u, peak_resolution, peak_resolution_u, noise_std, peak_snr, peak_snr_u

Reason: the Excel add-in does not wrap the baseline and peak functions yet, because a peak record does not fit in a worksheet cell; use the C library or Python for them.
