# CONV, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#vb)

This library helps a program work with a list of measurements.
It can smooth sudden changes in the list.
It can find where a known pattern best matches the measurements.
It can also estimate the original measurements after a known effect has spread them out.
For example, a program can smooth a room temperature record to make a daily trend easier to see.
People who write measurement, sound, and control programs can use it.


An add-in adds functions to Excel. Choose one of these add-ins:

- The Office add-in uses a web page and WebAssembly, a compiled program that runs in the web runtime. Use it with Excel on the web, Mac, or Windows when the host supports custom functions and a shared runtime.
- The XLL is a native program loaded by Excel. Use it with 64-bit Excel for Windows desktop when you need a local add-in without a web server.
- Both use the name `CONV`. Load only one at a time. No measured speed comparison is available.

## Install

### Office add-in

Build from a checkout. This package has no registry release. Use an Excel host that supports custom
functions and shared runtime, and a trusted local HTTPS certificate.

1. Prepare the wasm module with the gate's wasm build step, or run
   `cargo build --offline --locked -j 2 -p ricemath-conv-wasm --release --target wasm32-unknown-unknown`
   and copy `target/wasm32-unknown-unknown/release/ricemath_conv_wasm.wasm` to
   `target/wasm/ricemath_conv_wasm.wasm` (create the destination directory first).
2. With the TypeScript tools on PATH, run
   `node excel/tools/addin.mjs build target/excel/dist`.
   The build copies the manifest, runtime page, metadata, wrapper and built wasm,
   and emits JavaScript with relative imports preserved. Check that the wasm file
   is present under `target/excel/dist/excel/src/`.
3. Serve `target/excel/dist` as the HTTPS root at `https://localhost:3000` using
   an owner-managed server and certificate. The manifest URLs are placeholders;
   they are not a hosted service. Keep the declared URLs and served paths aligned.
4. In Excel, select **Insert > Add-ins > Upload My Add-in** and choose
   `target/excel/dist/manifest.xml`. Host-specific sideload availability can differ.
   After loading, enter the Quick start formulas below.
5. The online `office-addin-manifest validate target/excel/dist/manifest.xml`
   command is an owner check requiring the owner's tooling and network access.
   The gate performs the local manifest check only. No publication is part of the build.

The build needs Rust with the `wasm32-unknown-unknown` target, Node with TypeScript support, and TypeScript tools on PATH. There is no import statement in a worksheet. Load the add-in, then type a `CONV` formula.
The repository does not specify a minimum Excel version. Your Excel host must support both custom functions and shared runtime. The runtime URL must be reachable through trusted HTTPS.

### Windows XLL

Build from this checkout with mingw-w64 and the Rust `x86_64-pc-windows-gnu` target. The [XLL guide](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel-xll.md#build) gives the build command and Windows install steps.
It produces `target/xll/ricemath_conv.xll`. Copy it to a trusted folder. In 64-bit Excel for Windows, use **File > Options > Add-ins > Excel Add-ins > Go > Browse** to load it.
If Windows marks the file as downloaded, use **Properties > Unblock** first. The XLL is unsigned. Follow your organization's add-in policy.
No worksheet import is needed.

## Quick start

Type this formula in an empty cell. It filters four samples with two weights. The Office add-in spills the result down one column. The XLL spills it across one row. Keep those cells empty.

```excel
=CONV.CONVOLVE({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.5, 1.25, 2, 2.75, 1
```

This formula shows an error because a signal length cannot be zero. Hover over the Office error cell to read the cause.

```excel
=CONV.FFT_LEN(0,2)
```

Printed:

```text
#NUM!	nx: expected integer 1..4294967295
```

Examples use comma separators and horizontal array constants. Adapt the separators to your Excel locale. Printed lists show spill values in order, rounded to 12 significant digits. Values come from replay through the Office binding.

## Functions

The namespace is `CONV`. Every call uses double precision (`f64`); there is no `f32`
selection. A numeric Excel range is flattened in row order. Sample results spill down
one column, including flattened matrices and concatenated batches. Keep the spill
area clear. Scalar results occupy one cell.

Lengths count samples; scratch lengths count complex values, not bytes. All integer
parameters must fit the stated wasm32 range. Modes are unitless: 0 full, 1 same,
2 valid. Full has `nx + nk - 1` samples, same has `nx` samples centred from full,
and valid requires `nk <= nx` (for axis calls, the selected lane length).
Methods are 0 direct, 1 FFT, 2 overlap-add; flags are 0 false or 1 true.
For sample unit U and kernel unit V, convolution and correlation return U·V,
without a sample-spacing factor. Deconvolution returns estimated signal units;
SNR and NSR are dimensionless. GCV returns squared observed-sample units.

The table lists every id in `excel/generated/functions.json`. Names in the last
column are Rust functions exported by the core crate. Arguments appear in Excel
call order; their ranges and units apply to every listed call.

| Excel name | Arguments (units and ranges) | Rust function |
| --- | --- | --- |
| `CONV.OUTPUT_LEN` | `nx`: Signal length in samples, integer 1..4294967295; `nk`: Kernel length in samples, integer 1..4294967295; at most nx for valid; `mode`: Mode code: 0 full, 1 same, 2 valid (unitless integer). | [`output_len`](#output_len) |
| `CONV.FFT_LEN` | `nx`: Signal length in samples, integer 1..4294967295; `nk`: Kernel length in samples, integer 1..4294967295. | [`fft_len`](#fft_len) |
| `CONV.FFT_SCRATCH_LEN` | `nx`: Signal length in samples, integer 1..4294967295; `nk`: Kernel length in samples, integer 1..4294967295. | [`fft_scratch_len`](#fft_scratch_len) |
| `CONV.OA_BLOCK_LEN` | `nx`: Signal length in samples, integer 1..4294967295; `nk`: Kernel length in samples, integer 1..4294967295. | [`oa_block_len`](#oa_block_len) |
| `CONV.OA_SCRATCH_LEN` | `nx`: Signal length in samples, integer 1..4294967295; `nk`: Kernel length in samples, integer 1..4294967295. | [`oa_scratch_len`](#oa_scratch_len) |
| `CONV.STREAM_SCRATCH_LEN` | `nk`: Kernel length in samples, integer 1..4294967295; `block`: Block size in samples, integer 1..4294967295. | [`stream_scratch_len`](#stream_scratch_len) |
| `CONV.WIENER_SCRATCH_LEN` | `ny`: Signal length in samples, power of two in 1..4294967295. | [`wiener_scratch_len`](#wiener_scratch_len) |
| `CONV.CIRCULAR_CONVOLVE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Kernel samples, length 1..x length. | [`circular_convolve`](#circular_convolve) |
| `CONV.CIRCULAR_CONVOLVE_2D` | `x`: Nonempty signal samples in row order, IEEE doubles; `rows`: Signal rows, integer 1..4294967295 dividing x length; `k`: Kernel samples; each dimension at most the signal dimension; `k_rows`: Kernel rows, integer 1..4294967295 dividing k length. | [`circular_convolve_2d`](#circular_convolve_2d) |
| `CONV.CIRCULAR_CORRELATE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Kernel samples, length 1..x length. | [`circular_correlate`](#circular_correlate) |
| `CONV.CIRCULAR_CORRELATE_2D` | `x`: Nonempty signal samples in row order, IEEE doubles; `rows`: Signal rows, integer 1..4294967295 dividing x length; `k`: Kernel samples; each dimension at most the signal dimension; `k_rows`: Kernel rows, integer 1..4294967295 dividing k length. | [`circular_correlate_2d`](#circular_correlate_2d) |
| `CONV.CONVOLVE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`convolve`](#convolve) |
| `CONV.CORRELATE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`correlate`](#correlate) |
| `CONV.FFTCONVOLVE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`fftconvolve`](#fftconvolve) |
| `CONV.FFTCORRELATE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`fftcorrelate`](#fftcorrelate) |
| `CONV.OACONVOLVE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`oaconvolve`](#oaconvolve) |
| `CONV.OACORRELATE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`oacorrelate`](#oacorrelate) |
| `CONV.CONVOLVE_AUTO` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`convolve_auto`](#convolve_auto) |
| `CONV.CORRELATE_AUTO` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`correlate_auto`](#correlate_auto) |
| `CONV.METHOD_COST` | `method`: Unitless code: 0 direct, 1 FFT, 2 overlap-add; `nx`: Signal length in samples, integer 1..4294967295; `nk`: Kernel length in samples, integer 1..4294967295; `complex`: Unitless flag: 0 real, 1 complex. | [`method_cost`](#method_cost) |
| `CONV.CHOOSE_METHOD` | `nx`: Signal length in samples, integer 1..4294967295; `nk`: Kernel length in samples, integer 1..4294967295; `complex`: Unitless flag: 0 real, 1 complex; `finite`: Unitless flag: 0 non-finite (chooses direct), 1 finite. | [`choose_method`](#choose_method) |
| `CONV.CONVOLVE_BATCH` | `x`: Nonempty signal samples in row order, IEEE doubles; `lens`: Signal lengths in samples, positive wasm32 integers summing to x length; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`convolve_batch`](#convolve_batch) |
| `CONV.CONVOLVE_AXIS` | `x`: Nonempty signal samples in row order, IEEE doubles; `shape`: Two positive wasm32 dimensions in samples, product equal to x length; `axis`: Unitless axis code: 0 rows, 1 columns; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`convolve_axis`](#convolve_axis) |
| `CONV.CORRELATE_BATCH` | `x`: Nonempty signal samples in row order, IEEE doubles; `lens`: Signal lengths in samples, positive wasm32 integers summing to x length; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`correlate_batch`](#correlate_batch) |
| `CONV.CORRELATE_AXIS` | `x`: Nonempty signal samples in row order, IEEE doubles; `shape`: Two positive wasm32 dimensions in samples, product equal to x length; `axis`: Unitless axis code: 0 rows, 1 columns; `k`: Nonempty kernel samples in row order, IEEE doubles; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | [`correlate_axis`](#correlate_axis) |
| `CONV.OVERLAP_SAVE` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles; `block`: Block size in samples, integer 1..4294967295. | [`overlap_save`](#overlap_save) |
| `CONV.DIRECT_FIR` | `x`: Nonempty signal samples in row order, IEEE doubles; `k`: Nonempty kernel samples in row order, IEEE doubles. | [`direct_fir`](#direct_fir) |
| `CONV.WIENER_DECONVOLVE` | `y`: Observed samples, nonempty power-of-two length, in row order; `k`: Kernel samples, length 1..y length; `snr`: Signal-to-noise ratio, finite and positive, unitless. | [`wiener_deconvolve`](#wiener_deconvolve) |
| `CONV.WIENER_DECONVOLVE_NSR` | `y`: Observed samples, nonempty power-of-two length, in row order; `k`: Kernel samples, length 1..y length; `nsr`: Unitless finite positive ratios, exactly y length. | [`wiener_deconvolve_nsr`](#wiener_deconvolve_nsr) |
| `CONV.TIKHONOV_GCV` | `y`: Observed samples, nonempty power-of-two length, in row order; `k`: Kernel samples, length 1..y length; `lambda`: Regularization parameter, finite and positive, in squared kernel units. | [`tikhonov_gcv`](#tikhonov_gcv) |
| `CONV.RICHARDSON_LUCY` | `y`: Nonempty finite nonnegative observed samples in row order; `k`: Finite nonnegative kernel, positive sum, length 1..y length; `iterations`: Iteration count, unitless integer 1..4294967295. | [`richardson_lucy`](#richardson_lucy) |
| `CONV.CONVOLVE_U` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.; `std_dev`: Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.; `std_dev_k`: Kernel standard uncertainty: one number or one per sample; use 0 for none.. | [`convolve_u`](#convolve_u) |
| `CONV.CORRELATE_U` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.; `std_dev`: Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.; `std_dev_k`: Kernel standard uncertainty: one number or one per sample; use 0 for none.. | [`correlate_u`](#correlate_u) |
| `CONV.FFTCONVOLVE_U` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.; `std_dev`: Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.; `std_dev_k`: Kernel standard uncertainty: one number or one per sample; use 0 for none.. | [`fftconvolve_u`](#fftconvolve_u) |
| `CONV.FFTCORRELATE_U` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.; `std_dev`: Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.; `std_dev_k`: Kernel standard uncertainty: one number or one per sample; use 0 for none.. | [`fftcorrelate_u`](#fftcorrelate_u) |
| `CONV.OACONVOLVE_U` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.; `std_dev`: Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.; `std_dev_k`: Kernel standard uncertainty: one number or one per sample; use 0 for none.. | [`oaconvolve_u`](#oaconvolve_u) |
| `CONV.OACORRELATE_U` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Nonempty kernel samples in row order, IEEE doubles.; `mode`: Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid.; `std_dev`: Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.; `std_dev_k`: Kernel standard uncertainty: one number or one per sample; use 0 for none.. | [`oacorrelate_u`](#oacorrelate_u) |
| `CONV.CIRCULAR_CONVOLVE_U` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Kernel samples, length 1..x length.; `std_dev`: Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.; `std_dev_k`: Kernel standard uncertainty: one number or one per sample; use 0 for none.. | [`circular_convolve_u`](#circular_convolve_u) |
| `CONV.CIRCULAR_CORRELATE_U` | `x`: Nonempty signal samples in row order, IEEE doubles.; `k`: Kernel samples, length 1..x length.; `std_dev`: Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.; `std_dev_k`: Kernel standard uncertainty: one number or one per sample; use 0 for none.. | [`circular_correlate_u`](#circular_correlate_u) |
| `CONV.WIENER_DECONVOLVE_U` | `y`: Observed samples, nonempty power-of-two length, in row order.; `k`: Kernel samples, length 1..y length.; `snr`: Signal-to-noise ratio, finite and positive, unitless.; `std_dev`: Observed standard uncertainty: one number or one per sample, finite, not negative, sample units.. | [`wiener_deconvolve_u`](#wiener_deconvolve_u) |
| `CONV.WIENER_DECONVOLVE_NSR_U` | `y`: Observed samples, nonempty power-of-two length, in row order.; `k`: Kernel samples, length 1..y length.; `nsr`: Unitless finite positive ratios, exactly y length.; `std_dev`: Observed standard uncertainty: one number or one per sample, finite, not negative, sample units.. | [`wiener_deconvolve_nsr_u`](#wiener_deconvolve_nsr_u) |
| `CONV.TIKHONOV_GCV_U` | `y`: Observed samples, nonempty power-of-two length, in row order.; `k`: Kernel samples, length 1..y length.; `lambda`: Regularization parameter, finite and positive, in squared kernel units.; `std_dev`: Observed standard uncertainty: one number or one per sample, finite, not negative, sample units.. | [`tikhonov_gcv_u`](#tikhonov_gcv_u) |
| `CONV.TIKHONOV_LCURVE` | `y`: Observed samples, nonempty power-of-two length, in row order.; `k`: Kernel samples, length 1..y length.. | [`tikhonov_lcurve`](#tikhonov_lcurve) |
| `CONV.TIKHONOV_LCURVE_U` | `y`: Observed samples, nonempty power-of-two length, in row order.; `k`: Kernel samples, length 1..y length.; `std_dev`: Observed standard uncertainty: one number or one per sample, finite, not negative, sample units.. | [`tikhonov_lcurve_u`](#tikhonov_lcurve_u) |
| `CONV.CONVOLVE_3D` | `x`: Nonempty signal samples in row-major order, IEEE doubles.; `shape`: Three signal dimensions in samples, product equal to x length.; `k`: Nonempty kernel samples in row-major order, IEEE doubles.; `k_shape`: Three kernel dimensions in samples, product equal to k length.; `mode`: Unitless code: 0 full, 1 same, 2 valid.. | [`convolve_3d`](#convolve_3d) |
| `CONV.CONVOLVE_3D_U` | `x`: Nonempty signal samples in row-major order, IEEE doubles.; `shape`: Three signal dimensions in samples, product equal to x length.; `k`: Nonempty kernel samples in row-major order, IEEE doubles.; `k_shape`: Three kernel dimensions in samples, product equal to k length.; `mode`: Unitless code: 0 full, 1 same, 2 valid.; `std_dev`: Signal standard uncertainty: one number or one per sample, finite, not negative, sample units.; `std_dev_k`: Kernel standard uncertainty: one number or one per sample; use 0 for none.. | [`convolve_3d_u`](#convolve_3d_u) |
| `CONV.CIRCULAR_CONVOLVE_3D` | `x`: Nonempty signal samples in row-major order, IEEE doubles.; `shape`: Three signal dimensions in samples, product equal to x length.; `k`: Kernel samples in row-major order; each dimension at most the signal dimension.; `k_shape`: Three kernel dimensions in samples, product equal to k length.. | [`circular_convolve_3d`](#circular_convolve_3d) |
| `CONV.CONVOLVE_EXACT` | `x`: Nonempty integer samples in row order, magnitude at most 2^53.; `k`: Nonempty integer kernel samples in row order, magnitude at most 2^53.. | [`convolve_exact`](#convolve_exact) |
| `CONV.OUTPUT_LEN_3D` | `shape`: Three signal dimensions in samples.; `k_shape`: Three kernel dimensions in samples.; `mode`: Unitless code: 0 full, 1 same, 2 valid.. | [`output_len_3d`](#output_len_3d) |
| `CONV.U3_WORK_LEN` | `shape`: Three signal dimensions in samples.; `k_shape`: Three kernel dimensions in samples.; `mode`: Unitless code: 0 full, 1 same, 2 valid.. | [`u3_work_len`](#u3_work_len) |
| `CONV.U_WORK_LEN` | `nx`: Signal length in samples, integer 1..4294967295.; `nk`: Kernel length in samples, integer 1..4294967295.; `mode`: Unitless code: 0 full, 1 same, 2 valid.. | [`u_work_len`](#u_work_len) |
| `CONV.EXACT_SCRATCH_LEN` | `nx`: Signal length in samples, integer 1..4294967295.; `nk`: Kernel length in samples, integer 1..4294967295.. | [`exact_scratch_len`](#exact_scratch_len) |
| `CONV.UPFIRDN_LEN` | `nx`: signal length; at least 1.; `nh`: filter length; at least 1.; `up`: up-sampling factor; whole number, at least 1.; `down`: down-sampling factor; whole number, at least 1. | [`upfirdn_len`](#upfirdn_len) |
| `CONV.UPFIRDN` | `x`: signal samples; at least one sample.; `h`: filter taps; odd length for the resampling filters; at least one tap.; `up`: up-sampling factor; whole number, at least 1.; `down`: down-sampling factor; whole number, at least 1. | [`upfirdn`](#upfirdn) |
| `CONV.UPFIRDN_U` | `x`: signal samples; at least one sample.; `h`: filter taps; odd length for the resampling filters; at least one tap.; `std_dev`: standard uncertainty of each sample; same length as `x`; finite, not negative.; `up`: up-sampling factor; whole number, at least 1.; `down`: down-sampling factor; whole number, at least 1. | [`upfirdn_u`](#upfirdn_u) |
| `CONV.RESAMPLE_POLY_LEN` | `nx`: signal length; at least 1.; `up`: up-sampling factor; whole number, at least 1.; `down`: down-sampling factor; whole number, at least 1. | [`resample_poly_len`](#resample_poly_len) |
| `CONV.KAISER_FILTER_LEN` | `up`: up-sampling factor; whole number, at least 1.; `down`: down-sampling factor; whole number, at least 1.; `halfWidth`: half width of the filter, in input samples at the lower rate; whole number, at least 1. | [`kaiser_filter_len`](#kaiser_filter_len) |
| `CONV.KAISER_LOWPASS` | `up`: up-sampling factor; whole number, at least 1.; `down`: down-sampling factor; whole number, at least 1.; `halfWidth`: half width of the filter; whole number, at least 1.; `beta`: window shape; 0 to 100. | [`kaiser_lowpass`](#kaiser_lowpass) |
| `CONV.RESAMPLE_POLY` | `x`: signal samples; at least one sample.; `h`: filter taps; odd length for the resampling filters; at least one tap.; `up`: up-sampling factor; whole number, at least 1.; `down`: down-sampling factor; whole number, at least 1. | [`resample_poly`](#resample_poly) |
| `CONV.RESAMPLE_POLY_U` | `x`: signal samples; at least one sample.; `h`: filter taps; odd length for the resampling filters; at least one tap.; `std_dev`: standard uncertainty of each sample; same length as `x`; finite, not negative.; `up`: up-sampling factor; whole number, at least 1.; `down`: down-sampling factor; whole number, at least 1. | [`resample_poly_u`](#resample_poly_u) |
| `CONV.RESAMPLE_POLY_KAISER` | `x`: signal samples; at least one sample.; `up`: up-sampling factor; whole number, at least 1.; `down`: down-sampling factor; whole number, at least 1.; `halfWidth`: half width of the filter; whole number, at least 1.; `beta`: window shape; 0 to 100. | [`resample_poly_kaiser`](#resample_poly_kaiser) |
| `CONV.RESAMPLE_FOURIER` | `x`: signal samples; at least one sample.; `m`: output length; at least 1. | [`resample_fourier`](#resample_fourier) |
| `CONV.RESAMPLE_FOURIER_U` | `x`: signal samples; at least one sample.; `std_dev`: standard uncertainty of each sample; same length as `x`; finite, not negative.; `m`: output length; at least 1. | [`resample_fourier_u`](#resample_fourier_u) |
| `CONV.SAVGOL_COEFFS_WORK_LEN` | `window`: window length; odd, at least 1.; `degree`: polynomial degree; less than `window`. | [`savgol_coeffs_work_len`](#savgol_coeffs_work_len) |
| `CONV.SAVGOL_FILTER_WORK_LEN` | `window`: window length; odd, at least 1.; `degree`: polynomial degree; less than `window`. | [`savgol_filter_work_len`](#savgol_filter_work_len) |
| `CONV.SAVGOL_COEFFS` | `window`: window length; odd, at least 1.; `degree`: polynomial degree; less than `window`.; `deriv`: derivative order; at most `degree`.; `delta`: spacing of the samples; finite, above 0. | [`savgol_coeffs`](#savgol_coeffs) |
| `CONV.SAVGOL_FILTER` | `x`: signal samples; at least one sample.; `window`: window length; odd, at least 1.; `degree`: polynomial degree; less than `window`.; `deriv`: derivative order; at most `degree`.; `delta`: spacing of the samples; finite, above 0.; `edge`: How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic; `0` to `3` (`4` polynomial for `savgolFilter`).; `cval`: value read past the ends when `edge` is `2`; finite. | [`savgol_filter`](#savgol_filter) |
| `CONV.SAVGOL_FILTER_U` | `x`: signal samples; at least one sample.; `std_dev`: standard uncertainty of each sample; same length as `x`; finite, not negative.; `window`: window length; odd, at least 1.; `degree`: polynomial degree; less than `window`.; `deriv`: derivative order; at most `degree`.; `delta`: spacing of the samples; finite, above 0.; `edge`: How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic; `0` to `3` (`4` polynomial for `savgolFilter`).; `cval`: value read past the ends when `edge` is `2`; finite. | [`savgol_filter_u`](#savgol_filter_u) |
| `CONV.GAUSSIAN_KERNEL_LEN` | `sigma`: standard deviation of the Gaussian; finite, above 0.; `truncate`: cut-off in standard deviations; finite, above 0. | [`gaussian_kernel_len`](#gaussian_kernel_len) |
| `CONV.GAUSSIAN_KERNEL` | `sigma`: standard deviation of the Gaussian; finite, above 0.; `order`: derivative order; `0`, `1` or `2`.; `truncate`: cut-off in standard deviations; finite, above 0. | [`gaussian_kernel`](#gaussian_kernel) |
| `CONV.GAUSSIAN_FILTER_1D` | `x`: signal samples; at least one sample.; `sigma`: standard deviation of the Gaussian; finite, above 0.; `order`: derivative order; `0`, `1` or `2`.; `truncate`: cut-off in standard deviations; finite, above 0.; `edge`: How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic; `0` to `3` (`4` polynomial for `savgolFilter`).; `cval`: value read past the ends when `edge` is `2`; finite. | [`gaussian_filter_1d`](#gaussian_filter_1d) |
| `CONV.GAUSSIAN_FILTER_1D_U` | `x`: signal samples; at least one sample.; `std_dev`: standard uncertainty of each sample; same length as `x`; finite, not negative.; `sigma`: standard deviation of the Gaussian; finite, above 0.; `order`: derivative order; `0`, `1` or `2`.; `truncate`: cut-off in standard deviations; finite, above 0.; `edge`: How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic; `0` to `3` (`4` polynomial for `savgolFilter`).; `cval`: value read past the ends when `edge` is `2`; finite. | [`gaussian_filter_1d_u`](#gaussian_filter_1d_u) |
| `CONV.GAUSSIAN_FILTER_2D` | `x`: grid values, row by row; `rows * cols` values.; `rows`: number of rows; at least 1.; `cols`: number of columns; at least 1.; `sigma0`: sigma along rows; finite, above 0.; `sigma1`: sigma along columns; finite, above 0.; `order0`: derivative order along rows; `0`, `1` or `2`.; `order1`: derivative order along columns; `0`, `1` or `2`.; `truncate`: cut-off in standard deviations; finite, above 0.; `edge`: How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic; `0` to `3` (`4` polynomial for `savgolFilter`).; `cval`: value read past the ends when `edge` is `2`; finite. | [`gaussian_filter_2d`](#gaussian_filter_2d) |
| `CONV.GAUSSIAN_FILTER_3D` | `x`: block values, last axis fastest; `d0 * d1 * d2` values.; `d0`: size of the first axis; at least 1.; `d1`: size of the second axis; at least 1.; `d2`: size of the third axis; at least 1.; `sigma0`: sigma along axis 0; finite, above 0.; `sigma1`: sigma along axis 1; finite, above 0.; `sigma2`: sigma along axis 2; finite, above 0.; `order0`: derivative order, axis 0; `0`, `1` or `2`.; `order1`: derivative order, axis 1; `0`, `1` or `2`.; `order2`: derivative order, axis 2; `0`, `1` or `2`.; `truncate`: cut-off in standard deviations; finite, above 0.; `edge`: How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic; `0` to `3` (`4` polynomial for `savgolFilter`).; `cval`: value read past the ends when `edge` is `2`; finite. | [`gaussian_filter_3d`](#gaussian_filter_3d) |
| `CONV.BASELINE_TWO_RANGES` | `x`: Axis values; finite; at least 2 points inside the two ranges.; `y`: Curve values; same length as `x`; finite.; `left`: Left range as two cells: low, high; ends included.; `right`: Right range as two cells: low, high; ends included. | [`baseline_two_ranges`](#baseline_two_ranges) |
| `CONV.BASELINE_POLYNOMIAL` | `x`: Axis values; finite; at least two different values.; `y`: Curve values; same length as `x`; finite.; `degree`: Polynomial degree; whole number, 0 to 8, less than the number of points.; `clips`: Number of clipping rounds; whole number, 0 or more. | [`baseline_polynomial`](#baseline_polynomial) |
| `CONV.BASELINE_ASLS_WORK_LEN` | `n`: Number of points; whole number. | [`baseline_asls_work_len`](#baseline_asls_work_len) |
| `CONV.BASELINE_ASLS` | `y`: Curve values; at least 3; finite.; `lambda`: Smoothness; finite, above 0; larger is stiffer.; `p`: Weight of points above the baseline; between 0 and 1, ends not included.; `max_iter`: Largest number of solves; whole number, at least 1.; `tol`: Stop value relative to the largest absolute `y`; finite, not negative. | [`baseline_asls`](#baseline_asls) |
| `CONV.BASELINE_BLANK` | `y`: Curve values; finite.; `blank`: Blank curve; same length as `y`; finite.; `scale`: Scale factor; finite. | [`baseline_blank`](#baseline_blank) |
| `CONV.BASELINE_BLANK_U` | `y`: Curve values; finite.; `blank`: Blank curve; same length as `y`; finite.; `scale`: Scale factor; finite.; `std_y`: Standard uncertainty of `y`; one cell or one for each sample; not negative.; `std_blank`: Standard uncertainty of `blank`; one cell or one for each sample; not negative. | [`baseline_blank_u`](#baseline_blank_u) |
| `CONV.FIND_PEAKS_WORK_LEN` | `n`: Number of points; whole number. | [`find_peaks_work_len`](#find_peaks_work_len) |
| `CONV.FIND_PEAKS` | `x`: Axis values; finite; strictly increasing.; `y`: Curve values; same length as `x`; finite.; `min_height`: Lowest height to keep; leave empty or give text for no limit.; `min_prominence`: Lowest prominence to keep; not negative; empty or text for no limit.; `min_distance`: Smallest distance between kept peaks; not negative; empty or text for no limit.; `min_width`: Smallest width to keep; not negative; empty or text for no limit.; `width_fraction`: Fraction of the prominence below the top where the width is taken; above 0, at most 1; 0.5 is the half height. | [`find_peaks`](#find_peaks) |
| `CONV.PEAK_AREA` | `x`: Axis values; finite; strictly increasing.; `y`: Curve values; same length as `x`; finite.; `lo`: Start of the area; at least the first `x`, below `hi`.; `hi`: End of the area; at most the last `x`. | [`peak_area`](#peak_area) |
| `CONV.PEAK_AREA_BASELINE` | `x`: Axis values; finite; strictly increasing.; `y`: Curve values; same length as `x`; finite.; `lo`: Start of the area; at least the first `x`, below `hi`.; `hi`: End of the area; at most the last `x`. | [`peak_area_baseline`](#peak_area_baseline) |
| `CONV.PEAK_AREA_U` | `x`: Axis values; finite; strictly increasing.; `y`: Curve values; same length as `x`; finite.; `std_dev`: Standard uncertainty of `y`; one cell or one for each sample; not negative.; `lo`: Start of the area.; `hi`: End of the area. | [`peak_area_u`](#peak_area_u) |
| `CONV.PEAK_AREA_BASELINE_U` | `x`: Axis values; finite; strictly increasing.; `y`: Curve values; same length as `x`; finite.; `std_dev`: Standard uncertainty of `y`; one cell or one for each sample; not negative.; `lo`: Start of the area.; `hi`: End of the area. | [`peak_area_baseline_u`](#peak_area_baseline_u) |
| `CONV.PEAK_RESOLUTION` | `position_a`: Position of peak a.; `width_a`: Width of peak a; above 0.; `position_b`: Position of peak b.; `width_b`: Width of peak b; above 0. | [`peak_resolution`](#peak_resolution) |
| `CONV.PEAK_RESOLUTION_U` | `position_a`: Position of peak a.; `width_a`: Width of peak a; above 0.; `position_b`: Position of peak b.; `width_b`: Width of peak b; above 0.; `std_position`: Standard uncertainty of the two positions as two cells; not negative.; `std_width`: Standard uncertainty of the two widths as two cells; not negative. | [`peak_resolution_u`](#peak_resolution_u) |
| `CONV.NOISE_STD` | `y`: Curve values; at least 2; finite. | [`noise_std`](#noise_std) |
| `CONV.PEAK_SNR` | `prominence`: Prominence of the peak.; `noise`: Noise value; finite, above 0. | [`peak_snr`](#peak_snr) |
| `CONV.PEAK_SNR_U` | `prominence`: Prominence of the peak.; `noise`: Noise value; finite, above 0.; `std_prominence`: Standard uncertainty of the prominence; not negative.; `std_noise`: Standard uncertainty of the noise; not negative. | [`peak_snr_u`](#peak_snr_u) |

Finite positive regularization parameters are required for Wiener and Tikhonov.
Wiener and GCV observations have power-of-two length. Richardson-Lucy requires
finite nonnegative observations and kernel coefficients, with a positive kernel sum.
Cost estimates count real operations; they are a deterministic model, not timings.
A saturated wasm32 cost cannot be represented as an ordinary estimate and returns
`#NUM!`. The module allocates its own working buffers; worksheet users supply no
scratch or history ranges.

### Words used below

- A **sample** is one value in a list of measurements.
- A **signal** is an ordered list of samples.
- A **kernel** is a short list of weights that describes a filter or a pattern.
- A **filter** changes a signal with a chosen set of weights.
- **Convolution** applies the kernel at each position to combine nearby samples.
- **Correlation** measures how well a pattern matches a signal at each shift.
- **Deconvolution** estimates a signal before a known filter changed it.
- **Noise** is an unwanted change in a measurement.
- A **circular** signal repeats, so its end joins its start.
- A **buffer** is space that your program supplies to hold values.
- **Scratch** is a buffer used for temporary work; its final values have no specified meaning.
- **History** is a buffer that holds earlier input samples for the next call.
- A **block** is a group of samples processed in one step.
- A **complex number** has a real part and an imaginary part.
- A **conjugate** changes the sign of a complex number's imaginary part.
- A **magnitude** is a number's distance from zero.
- A **real number** has no imaginary part.
- A **floating-point number** stores an approximate real value with limited precision.
- **NaN** means that a floating-point value is not a number.
- A **finite** value is neither NaN nor positive or negative infinity.
- An **FFT**, or fast Fourier transform, separates a signal into frequency parts.
- **Frequency** says how often a change repeats.
- A **frequency bin** is one position in the transform's list of frequency parts.
- **Overlap-add** filters blocks with an FFT and adds their shared output parts.
- **Overlap-save** filters blocks with an FFT and discards their repeated output parts.
- A **FIR**, or finite impulse response filter, uses a fixed, finite list of weights.
- **Regularization** limits the effect of noise when a filter is undone.
- A **signal-to-noise power ratio** compares the wanted signal power with the unwanted noise power.
- A **noise-to-signal power ratio** compares the same powers in the opposite order.
- A **Wiener filter** undoes a circular filter with a supplied signal-to-noise estimate.
- **Tikhonov smoothing** limits unstable changes with a positive strength setting.
- **GCV**, or generalized cross-validation, gives a score to compare smoothing settings.
- **Richardson-Lucy** recovery repeatedly corrects a nonnegative signal estimate.
- A **row-major** grid stores each row's samples together, in row order.
- An **axis** selects rows or columns of a grid.
- A **power of two** is a whole number made by starting at 1 and repeatedly doubling it.
- A **rotation factor** is a complex weight used within a transform.
- A **residual** is the part left after an estimate is removed.
- A **gain** is a factor that changes a sample's size.
- **Overflow** occurs when a result is too large for its number type.

### `output_len`

**In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

**Call:** `=CONV.OUTPUT_LEN(nx,nk,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | samples | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295; at most nx for valid. | Kernel length in samples, integer 1..4294967295; at most nx for valid. |
| `mode` | numeric cell or constant | none | Mode code: 0 full, 1 same, 2 valid (unitless integer). | Mode code: 0 full, 1 same, 2 valid (unitless integer). |

**Result:** One numeric cell, in samples. Output length in samples.

**Errors:** `#NUM!`: Either length is zero, Valid has `nk > nx`, or the Full length exceeds the supported length limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.OUTPUT_LEN(4,2,0)
```

Printed:

```text
5
```

**Method:** It selects the requested output window with checked integer arithmetic.

### `fft_len`

**In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

**Call:** `=CONV.FFT_LEN(nx,nk)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | samples | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |

**Result:** One numeric cell, in samples. FFT length in samples, fitting wasm32 usize.

**Errors:** `#NUM!`: Either length is zero or the full length or its next power of two exceeds the supported length limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.FFT_LEN(4,2)
```

Printed:

```text
8
```

**Method:** It rounds the full output length up to a power of two.

### `fft_scratch_len`

**In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

**Call:** `=CONV.FFT_SCRATCH_LEN(nx,nk)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | samples | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |

**Result:** One numeric cell, in complex values. Scratch length in complex values, fitting wasm32 usize.

**Errors:** `#NUM!`: Either length is zero or the transform or work length exceeds the supported length limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.FFT_SCRATCH_LEN(4,2)
```

Printed:

```text
20
```

**Method:** It counts two transform buffers and their shared rotation factors.

### `oa_block_len`

**In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

**Call:** `=CONV.OA_BLOCK_LEN(nx,nk)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | samples | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |

**Result:** One numeric cell, in samples. FFT length in samples; uses fft_len if 8 nk or its power of two overflows.

**Errors:** `#NUM!`: Either length is zero or the full transform length exceeds the supported length limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.OA_BLOCK_LEN(4,2)
```

Printed:

```text
8
```

**Method:** It chooses a power-of-two transform length from the kernel size and full length.

### `oa_scratch_len`

**In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

**Call:** `=CONV.OA_SCRATCH_LEN(nx,nk)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | samples | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |

**Result:** One numeric cell, in complex values. Complex values, 2 N + N / 2.

**Errors:** `#NUM!`: Either length is zero or a required transform or work length exceeds the supported length limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.OA_SCRATCH_LEN(4,2)
```

Printed:

```text
20
```

**Method:** It counts the overlap-add transform buffers and rotation factors.

### `stream_scratch_len`

**In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

**Call:** `=CONV.STREAM_SCRATCH_LEN(nk,block)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |
| `block` | numeric cell or constant | samples | Block size in samples, integer 1..4294967295. | Block size in samples, integer 1..4294967295. |

**Result:** One numeric cell, in complex values. Complex values, 2 N + N / 2.

**Errors:** `#NUM!`: Either input is zero or a required length exceeds the supported length limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.STREAM_SCRATCH_LEN(2,2)
```

Printed:

```text
10
```

**Method:** It rounds the combined group and history length up and counts transform work space.

### `wiener_scratch_len`

**In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

**Call:** `=CONV.WIENER_SCRATCH_LEN(ny)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ny` | numeric cell or constant | samples | Signal length in samples, power of two in 1..4294967295. | Signal length in samples, power of two in 1..4294967295. |

**Result:** One numeric cell, in complex values. Complex values, 2 ny + ny / 2.

**Errors:** `#NUM!`: The length is zero, is not a power of two, or the work length exceeds the supported length limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.WIENER_SCRATCH_LEN(4)
```

Printed:

```text
10
```

**Method:** It counts two transform buffers and rotation factors.

### `circular_convolve`

**In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

**Call:** `=CONV.CIRCULAR_CONVOLVE(x,k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Kernel samples, length 1..x length. | Kernel samples, length 1..x length. Only numeric cells; omit blank and text cells. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column of x length, in sample product units.

**Errors:** `#NUM!`: A sample range is empty or the kernel exceeds the signal length. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CIRCULAR_CONVOLVE({1,2,3,4},{0.5,0.25})
```

Printed:

```text
1.5, 1.25, 2, 2.75
```

**Method:** It sums wrapped input positions in kernel order.

### `circular_convolve_2d`

**In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

**Call:** `=CONV.CIRCULAR_CONVOLVE_2D(x,rows,k,k_rows)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `rows` | numeric cell or constant | none | Signal rows, integer 1..4294967295 dividing x length. | Signal rows, integer 1..4294967295 dividing x length. |
| `k` | numeric range or array constant | V | Kernel samples; each dimension at most the signal dimension. | Kernel samples; each dimension at most the signal dimension. Only numeric cells; omit blank and text cells. |
| `k_rows` | numeric cell or constant | none | Kernel rows, integer 1..4294967295 dividing k length. | Kernel rows, integer 1..4294967295 dividing k length. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in row order, in sample product units.

**Errors:** `#NUM!`: A sample range is empty, a row count is zero or does not divide its sample count, or the kernel exceeds a signal dimension. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CIRCULAR_CONVOLVE_2D({1,2,3,4},2,{0.5,0.25},1)
```

Printed:

```text
1, 1.25, 2.5, 2.75
```

**Method:** It sums wrapped input positions in kernel order.

### `circular_correlate`

**In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

**Call:** `=CONV.CIRCULAR_CORRELATE(x,k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Kernel samples, length 1..x length. | Kernel samples, length 1..x length. Only numeric cells; omit blank and text cells. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column of x length, in sample product units.

**Errors:** `#NUM!`: A sample range is empty or the kernel exceeds the signal length. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CIRCULAR_CORRELATE({1,2,3,4},{0.5,0.25})
```

Printed:

```text
1, 1.75, 2.5, 2.25
```

**Method:** It sums wrapped input positions in kernel order with conjugated weights.

### `circular_correlate_2d`

**In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

**Call:** `=CONV.CIRCULAR_CORRELATE_2D(x,rows,k,k_rows)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `rows` | numeric cell or constant | none | Signal rows, integer 1..4294967295 dividing x length. | Signal rows, integer 1..4294967295 dividing x length. |
| `k` | numeric range or array constant | V | Kernel samples; each dimension at most the signal dimension. | Kernel samples; each dimension at most the signal dimension. Only numeric cells; omit blank and text cells. |
| `k_rows` | numeric cell or constant | none | Kernel rows, integer 1..4294967295 dividing k length. | Kernel rows, integer 1..4294967295 dividing k length. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in row order, in sample product units.

**Errors:** `#NUM!`: A sample range is empty, a row count is zero or does not divide its sample count, or the kernel exceeds a signal dimension. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CIRCULAR_CORRELATE_2D({1,2,3,4},2,{0.5,0.25},1)
```

Printed:

```text
1, 1.25, 2.5, 2.75
```

**Method:** It sums wrapped input positions in kernel order with conjugated weights.

### `convolve`

**In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

**Call:** `=CONV.CONVOLVE(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CONVOLVE({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.5, 1.25, 2, 2.75, 1
```

**Method:** It sums weighted input samples in increasing kernel order.

### `correlate`

**In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

**Call:** `=CONV.CORRELATE(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CORRELATE({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.25, 1, 1.75, 2.5, 2
```

**Method:** It uses direct sums with the reversed conjugate kernel.

### `fftconvolve`

**In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

**Call:** `=CONV.FFTCONVOLVE(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.FFTCONVOLVE({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.5, 1.25, 2, 2.75, 1
```

**Method:** It pads both inputs with zeros and uses FFT multiplication.

### `fftcorrelate`

**In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

**Call:** `=CONV.FFTCORRELATE(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.FFTCORRELATE({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.25, 1, 1.75, 2.5, 2
```

**Method:** It uses FFT multiplication with the reversed conjugate kernel.

### `oaconvolve`

**In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

**Call:** `=CONV.OACONVOLVE(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.OACONVOLVE({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.5, 1.25, 2, 2.75, 1
```

**Method:** It transforms blocks and adds their shared output parts.

### `oacorrelate`

**In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

**Call:** `=CONV.OACORRELATE(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.OACORRELATE({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.25, 1, 1.75, 2.5, 2
```

**Method:** It uses overlap-add with the reversed conjugate kernel.

### `convolve_auto`

**In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

**Call:** `=CONV.CONVOLVE_AUTO(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CONVOLVE_AUTO({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.5, 1.25, 2, 2.75, 1
```

**Method:** It chooses direct sums, FFT, or overlap-add from estimated operation counts.

### `correlate_auto`

**In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

**Call:** `=CONV.CORRELATE_AUTO(x,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in sample product units.

**Errors:** `#NUM!`: An input range is empty, a mode is outside 0 to 2, or mode 2 has a kernel longer than the signal. A required length can also exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CORRELATE_AUTO({1,2,3,4},{0.5,0.25},0)
```

Printed:

```text
0.25, 1, 1.75, 2.5, 2
```

**Method:** It chooses direct, FFT, or overlap-add correlation from estimated operation counts.

### `method_cost`

**In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

**Call:** `=CONV.METHOD_COST(method,nx,nk,complex)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | numeric cell or constant | none | Unitless code: 0 direct, 1 FFT, 2 overlap-add. | Unitless code: 0 direct, 1 FFT, 2 overlap-add. |
| `nx` | numeric cell or constant | samples | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |
| `complex` | numeric cell or constant | none | Unitless flag: 0 real, 1 complex. | Unitless flag: 0 real, 1 complex. |

**Result:** One numeric cell, in none. Real operation count; counts above 4294967295 give a numeric error.

**Errors:** `#NUM!`: A length is zero, a code is outside its stated range, a required transform is too large, or the cost exceeds 4294967294. Use smaller lengths or a different method. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.METHOD_COST(0,4,2,0)
```

Printed:

```text
16
```

**Method:** It counts operations with a fixed cost model.

### `choose_method`

**In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

**Call:** `=CONV.CHOOSE_METHOD(nx,nk,complex,finite)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | samples | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | samples | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |
| `complex` | numeric cell or constant | none | Unitless flag: 0 real, 1 complex. | Unitless flag: 0 real, 1 complex. |
| `finite` | numeric cell or constant | none | Unitless flag: 0 non-finite (chooses direct), 1 finite. | Unitless flag: 0 non-finite (chooses direct), 1 finite. |

**Result:** One numeric cell, in none. Unitless method code: 0 direct, 1 FFT, 2 overlap-add.

**Errors:** `#NUM!`: A length is zero or a flag is outside 0 to 1. Use positive lengths and valid flags. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CHOOSE_METHOD(4,2,0,1)
```

Printed:

```text
0
```

**Method:** It compares fixed operation estimates and chooses the least cost.

### `convolve_batch`

**In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

**Call:** `=CONV.CONVOLVE_BATCH(x,lens,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `lens` | numeric range or array constant | samples | Signal lengths in samples, positive 32-bit integers summing to x length. | Signal lengths in samples, positive 32-bit integers summing to x length. Each entry is a whole number from 1 to 4294967295. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Concatenated column in sample product units.

**Errors:** `#NUM!`: A sample range is empty, a record length is not positive, the record lengths do not sum to the sample count, or mode 2 has a kernel longer than a record. A required length can exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CONVOLVE_BATCH({1,2,3,4},{2,2},{0.5,0.25},0)
```

Printed:

```text
0.5, 1.25, 0.5, 1.5, 2.75, 1
```

**Method:** It applies automatic convolution separately to each record or lane.

### `convolve_axis`

**In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

**Call:** `=CONV.CONVOLVE_AXIS(x,shape,axis,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `shape` | numeric range or array constant | samples | Two positive 32-bit dimensions in samples, product equal to x length. | Two positive 32-bit dimensions in samples, product equal to x length. Each entry is a whole number from 1 to 4294967295. |
| `axis` | numeric cell or constant | none | Unitless axis code: 0 rows, 1 columns. | Unitless axis code: 0 rows, 1 columns. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in row order, in sample product units.

**Errors:** `#NUM!`: A sample range is empty, shape does not have two positive whole dimensions, their product differs from the sample count, axis is outside 0 to 1, or mode 2 has a kernel longer than a lane. A required length can exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CONVOLVE_AXIS({1,2,3,4},{2,2},1,{0.5,0.25},0)
```

Printed:

```text
0.5, 1.25, 0.5, 1.5, 2.75, 1
```

**Method:** It applies automatic convolution separately to each record or lane.

### `correlate_batch`

**In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

**Call:** `=CONV.CORRELATE_BATCH(x,lens,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `lens` | numeric range or array constant | samples | Signal lengths in samples, positive 32-bit integers summing to x length. | Signal lengths in samples, positive 32-bit integers summing to x length. Each entry is a whole number from 1 to 4294967295. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Concatenated column in sample product units.

**Errors:** `#NUM!`: A sample range is empty, a record length is not positive, the record lengths do not sum to the sample count, or mode 2 has a kernel longer than a record. A required length can exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CORRELATE_BATCH({1,2,3,4},{2,2},{0.5,0.25},0)
```

Printed:

```text
0.25, 1, 1, 0.75, 2.5, 2
```

**Method:** It applies automatic correlation separately to each record or lane.

### `correlate_axis`

**In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

**Call:** `=CONV.CORRELATE_AXIS(x,shape,axis,k,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `shape` | numeric range or array constant | samples | Two positive 32-bit dimensions in samples, product equal to x length. | Two positive 32-bit dimensions in samples, product equal to x length. Each entry is a whole number from 1 to 4294967295. |
| `axis` | numeric cell or constant | none | Unitless axis code: 0 rows, 1 columns. | Unitless axis code: 0 rows, 1 columns. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column in row order, in sample product units.

**Errors:** `#NUM!`: A sample range is empty, shape does not have two positive whole dimensions, their product differs from the sample count, axis is outside 0 to 1, or mode 2 has a kernel longer than a lane. A required length can exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.CORRELATE_AXIS({1,2,3,4},{2,2},1,{0.5,0.25},0)
```

Printed:

```text
0.25, 1, 1, 0.75, 2.5, 2
```

**Method:** It applies automatic correlation separately to each record or lane.

### `overlap_save`

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Call:** `=CONV.OVERLAP_SAVE(x,k,block)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `block` | numeric cell or constant | samples | Block size in samples, integer 1..4294967295. | Block size in samples, integer 1..4294967295. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column of nx + nk - 1 samples, in sample product units.

**Errors:** `#NUM!`: A sample range is empty or a required length exceeds the supported limit. The block size must be a positive whole number. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.OVERLAP_SAVE({1,2,3,4},{0.5,0.25},2)
```

Printed:

```text
0.5, 1.25, 2, 2.75, 1
```

**Method:** It constructs a transform stream filter, processes the input, and flushes the tail.

### `direct_fir`

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Call:** `=CONV.DIRECT_FIR(x,k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, 64-bit numbers. | Nonempty signal samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, 64-bit numbers. | Nonempty kernel samples in row order, 64-bit numbers. Only numeric cells; omit blank and text cells. |

**Result:** A numeric spill column (a spill row with the XLL), in U·V. Column of nx + nk - 1 samples, in sample product units.

**Errors:** `#NUM!`: A sample range is empty or a required length exceeds the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.DIRECT_FIR({1,2,3,4},{0.5,0.25})
```

Printed:

```text
0.5, 1.25, 2, 2.75, 1
```

**Method:** It constructs a direct stream filter, processes the input, and flushes the tail.

### `wiener_deconvolve`

**In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

**Call:** `=CONV.WIENER_DECONVOLVE(y,k,snr)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | U | Observed samples, nonempty power-of-two length, in row order. | Observed samples, nonempty power-of-two length, in row order. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | none | Kernel samples, length 1..y length. | Kernel samples, length 1..y length. Only numeric cells; omit blank and text cells. |
| `snr` | numeric cell or constant | none | Signal-to-noise ratio, finite and positive, unitless. | Signal-to-noise ratio, finite and positive, unitless. |

**Result:** A numeric spill column (a spill row with the XLL), in U. Estimated sample column.

**Errors:** `#NUM!`: The observations do not have a nonzero power-of-two length, the kernel is empty or longer than the observations, or a required length exceeds the supported limit. The ratio or strength must be finite and positive. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.WIENER_DECONVOLVE({1,2,3,4},{0.5,0.25},1)
```

Printed:

```text
0.510924369748, 1.12717086835, 1.65378151261, 1.5081232493
```

**Method:** It applies a Wiener filter in frequency space with the reciprocal of `snr` as noise strength.

### `wiener_deconvolve_nsr`

**In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

**Call:** `=CONV.WIENER_DECONVOLVE_NSR(y,k,nsr)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | U | Observed samples, nonempty power-of-two length, in row order. | Observed samples, nonempty power-of-two length, in row order. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | none | Kernel samples, length 1..y length. | Kernel samples, length 1..y length. Only numeric cells; omit blank and text cells. |
| `nsr` | numeric range or array constant | none | Unitless finite positive ratios, exactly y length. | Unitless finite positive ratios, exactly y length. |

**Result:** A numeric spill column (a spill row with the XLL), in U. Estimated sample column.

**Errors:** `#NUM!`: The observations do not have a nonzero power-of-two length, the kernel is empty or longer than the observations, or a required length exceeds the supported limit. The ratio or strength must be finite and positive. The ratio range must have one value per observation. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.WIENER_DECONVOLVE_NSR({1,2,3,4},{0.5,0.25},{1,1,1,1})
```

Printed:

```text
0.510924369748, 1.12717086835, 1.65378151261, 1.5081232493
```

**Method:** It applies a Wiener filter with one noise strength per frequency bin.

### `tikhonov_gcv`

**In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

**Call:** `=CONV.TIKHONOV_GCV(y,k,lambda)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | U | Observed samples, nonempty power-of-two length, in row order. | Observed samples, nonempty power-of-two length, in row order. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | none | Kernel samples, length 1..y length. | Kernel samples, length 1..y length. Only numeric cells; omit blank and text cells. |
| `lambda` | numeric cell or constant | squared kernel units (none for a unitless kernel) | Regularization parameter, finite and positive, in squared kernel units. | Regularization parameter, finite and positive, in squared kernel units. |

**Result:** One numeric cell, in squared observation units (U²). GCV score in squared observed sample units.

**Errors:** `#NUM!`: The observations do not have a nonzero power-of-two length, the kernel is empty or longer than the observations, or a required length exceeds the supported limit. The ratio or strength must be finite and positive. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.TIKHONOV_GCV({1,2,3,4},{0.5,0.25},1)
```

Printed:

```text
5.57946066169
```

**Method:** It transforms the inputs and sums residual weights in frequency order to compute a GCV score.

### `richardson_lucy`

**In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

**Call:** `=CONV.RICHARDSON_LUCY(y,k,iterations)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | U | Nonempty finite nonnegative observed samples in row order. | Nonempty finite nonnegative observed samples in row order. Only numeric cells; omit blank and text cells. |
| `k` | numeric range or array constant | none | Finite nonnegative kernel, positive sum, length 1..y length. | Finite nonnegative kernel, positive sum, length 1..y length. Only numeric cells; omit blank and text cells. |
| `iterations` | numeric cell or constant | none | Iteration count, unitless integer 1..4294967295. | Iteration count, unitless integer 1..4294967295. |

**Result:** A numeric spill column (a spill row with the XLL), in U. Estimated sample column.

**Errors:** `#NUM!`: A sample is negative or not finite, an input is empty, the kernel is longer than the observations, the kernel sum is not positive, or the iteration count is not a positive whole number. A work length can exceed the supported limit. Correct the input that breaks the limits above. Whole-number parameters must fit 0 to 4294967295 and their narrower ranges in the table. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numeric cells, then report an internal failure if it persists. The XLL reports nonnumeric cells as `#NUM!`. A spill blocked by other cells gives Excel's `#SPILL!`; clear the destination cells.

**Example:**

```excel
=CONV.RICHARDSON_LUCY({1,2,3,4},{0.5,0.25},2)
```

Printed:

```text
0.560804034922, 2.51063507893, 3.49307248015, 3.435488406
```

**Method:** It starts with the observations and repeats direct circular filtering with corrections made by multiplication.

Not in this language: OverlapSave::new, OverlapSave::process, OverlapSave::flush, DirectFir::new, DirectFir::process, DirectFir::flush, Complex::new, Complex::conj, Complex::scale, Complex::norm_sqr, Complex::abs, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::sqrt, Float::hypot, Float::is_finite, Sample::conj, Sample::to_complex, Sample::from_complex, Sample::scale, Sample::modulus, Sample::is_finite, convolve_u, correlate_u, fftconvolve_u, fftcorrelate_u, oaconvolve_u, oacorrelate_u, circular_convolve_u, circular_correlate_u, u_work_len, wiener_deconvolve_u, wiener_deconvolve_nsr_u, tikhonov_gcv_u

### `convolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Uncertainty:** Every `std_dev` cell is a finite non-negative standard uncertainty of the matching sample, in the units of that sample, and a single cell is repeated for every sample. Sample errors are independent. Linear functions propagate them exactly; nonlinear functions (Wiener, GCV and L-curve) propagate by first-derivative (linear) propagation. A negative, non-finite or wrongly sized `std_dev` gives `#NUM!` with a message naming `std_dev`. Zero uncertainties give zero output uncertainties.

**Call:** `=CONV.CONVOLVE_U(x,k,mode,std_dev,std_dev_k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, IEEE doubles. | Nonempty signal samples in row order, IEEE doubles. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, IEEE doubles. | Nonempty kernel samples in row order, IEEE doubles. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |
| `std_dev` | numeric range or array constant | U (same as the signal) | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. |
| `std_dev_k` | numeric range or array constant | V (same as the kernel) | Kernel standard uncertainty: one number or one per sample; use 0 for none. | Kernel standard uncertainty: one number or one per sample; use 0 for none. |

**Result:** A numeric spill column of value and standard-uncertainty pairs (value then uncertainty, row by row; the first cell of an L-curve result pair is the chosen lambda), in the units of the plain function. The values have the same bits as the call without uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.CONVOLVE_U({1,2,3,4},{0.5,0.25},0,{0.1,0.1,0.1,0.1},{0.01,0.01})
```

Printed:

```text
0.5, 0.051, 1.25, 0.0602245796997, 2, 0.0665357047006, 2.75, 0.0750133321484, 1, 0.0471805044483
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `correlate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Uncertainty:** Every `std_dev` cell is a finite non-negative standard uncertainty of the matching sample, in the units of that sample, and a single cell is repeated for every sample. Sample errors are independent. Linear functions propagate them exactly; nonlinear functions (Wiener, GCV and L-curve) propagate by first-derivative (linear) propagation. A negative, non-finite or wrongly sized `std_dev` gives `#NUM!` with a message naming `std_dev`. Zero uncertainties give zero output uncertainties.

**Call:** `=CONV.CORRELATE_U(x,k,mode,std_dev,std_dev_k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, IEEE doubles. | Nonempty signal samples in row order, IEEE doubles. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, IEEE doubles. | Nonempty kernel samples in row order, IEEE doubles. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |
| `std_dev` | numeric range or array constant | U (same as the signal) | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. |
| `std_dev_k` | numeric range or array constant | V (same as the kernel) | Kernel standard uncertainty: one number or one per sample; use 0 for none. | Kernel standard uncertainty: one number or one per sample; use 0 for none. |

**Result:** A numeric spill column of value and standard-uncertainty pairs (value then uncertainty, row by row; the first cell of an L-curve result pair is the chosen lambda), in the units of the plain function. The values have the same bits as the call without uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.CORRELATE_U({1,2,3,4},{0.5,0.25},0,{0.1,0.1,0.1,0.1},{0.01,0.01})
```

Printed:

```text
0.25, 0.0269443871706, 1, 0.0602245796997, 1.75, 0.0665357047006, 2.5, 0.0750133321484, 2, 0.0640390505863
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `fftconvolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Uncertainty:** Every `std_dev` cell is a finite non-negative standard uncertainty of the matching sample, in the units of that sample, and a single cell is repeated for every sample. Sample errors are independent. Linear functions propagate them exactly; nonlinear functions (Wiener, GCV and L-curve) propagate by first-derivative (linear) propagation. A negative, non-finite or wrongly sized `std_dev` gives `#NUM!` with a message naming `std_dev`. Zero uncertainties give zero output uncertainties.

**Call:** `=CONV.FFTCONVOLVE_U(x,k,mode,std_dev,std_dev_k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, IEEE doubles. | Nonempty signal samples in row order, IEEE doubles. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, IEEE doubles. | Nonempty kernel samples in row order, IEEE doubles. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |
| `std_dev` | numeric range or array constant | U (same as the signal) | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. |
| `std_dev_k` | numeric range or array constant | V (same as the kernel) | Kernel standard uncertainty: one number or one per sample; use 0 for none. | Kernel standard uncertainty: one number or one per sample; use 0 for none. |

**Result:** A numeric spill column of value and standard-uncertainty pairs (value then uncertainty, row by row; the first cell of an L-curve result pair is the chosen lambda), in the units of the plain function. The values have the same bits as the call without uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.FFTCONVOLVE_U({1,2,3,4},{0.5,0.25},0,{0.1,0.1,0.1,0.1},{0.01,0.01})
```

Printed:

```text
0.5, 0.051, 1.25, 0.0602245796997, 2, 0.0665357047006, 2.75, 0.0750133321484, 1, 0.0471805044483
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `fftcorrelate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Uncertainty:** Every `std_dev` cell is a finite non-negative standard uncertainty of the matching sample, in the units of that sample, and a single cell is repeated for every sample. Sample errors are independent. Linear functions propagate them exactly; nonlinear functions (Wiener, GCV and L-curve) propagate by first-derivative (linear) propagation. A negative, non-finite or wrongly sized `std_dev` gives `#NUM!` with a message naming `std_dev`. Zero uncertainties give zero output uncertainties.

**Call:** `=CONV.FFTCORRELATE_U(x,k,mode,std_dev,std_dev_k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, IEEE doubles. | Nonempty signal samples in row order, IEEE doubles. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, IEEE doubles. | Nonempty kernel samples in row order, IEEE doubles. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |
| `std_dev` | numeric range or array constant | U (same as the signal) | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. |
| `std_dev_k` | numeric range or array constant | V (same as the kernel) | Kernel standard uncertainty: one number or one per sample; use 0 for none. | Kernel standard uncertainty: one number or one per sample; use 0 for none. |

**Result:** A numeric spill column of value and standard-uncertainty pairs (value then uncertainty, row by row; the first cell of an L-curve result pair is the chosen lambda), in the units of the plain function. The values have the same bits as the call without uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.FFTCORRELATE_U({1,2,3,4},{0.5,0.25},0,{0.1,0.1,0.1,0.1},{0.01,0.01})
```

Printed:

```text
0.25, 0.0269443871706, 1, 0.0602245796997, 1.75, 0.0665357047006, 2.5, 0.0750133321484, 2, 0.0640390505863
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `oaconvolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Uncertainty:** Every `std_dev` cell is a finite non-negative standard uncertainty of the matching sample, in the units of that sample, and a single cell is repeated for every sample. Sample errors are independent. Linear functions propagate them exactly; nonlinear functions (Wiener, GCV and L-curve) propagate by first-derivative (linear) propagation. A negative, non-finite or wrongly sized `std_dev` gives `#NUM!` with a message naming `std_dev`. Zero uncertainties give zero output uncertainties.

**Call:** `=CONV.OACONVOLVE_U(x,k,mode,std_dev,std_dev_k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, IEEE doubles. | Nonempty signal samples in row order, IEEE doubles. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, IEEE doubles. | Nonempty kernel samples in row order, IEEE doubles. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |
| `std_dev` | numeric range or array constant | U (same as the signal) | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. |
| `std_dev_k` | numeric range or array constant | V (same as the kernel) | Kernel standard uncertainty: one number or one per sample; use 0 for none. | Kernel standard uncertainty: one number or one per sample; use 0 for none. |

**Result:** A numeric spill column of value and standard-uncertainty pairs (value then uncertainty, row by row; the first cell of an L-curve result pair is the chosen lambda), in the units of the plain function. The values have the same bits as the call without uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.OACONVOLVE_U({1,2,3,4},{0.5,0.25},0,{0.1,0.1,0.1,0.1},{0.01,0.01})
```

Printed:

```text
0.5, 0.051, 1.25, 0.0602245796997, 2, 0.0665357047006, 2.75, 0.0750133321484, 1, 0.0471805044483
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `oacorrelate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Uncertainty:** Every `std_dev` cell is a finite non-negative standard uncertainty of the matching sample, in the units of that sample, and a single cell is repeated for every sample. Sample errors are independent. Linear functions propagate them exactly; nonlinear functions (Wiener, GCV and L-curve) propagate by first-derivative (linear) propagation. A negative, non-finite or wrongly sized `std_dev` gives `#NUM!` with a message naming `std_dev`. Zero uncertainties give zero output uncertainties.

**Call:** `=CONV.OACORRELATE_U(x,k,mode,std_dev,std_dev_k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, IEEE doubles. | Nonempty signal samples in row order, IEEE doubles. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row order, IEEE doubles. | Nonempty kernel samples in row order, IEEE doubles. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. | Unitless code: 0 full, 1 same, 2 valid; k no longer than signal for valid. |
| `std_dev` | numeric range or array constant | U (same as the signal) | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. |
| `std_dev_k` | numeric range or array constant | V (same as the kernel) | Kernel standard uncertainty: one number or one per sample; use 0 for none. | Kernel standard uncertainty: one number or one per sample; use 0 for none. |

**Result:** A numeric spill column of value and standard-uncertainty pairs (value then uncertainty, row by row; the first cell of an L-curve result pair is the chosen lambda), in the units of the plain function. The values have the same bits as the call without uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.OACORRELATE_U({1,2,3,4},{0.5,0.25},0,{0.1,0.1,0.1,0.1},{0.01,0.01})
```

Printed:

```text
0.25, 0.0269443871706, 1, 0.0602245796997, 1.75, 0.0665357047006, 2.5, 0.0750133321484, 2, 0.0640390505863
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `circular_convolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Uncertainty:** Every `std_dev` cell is a finite non-negative standard uncertainty of the matching sample, in the units of that sample, and a single cell is repeated for every sample. Sample errors are independent. Linear functions propagate them exactly; nonlinear functions (Wiener, GCV and L-curve) propagate by first-derivative (linear) propagation. A negative, non-finite or wrongly sized `std_dev` gives `#NUM!` with a message naming `std_dev`. Zero uncertainties give zero output uncertainties.

**Call:** `=CONV.CIRCULAR_CONVOLVE_U(x,k,std_dev,std_dev_k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, IEEE doubles. | Nonempty signal samples in row order, IEEE doubles. |
| `k` | numeric range or array constant | V | Kernel samples, length 1..x length. | Kernel samples, length 1..x length. |
| `std_dev` | numeric range or array constant | U (same as the signal) | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. |
| `std_dev_k` | numeric range or array constant | V (same as the kernel) | Kernel standard uncertainty: one number or one per sample; use 0 for none. | Kernel standard uncertainty: one number or one per sample; use 0 for none. |

**Result:** A numeric spill column of value and standard-uncertainty pairs (value then uncertainty, row by row; the first cell of an L-curve result pair is the chosen lambda), in the units of the plain function. The values have the same bits as the call without uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.CIRCULAR_CONVOLVE_U({1,2,3,4},{1,1},{0.1,0.1,0.1,0.1},{0.01,0.01})
```

Printed:

```text
5, 0.147315986912, 3, 0.143185194765, 5, 0.14595204692, 7, 0.150006666519
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `circular_correlate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Uncertainty:** Every `std_dev` cell is a finite non-negative standard uncertainty of the matching sample, in the units of that sample, and a single cell is repeated for every sample. Sample errors are independent. Linear functions propagate them exactly; nonlinear functions (Wiener, GCV and L-curve) propagate by first-derivative (linear) propagation. A negative, non-finite or wrongly sized `std_dev` gives `#NUM!` with a message naming `std_dev`. Zero uncertainties give zero output uncertainties.

**Call:** `=CONV.CIRCULAR_CORRELATE_U(x,k,std_dev,std_dev_k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row order, IEEE doubles. | Nonempty signal samples in row order, IEEE doubles. |
| `k` | numeric range or array constant | V | Kernel samples, length 1..x length. | Kernel samples, length 1..x length. |
| `std_dev` | numeric range or array constant | U (same as the signal) | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. |
| `std_dev_k` | numeric range or array constant | V (same as the kernel) | Kernel standard uncertainty: one number or one per sample; use 0 for none. | Kernel standard uncertainty: one number or one per sample; use 0 for none. |

**Result:** A numeric spill column of value and standard-uncertainty pairs (value then uncertainty, row by row; the first cell of an L-curve result pair is the chosen lambda), in the units of the plain function. The values have the same bits as the call without uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.CIRCULAR_CORRELATE_U({1,2,3,4},{1,1},{0.1,0.1,0.1,0.1},{0.01,0.01})
```

Printed:

```text
3, 0.143185194765, 5, 0.14595204692, 7, 0.150006666519, 5, 0.147315986912
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `wiener_deconvolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Uncertainty:** Every `std_dev` cell is a finite non-negative standard uncertainty of the matching sample, in the units of that sample, and a single cell is repeated for every sample. Sample errors are independent. Linear functions propagate them exactly; nonlinear functions (Wiener, GCV and L-curve) propagate by first-derivative (linear) propagation. A negative, non-finite or wrongly sized `std_dev` gives `#NUM!` with a message naming `std_dev`. Zero uncertainties give zero output uncertainties.

**Call:** `=CONV.WIENER_DECONVOLVE_U(y,k,snr,std_dev)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | U | Observed samples, nonempty power-of-two length, in row order. | Observed samples, nonempty power-of-two length, in row order. |
| `k` | numeric range or array constant | V | Kernel samples, length 1..y length. | Kernel samples, length 1..y length. |
| `snr` | numeric cell or constant | none | Signal-to-noise ratio, finite and positive, unitless. | Signal-to-noise ratio, finite and positive, unitless. |
| `std_dev` | numeric range or array constant | U (same as the signal) | Observed standard uncertainty: one number or one per sample, finite, not negative, sample units. | Observed standard uncertainty: one number or one per sample, finite, not negative, sample units. |

**Result:** A numeric spill column of value and standard-uncertainty pairs (value then uncertainty, row by row; the first cell of an L-curve result pair is the chosen lambda), in the units of the plain function. The values have the same bits as the call without uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.WIENER_DECONVOLVE_U({1,2,3,4},{1,0.5},10,{0.1,0.1,0.1,0.1})
```

Printed:

```text
-0.229652144546, 0.0977238790272, 1.93966002477, 0.0977238790272, 1.99257007768, 0.0977238790272, 2.68040076551, 0.0977238790272
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `wiener_deconvolve_nsr_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Uncertainty:** Every `std_dev` cell is a finite non-negative standard uncertainty of the matching sample, in the units of that sample, and a single cell is repeated for every sample. Sample errors are independent. Linear functions propagate them exactly; nonlinear functions (Wiener, GCV and L-curve) propagate by first-derivative (linear) propagation. A negative, non-finite or wrongly sized `std_dev` gives `#NUM!` with a message naming `std_dev`. Zero uncertainties give zero output uncertainties.

**Call:** `=CONV.WIENER_DECONVOLVE_NSR_U(y,k,nsr,std_dev)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | U | Observed samples, nonempty power-of-two length, in row order. | Observed samples, nonempty power-of-two length, in row order. |
| `k` | numeric range or array constant | V | Kernel samples, length 1..y length. | Kernel samples, length 1..y length. |
| `nsr` | numeric range or array constant | none | Unitless finite positive ratios, exactly y length. | Unitless finite positive ratios, exactly y length. |
| `std_dev` | numeric range or array constant | U (same as the signal) | Observed standard uncertainty: one number or one per sample, finite, not negative, sample units. | Observed standard uncertainty: one number or one per sample, finite, not negative, sample units. |

**Result:** A numeric spill column of value and standard-uncertainty pairs (value then uncertainty, row by row; the first cell of an L-curve result pair is the chosen lambda), in the units of the plain function. The values have the same bits as the call without uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.WIENER_DECONVOLVE_NSR_U({1,2,3,4},{1,0.5},{0.1,0.1,0.1,0.1},{0.1,0.1,0.1,0.1})
```

Printed:

```text
-0.229652144546, 0.0977238790272, 1.93966002477, 0.0977238790272, 1.99257007768, 0.0977238790272, 2.68040076551, 0.0977238790272
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `tikhonov_gcv_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Uncertainty:** Every `std_dev` cell is a finite non-negative standard uncertainty of the matching sample, in the units of that sample, and a single cell is repeated for every sample. Sample errors are independent. Linear functions propagate them exactly; nonlinear functions (Wiener, GCV and L-curve) propagate by first-derivative (linear) propagation. A negative, non-finite or wrongly sized `std_dev` gives `#NUM!` with a message naming `std_dev`. Zero uncertainties give zero output uncertainties.

**Call:** `=CONV.TIKHONOV_GCV_U(y,k,lambda,std_dev)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | U | Observed samples, nonempty power-of-two length, in row order. | Observed samples, nonempty power-of-two length, in row order. |
| `k` | numeric range or array constant | V | Kernel samples, length 1..y length. | Kernel samples, length 1..y length. |
| `lambda` | numeric cell or constant | V² | Regularization parameter, finite and positive, in squared kernel units. | Regularization parameter, finite and positive, in squared kernel units. |
| `std_dev` | numeric range or array constant | U (same as the signal) | Observed standard uncertainty: one number or one per sample, finite, not negative, sample units. | Observed standard uncertainty: one number or one per sample, finite, not negative, sample units. |

**Result:** A numeric spill column of value and standard-uncertainty pairs (value then uncertainty, row by row; the first cell of an L-curve result pair is the chosen lambda), in the units of the plain function. The values have the same bits as the call without uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.TIKHONOV_GCV_U({1,2,3,4},{1,0.5},0.1,{0.1,0.1,0.1,0.1})
```

Printed:

```text
2.62323069171, 0.292064694315
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `tikhonov_lcurve`

**In plain words:** Estimates a record before a known filter blurred it, and picks the smoothing strength itself. Use it when you have no good value for the strength.

**Uncertainty:** Every `std_dev` cell is a finite non-negative standard uncertainty of the matching sample, in the units of that sample, and a single cell is repeated for every sample. Sample errors are independent. Linear functions propagate them exactly; nonlinear functions (Wiener, GCV and L-curve) propagate by first-derivative (linear) propagation. A negative, non-finite or wrongly sized `std_dev` gives `#NUM!` with a message naming `std_dev`. Zero uncertainties give zero output uncertainties.

**Call:** `=CONV.TIKHONOV_LCURVE(y,k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | U | Observed samples, nonempty power-of-two length, in row order. | Observed samples, nonempty power-of-two length, in row order. |
| `k` | numeric range or array constant | V | Kernel samples, length 1..y length. | Kernel samples, length 1..y length. |

**Result:** A numeric spill column in sample product units (an L-curve call returns the chosen lambda first, then the estimate).

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.TIKHONOV_LCURVE({1,2,4,8,6,3,2,1},{0.5,0.3,0.2})
```

Printed:

```text
1.58489319246e-14, 0.611432384342, 3.49918446026, 5.65591637011, 11.2067763938, 3.01356761566, -0.290851126927, 2.96908362989, 0.334890272835
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `tikhonov_lcurve_u`

**In plain words:** Does the same as `tikhonov_lcurve` and also tells you how uncertain each estimated sample is. Use it when each observation has a known uncertainty.

**Uncertainty:** Every `std_dev` cell is a finite non-negative standard uncertainty of the matching sample, in the units of that sample, and a single cell is repeated for every sample. Sample errors are independent. Linear functions propagate them exactly; nonlinear functions (Wiener, GCV and L-curve) propagate by first-derivative (linear) propagation. A negative, non-finite or wrongly sized `std_dev` gives `#NUM!` with a message naming `std_dev`. Zero uncertainties give zero output uncertainties.

**Call:** `=CONV.TIKHONOV_LCURVE_U(y,k,std_dev)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | U | Observed samples, nonempty power-of-two length, in row order. | Observed samples, nonempty power-of-two length, in row order. |
| `k` | numeric range or array constant | V | Kernel samples, length 1..y length. | Kernel samples, length 1..y length. |
| `std_dev` | numeric range or array constant | U (same as the signal) | Observed standard uncertainty: one number or one per sample, finite, not negative, sample units. | Observed standard uncertainty: one number or one per sample, finite, not negative, sample units. |

**Result:** A numeric spill column of value and standard-uncertainty pairs (value then uncertainty, row by row; the first cell of an L-curve result pair is the chosen lambda), in the units of the plain function. The values have the same bits as the call without uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.TIKHONOV_LCURVE_U({1,2,4,8,6,3,2,1},{0.5,0.3,0.2},{0.1,0.1,0.1,0.1,0.1,0.1,0.1,0.1})
```

Printed:

```text
1.58489319246e-14, 0, 0.611432384342, 0.238241931805, 3.49918446026, 0.238241931805, 5.65591637011, 0.238241931805, 11.2067763938, 0.238241931805, 3.01356761566, 0.238241931805, -0.290851126927, 0.238241931805, 2.96908362989, 0.238241931805, 0.334890272835, 0.238241931805
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `convolve_3d`

**In plain words:** Filters a block of values in three directions. Use it for a volume of measurements.

**Call:** `=CONV.CONVOLVE_3D(x,shape,k,k_shape,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row-major order, IEEE doubles. | Nonempty signal samples in row-major order, IEEE doubles. |
| `shape` | numeric range or array constant | none | Three signal dimensions in samples, product equal to x length. | Three signal dimensions in samples, product equal to x length. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row-major order, IEEE doubles. | Nonempty kernel samples in row-major order, IEEE doubles. |
| `k_shape` | numeric range or array constant | none | Three kernel dimensions in samples, product equal to k length. | Three kernel dimensions in samples, product equal to k length. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid. | Unitless code: 0 full, 1 same, 2 valid. |

**Result:** A numeric spill column in sample product units (an L-curve call returns the chosen lambda first, then the estimate).

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.CONVOLVE_3D({1,2,3,4,5,6,7,8},{2,2,2},{1,-1},{1,2,1},0)
```

Printed:

```text
1, 2, 2, 2, -3, -4, 5, 6, 2, 2, -7, -8
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `convolve_3d_u`

**In plain words:** Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when each sample has a known uncertainty.

**Uncertainty:** Every `std_dev` cell is a finite non-negative standard uncertainty of the matching sample, in the units of that sample, and a single cell is repeated for every sample. Sample errors are independent. Linear functions propagate them exactly; nonlinear functions (Wiener, GCV and L-curve) propagate by first-derivative (linear) propagation. A negative, non-finite or wrongly sized `std_dev` gives `#NUM!` with a message naming `std_dev`. Zero uncertainties give zero output uncertainties.

**Call:** `=CONV.CONVOLVE_3D_U(x,shape,k,k_shape,mode,std_dev,std_dev_k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row-major order, IEEE doubles. | Nonempty signal samples in row-major order, IEEE doubles. |
| `shape` | numeric range or array constant | none | Three signal dimensions in samples, product equal to x length. | Three signal dimensions in samples, product equal to x length. |
| `k` | numeric range or array constant | V | Nonempty kernel samples in row-major order, IEEE doubles. | Nonempty kernel samples in row-major order, IEEE doubles. |
| `k_shape` | numeric range or array constant | none | Three kernel dimensions in samples, product equal to k length. | Three kernel dimensions in samples, product equal to k length. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid. | Unitless code: 0 full, 1 same, 2 valid. |
| `std_dev` | numeric range or array constant | U (same as the signal) | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. | Signal standard uncertainty: one number or one per sample, finite, not negative, sample units. |
| `std_dev_k` | numeric range or array constant | V (same as the kernel) | Kernel standard uncertainty: one number or one per sample; use 0 for none. | Kernel standard uncertainty: one number or one per sample; use 0 for none. |

**Result:** A numeric spill column of value and standard-uncertainty pairs (value then uncertainty, row by row; the first cell of an L-curve result pair is the chosen lambda), in the units of the plain function. The values have the same bits as the call without uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.CONVOLVE_3D_U({1,2,3,4,5,6,7,8},{2,2,2},{1,-1},{1,2,1},0,{0.1,0.1,0.1,0.1,0.1,0.1,0.1,0.1},{0.01,0.01})
```

Printed:

```text
1, 0.100503731274, 2, 0.101985293057, 2, 0.144920667953, 2, 0.148330711587, -3, 0.104407854111, -4, 0.107707938426, 5, 0.111807870922, 6, 0.116623325283, 2, 0.165535494683, 2, 0.173210854163, -7, 0.122069652248, -8, 0.128066389033
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `circular_convolve_3d`

**In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

**Call:** `=CONV.CIRCULAR_CONVOLVE_3D(x,shape,k,k_shape)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty signal samples in row-major order, IEEE doubles. | Nonempty signal samples in row-major order, IEEE doubles. |
| `shape` | numeric range or array constant | none | Three signal dimensions in samples, product equal to x length. | Three signal dimensions in samples, product equal to x length. |
| `k` | numeric range or array constant | V | Kernel samples in row-major order; each dimension at most the signal dimension. | Kernel samples in row-major order; each dimension at most the signal dimension. |
| `k_shape` | numeric range or array constant | none | Three kernel dimensions in samples, product equal to k length. | Three kernel dimensions in samples, product equal to k length. |

**Result:** A numeric spill column in sample product units (an L-curve call returns the chosen lambda first, then the estimate).

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.CIRCULAR_CONVOLVE_3D({1,2,3,4,5,6,7,8},{2,2,2},{1,-1},{1,2,1})
```

Printed:

```text
-2, -2, 2, 2, -2, -2, 2, 2
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `convolve_exact`

**In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

**Call:** `=CONV.CONVOLVE_EXACT(x,k)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | U | Nonempty integer samples in row order, magnitude at most 2^53. | Nonempty integer samples in row order, magnitude at most 2^53. |
| `k` | numeric range or array constant | V | Nonempty integer kernel samples in row order, magnitude at most 2^53. | Nonempty integer kernel samples in row order, magnitude at most 2^53. |

**Result:** A numeric spill column in sample product units (an L-curve call returns the chosen lambda first, then the estimate).

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.CONVOLVE_EXACT({1,2,3},{4,5})
```

Printed:

```text
4, 13, 22, 15
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `output_len_3d`

**In plain words:** Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.

**Call:** `=CONV.OUTPUT_LEN_3D(shape,k_shape,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | numeric range or array constant | none | Three signal dimensions in samples. | Three signal dimensions in samples. |
| `k_shape` | numeric range or array constant | none | Three kernel dimensions in samples. | Three kernel dimensions in samples. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid. | Unitless code: 0 full, 1 same, 2 valid. |

**Result:** One number, a count of samples or complex values, unitless.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.OUTPUT_LEN_3D({2,2,2},{1,2,1},0)
```

Printed:

```text
12
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `u3_work_len`

**In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

**Call:** `=CONV.U3_WORK_LEN(shape,k_shape,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | numeric range or array constant | none | Three signal dimensions in samples. | Three signal dimensions in samples. |
| `k_shape` | numeric range or array constant | none | Three kernel dimensions in samples. | Three kernel dimensions in samples. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid. | Unitless code: 0 full, 1 same, 2 valid. |

**Result:** One number, a count of samples or complex values, unitless.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.U3_WORK_LEN({2,2,2},{1,2,1},0)
```

Printed:

```text
32
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `u_work_len`

**In plain words:** Gives the size of the work space that the `_u` functions need.

**Call:** `=CONV.U_WORK_LEN(nx,nk,mode)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | none | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | none | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |
| `mode` | numeric cell or constant | none | Unitless code: 0 full, 1 same, 2 valid. | Unitless code: 0 full, 1 same, 2 valid. |

**Result:** One number, a count of samples or complex values, unitless.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.U_WORK_LEN(4,2,0)
```

Printed:

```text
17
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `exact_scratch_len`

**In plain words:** Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.

**Call:** `=CONV.EXACT_SCRATCH_LEN(nx,nk)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | none | Signal length in samples, integer 1..4294967295. | Signal length in samples, integer 1..4294967295. |
| `nk` | numeric cell or constant | none | Kernel length in samples, integer 1..4294967295. | Kernel length in samples, integer 1..4294967295. |

**Result:** One number, a count of samples or complex values, unitless.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.EXACT_SCRATCH_LEN(4,2)
```

Printed:

```text
0
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `upfirdn_len`

**In plain words:** Tells you how many samples `upfirdn` writes.

**Call:** `=CONV.UPFIRDN_LEN(nx,nh,up,down)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | samples | signal length | at least 1 |
| `nh` | numeric cell or constant | samples | filter length | at least 1 |
| `up` | numeric cell or constant | none | up-sampling factor | whole number, at least 1 |
| `down` | numeric cell or constant | none | down-sampling factor | whole number, at least 1 |

**Result:** One number, a count, unitless.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.UPFIRDN_LEN(3,3,2,3)
```

Printed:

```text
3
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `upfirdn`

**In plain words:** Inserts zeros, filters, and keeps one sample in each group. Use it with a filter of your own.

**Call:** `=CONV.UPFIRDN(x,h,up,down)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | signal unit | signal samples | at least one sample |
| `h` | range of numbers | weight unit | filter taps; odd length for the resampling filters | at least one tap |
| `up` | numeric cell or constant | none | up-sampling factor | whole number, at least 1 |
| `down` | numeric cell or constant | none | down-sampling factor | whole number, at least 1 |

**Result:** A column of samples: the filtered, resampled samples.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.UPFIRDN({1,2,3},{1,1},2,1)
```

Printed:

```text
1, 1, 2, 2, 3, 3
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `upfirdn_u`

**In plain words:** Does the same as `upfirdn` and also gives the uncertainty of each output.

**Call:** `=CONV.UPFIRDN_U(x,h,std_dev,up,down)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | signal unit | signal samples | at least one sample |
| `h` | range of numbers | weight unit | filter taps; odd length for the resampling filters | at least one tap |
| `std_dev` | range of numbers | signal unit | standard uncertainty of each sample | same length as `x`; finite, not negative |
| `up` | numeric cell or constant | none | up-sampling factor | whole number, at least 1 |
| `down` | numeric cell or constant | none | down-sampling factor | whole number, at least 1 |

**Result:** Two columns: the values, and the standard uncertainty of each value.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.UPFIRDN_U({1,2,3},{1,1},{0.1,0.1,0.1},2,1)
```

Printed:

```text
1, 0.1, 1, 0.1, 2, 0.1, 2, 0.1, 3, 0.1, 3, 0.1
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `resample_poly_len`

**In plain words:** Tells you how many samples the polyphase resampler writes.

**Call:** `=CONV.RESAMPLE_POLY_LEN(nx,up,down)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | numeric cell or constant | samples | signal length | at least 1 |
| `up` | numeric cell or constant | none | up-sampling factor | whole number, at least 1 |
| `down` | numeric cell or constant | none | down-sampling factor | whole number, at least 1 |

**Result:** One number, a count, unitless.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.RESAMPLE_POLY_LEN(10,3,2)
```

Printed:

```text
15
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `kaiser_filter_len`

**In plain words:** Tells you how many taps the designed low-pass filter has.

**Call:** `=CONV.KAISER_FILTER_LEN(up,down,halfWidth)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `up` | numeric cell or constant | none | up-sampling factor | whole number, at least 1 |
| `down` | numeric cell or constant | none | down-sampling factor | whole number, at least 1 |
| `halfWidth` | numeric cell or constant | none | half width of the filter, in input samples at the lower rate | whole number, at least 1 |

**Result:** One number, a count, unitless.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.KAISER_FILTER_LEN(3,2,10)
```

Printed:

```text
61
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `kaiser_lowpass`

**In plain words:** Designs the low-pass filter that `resample_poly_kaiser` uses.

**Call:** `=CONV.KAISER_LOWPASS(up,down,halfWidth,beta)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `up` | numeric cell or constant | none | up-sampling factor | whole number, at least 1 |
| `down` | numeric cell or constant | none | down-sampling factor | whole number, at least 1 |
| `halfWidth` | numeric cell or constant | none | half width of the filter | whole number, at least 1 |
| `beta` | numeric cell or constant | none | window shape | 0 to 100 |

**Result:** A column of samples: the filter taps.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.KAISER_LOWPASS(3,2,2,8)
```

Printed:

```text
0, -0.00631513868283, -0.0314279586559, 0, 0.269797760158, 0.74486504422, 1, 0.74486504422, 0.269797760158, 0, -0.0314279586559, -0.00631513868283, 0
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `resample_poly`

**In plain words:** Changes the sample rate by `up / down` with a filter of your own and keeps sample 0 at time 0.

**Call:** `=CONV.RESAMPLE_POLY(x,h,up,down)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | signal unit | signal samples | at least one sample |
| `h` | range of numbers | weight unit | filter taps; odd length for the resampling filters | at least one tap |
| `up` | numeric cell or constant | none | up-sampling factor | whole number, at least 1 |
| `down` | numeric cell or constant | none | down-sampling factor | whole number, at least 1 |

**Result:** A column of samples: the resampled signal.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.RESAMPLE_POLY({1,2,3,4,5,6},{1},2,1)
```

Printed:

```text
1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 6, 0
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `resample_poly_u`

**In plain words:** Does the same as `resample_poly` and also gives the uncertainty of each output.

**Call:** `=CONV.RESAMPLE_POLY_U(x,h,std_dev,up,down)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | signal unit | signal samples | at least one sample |
| `h` | range of numbers | weight unit | filter taps; odd length for the resampling filters | at least one tap |
| `std_dev` | range of numbers | signal unit | standard uncertainty of each sample | same length as `x`; finite, not negative |
| `up` | numeric cell or constant | none | up-sampling factor | whole number, at least 1 |
| `down` | numeric cell or constant | none | down-sampling factor | whole number, at least 1 |

**Result:** Two columns: the values, and the standard uncertainty of each value.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.RESAMPLE_POLY_U({1,2,3,4},{1},{0.1,0.1,0.1,0.1},2,1)
```

Printed:

```text
1, 0.1, 0, 0, 2, 0.1, 0, 0, 3, 0.1, 0, 0, 4, 0.1, 0, 0
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `resample_poly_kaiser`

**In plain words:** Changes the sample rate by `up / down` with a Kaiser low-pass filter that the library designs. This is the plain call.

**Call:** `=CONV.RESAMPLE_POLY_KAISER(x,up,down,halfWidth,beta)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | signal unit | signal samples | at least one sample |
| `up` | numeric cell or constant | none | up-sampling factor | whole number, at least 1 |
| `down` | numeric cell or constant | none | down-sampling factor | whole number, at least 1 |
| `halfWidth` | numeric cell or constant | none | half width of the filter | whole number, at least 1 |
| `beta` | numeric cell or constant | none | window shape | 0 to 100 |

**Result:** A column of samples: the resampled signal.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.RESAMPLE_POLY_KAISER({1,2,3,4,5,6,7,8},3,2,4,8)
```

Printed:

```text
1, 1.68070201041, 2.33058466131, 3, 3.66737793026, 4.33411561762, 5, 5.69616944131, 6.20314575169, 7, 8.62382251192, 5.66181051796
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `resample_fourier`

**In plain words:** Resamples a periodic signal to a new length.

**Call:** `=CONV.RESAMPLE_FOURIER(x,m)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | signal unit | signal samples | at least one sample |
| `m` | numeric cell or constant | samples | output length | at least 1 |

**Result:** A column of samples: `m` samples.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.RESAMPLE_FOURIER({1,0,-1,0},8)
```

Printed:

```text
1, 0.707106781187, 1.38777878078e-16, -0.707106781187, -1, -0.707106781187, -1.38777878078e-16, 0.707106781187
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `resample_fourier_u`

**In plain words:** Does the same as `resample_fourier` and also gives the uncertainty of each output.

**Call:** `=CONV.RESAMPLE_FOURIER_U(x,std_dev,m)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | signal unit | signal samples | at least one sample |
| `std_dev` | range of numbers | signal unit | standard uncertainty of each sample | same length as `x`; finite, not negative |
| `m` | numeric cell or constant | samples | output length | at least 1 |

**Result:** Two columns: the values, and the standard uncertainty of each value.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.RESAMPLE_FOURIER_U({1,0,-1,0},{0.1,0.1,0.1,0.1},8)
```

Printed:

```text
1, 0.1, 0.707106781187, 0.0866025403784, 1.38777878078e-16, 0.1, -0.707106781187, 0.0866025403784, -1, 0.1, -0.707106781187, 0.0866025403784, -1.38777878078e-16, 0.1, 0.707106781187, 0.0866025403784
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `savgol_coeffs_work_len`

**In plain words:** Tells you how many `f64` work values `savgol_coeffs` needs.

**Call:** `=CONV.SAVGOL_COEFFS_WORK_LEN(window,degree)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `window` | numeric cell or constant | samples | window length | odd, at least 1 |
| `degree` | numeric cell or constant | none | polynomial degree | less than `window` |

**Result:** One number, a count, unitless.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.SAVGOL_COEFFS_WORK_LEN(5,2)
```

Printed:

```text
23
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `savgol_filter_work_len`

**In plain words:** Tells you how many `f64` work values `savgol_filter` and `savgol_filter_u` need.

**Call:** `=CONV.SAVGOL_FILTER_WORK_LEN(window,degree)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `window` | numeric cell or constant | samples | window length | odd, at least 1 |
| `degree` | numeric cell or constant | none | polynomial degree | less than `window` |

**Result:** One number, a count, unitless.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.SAVGOL_FILTER_WORK_LEN(5,2)
```

Printed:

```text
28
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `savgol_coeffs`

**In plain words:** Gives the weights of a Savitzky-Golay window, for smoothing or for a derivative.

**Call:** `=CONV.SAVGOL_COEFFS(window,degree,deriv,delta)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `window` | numeric cell or constant | samples | window length | odd, at least 1 |
| `degree` | numeric cell or constant | none | polynomial degree | less than `window` |
| `deriv` | numeric cell or constant | none | derivative order | at most `degree` |
| `delta` | numeric cell or constant | sample spacing | spacing of the samples | finite, above 0 |

**Result:** A column of samples: `window` weights; the weight at index `t` is for offset `t - floor(window / 2)`.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.SAVGOL_COEFFS(5,2,0,1)
```

Printed:

```text
-0.0857142857143, 0.342857142857, 0.485714285714, 0.342857142857, -0.0857142857143
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `savgol_filter`

**In plain words:** Smooths a signal, or takes its derivative, and keeps the height and width of peaks.

**Call:** `=CONV.SAVGOL_FILTER(x,window,degree,deriv,delta,edge,cval)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | signal unit | signal samples | at least one sample |
| `window` | numeric cell or constant | samples | window length | odd, at least 1 |
| `degree` | numeric cell or constant | none | polynomial degree | less than `window` |
| `deriv` | numeric cell or constant | none | derivative order | at most `degree` |
| `delta` | numeric cell or constant | sample spacing | spacing of the samples | finite, above 0 |
| `edge` | numeric cell or constant | none | How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic | `0` to `3` (`4` polynomial for `savgolFilter`) |
| `cval` | numeric cell or constant | signal unit | value read past the ends when `edge` is `2` | finite |

**Result:** A column of samples: samples of the same length as `x`.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.SAVGOL_FILTER({1,2,4,8,16,32,64},5,2,0,1,0,0)
```

Printed:

```text
1, 1.91428571429, 3.91428571429, 7.82857142857, 15.6571428571, 36.8, 59.8857142857
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `savgol_filter_u`

**In plain words:** Does the same as `savgol_filter` and also gives the uncertainty of each output.

**Call:** `=CONV.SAVGOL_FILTER_U(x,std_dev,window,degree,deriv,delta,edge,cval)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | signal unit | signal samples | at least one sample |
| `std_dev` | range of numbers | signal unit | standard uncertainty of each sample | same length as `x`; finite, not negative |
| `window` | numeric cell or constant | samples | window length | odd, at least 1 |
| `degree` | numeric cell or constant | none | polynomial degree | less than `window` |
| `deriv` | numeric cell or constant | none | derivative order | at most `degree` |
| `delta` | numeric cell or constant | sample spacing | spacing of the samples | finite, above 0 |
| `edge` | numeric cell or constant | none | How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic | `0` to `3` (`4` polynomial for `savgolFilter`) |
| `cval` | numeric cell or constant | signal unit | value read past the ends when `edge` is `2` | finite |

**Result:** Two columns: the values, and the standard uncertainty of each value.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.SAVGOL_FILTER_U({1,2,4,8,16,32,64},{0.1,0.1,0.1,0.1,0.1,0.1,0.1},5,2,0,1,0,0)
```

Printed:

```text
1, 0.0871779788708, 1.91428571429, 0.0653405521487, 3.91428571429, 0.0696932052437, 7.82857142857, 0.0696932052437, 15.6571428571, 0.0696932052437, 36.8, 0.0653405521487, 59.8857142857, 0.0871779788708
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `gaussian_kernel_len`

**In plain words:** Tells you how many taps a Gaussian kernel has.

**Call:** `=CONV.GAUSSIAN_KERNEL_LEN(sigma,truncate)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | numeric cell or constant | samples | standard deviation of the Gaussian | finite, above 0 |
| `truncate` | numeric cell or constant | none | cut-off in standard deviations | finite, above 0 |

**Result:** One number, a count, unitless.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.GAUSSIAN_KERNEL_LEN(1,4)
```

Printed:

```text
9
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `gaussian_kernel`

**In plain words:** Gives the sampled Gaussian kernel or its first or second derivative.

**Call:** `=CONV.GAUSSIAN_KERNEL(sigma,order,truncate)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | numeric cell or constant | samples | standard deviation of the Gaussian | finite, above 0 |
| `order` | numeric cell or constant | none | derivative order | `0`, `1` or `2` |
| `truncate` | numeric cell or constant | none | cut-off in standard deviations | finite, above 0 |

**Result:** A column of samples: the weights; they sum to 1 for order 0.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.GAUSSIAN_KERNEL(1,0,2)
```

Printed:

```text
0.0544886845496, 0.244201342003, 0.402619946894, 0.244201342003, 0.0544886845496
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `gaussian_filter_1d`

**In plain words:** Blurs a signal with a Gaussian, or takes its smoothed derivative.

**Call:** `=CONV.GAUSSIAN_FILTER_1D(x,sigma,order,truncate,edge,cval)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | signal unit | signal samples | at least one sample |
| `sigma` | numeric cell or constant | samples | standard deviation of the Gaussian | finite, above 0 |
| `order` | numeric cell or constant | none | derivative order | `0`, `1` or `2` |
| `truncate` | numeric cell or constant | none | cut-off in standard deviations | finite, above 0 |
| `edge` | numeric cell or constant | none | How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic | `0` to `3` (`4` polynomial for `savgolFilter`) |
| `cval` | numeric cell or constant | signal unit | value read past the ends when `edge` is `2` | finite |

**Result:** A column of samples: samples of the same length as `x`.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.GAUSSIAN_FILTER_1D({0,0,1,0,0},1,0,2,0,0)
```

Printed:

```text
0.0544886845496, 0.244201342003, 0.402619946894, 0.244201342003, 0.0544886845496
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `gaussian_filter_1d_u`

**In plain words:** Does the same as `gaussian_filter_1d` and also gives the uncertainty of each output.

**Call:** `=CONV.GAUSSIAN_FILTER_1D_U(x,std_dev,sigma,order,truncate,edge,cval)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | signal unit | signal samples | at least one sample |
| `std_dev` | range of numbers | signal unit | standard uncertainty of each sample | same length as `x`; finite, not negative |
| `sigma` | numeric cell or constant | samples | standard deviation of the Gaussian | finite, above 0 |
| `order` | numeric cell or constant | none | derivative order | `0`, `1` or `2` |
| `truncate` | numeric cell or constant | none | cut-off in standard deviations | finite, above 0 |
| `edge` | numeric cell or constant | none | How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic | `0` to `3` (`4` polynomial for `savgolFilter`) |
| `cval` | numeric cell or constant | signal unit | value read past the ends when `edge` is `2` | finite |

**Result:** Two columns: the values, and the standard uncertainty of each value.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.GAUSSIAN_FILTER_1D_U({0,0,1,0,0},{0.1,0.1,0.1,0.1,0.1},1,0,2,0,0)
```

Printed:

```text
0.0544886845496, 0.0714536583022, 0.244201342003, 0.0560287306459, 0.402619946894, 0.0536012542761, 0.244201342003, 0.0560287306459, 0.0544886845496, 0.0714536583022
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `gaussian_filter_2d`

**In plain words:** Blurs an image with a Gaussian, or takes a smoothed derivative along one axis.

**Call:** `=CONV.GAUSSIAN_FILTER_2D(x,rows,cols,sigma0,sigma1,order0,order1,truncate,edge,cval)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | signal unit | grid values, row by row | `rows * cols` values |
| `rows` | numeric cell or constant | none | number of rows | at least 1 |
| `cols` | numeric cell or constant | none | number of columns | at least 1 |
| `sigma0` | numeric cell or constant | samples | sigma along rows | finite, above 0 |
| `sigma1` | numeric cell or constant | samples | sigma along columns | finite, above 0 |
| `order0` | numeric cell or constant | none | derivative order along rows | `0`, `1` or `2` |
| `order1` | numeric cell or constant | none | derivative order along columns | `0`, `1` or `2` |
| `truncate` | numeric cell or constant | none | cut-off in standard deviations | finite, above 0 |
| `edge` | numeric cell or constant | none | How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic | `0` to `3` (`4` polynomial for `savgolFilter`) |
| `cval` | numeric cell or constant | signal unit | value read past the ends when `edge` is `2` | finite |

**Result:** A column of samples: `rows * cols` values, row by row.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.GAUSSIAN_FILTER_2D({0,0,0,0,1,0,0,0,0},3,3,1,1,0,0,2,0,0)
```

Printed:

```text
0.0892157319622, 0.120258562629, 0.0892157319622, 0.120258562629, 0.162102821637, 0.120258562629, 0.0892157319622, 0.120258562629, 0.0892157319622
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `gaussian_filter_3d`

**In plain words:** Blurs a volume with a Gaussian, or takes a smoothed derivative along one axis.

**Call:** `=CONV.GAUSSIAN_FILTER_3D(x,d0,d1,d2,sigma0,sigma1,sigma2,order0,order1,order2,truncate,edge,cval)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range of numbers | signal unit | block values, last axis fastest | `d0 * d1 * d2` values |
| `d0` | numeric cell or constant | none | size of the first axis | at least 1 |
| `d1` | numeric cell or constant | none | size of the second axis | at least 1 |
| `d2` | numeric cell or constant | none | size of the third axis | at least 1 |
| `sigma0` | numeric cell or constant | samples | sigma along axis 0 | finite, above 0 |
| `sigma1` | numeric cell or constant | samples | sigma along axis 1 | finite, above 0 |
| `sigma2` | numeric cell or constant | samples | sigma along axis 2 | finite, above 0 |
| `order0` | numeric cell or constant | none | derivative order, axis 0 | `0`, `1` or `2` |
| `order1` | numeric cell or constant | none | derivative order, axis 1 | `0`, `1` or `2` |
| `order2` | numeric cell or constant | none | derivative order, axis 2 | `0`, `1` or `2` |
| `truncate` | numeric cell or constant | none | cut-off in standard deviations | finite, above 0 |
| `edge` | numeric cell or constant | none | How to read past the ends: `0` reflect, `1` nearest, `2` constant, `3` periodic | `0` to `3` (`4` polynomial for `savgolFilter`) |
| `cval` | numeric cell or constant | signal unit | value read past the ends when `edge` is `2` | finite |

**Result:** A column of samples: `d0 * d1 * d2` values.

**Errors:** `#NUM!`: An input breaks the limits above, or a required length exceeds the supported limit. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.GAUSSIAN_FILTER_3D({0,0,0,0,0,0,0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0},3,3,3,1,1,1,0,0,0,2,0,0)
```

Printed:

```text
0.00192042323708, 0.0105271630691, 0.0227968548645, 0.0105271630691, 0.0577066347377, 0.124965270149, 0.0227968548645, 0.124965270149, 0.270615654758, 0.000886815690087, 0.00486124787575, 0.0105271630691, 0.00486124787575, 0.0266478493487, 0.0577066347377, 0.0105271630691, 0.0577066347377, 0.124965270149, 0.000161777816784, 0.000886815690087, 0.00192042323708, 0.000886815690087, 0.00486124787575, 0.0105271630691, 0.00192042323708, 0.0105271630691, 0.0227968548645
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `baseline_two_ranges`

**In plain words:** Draws the best straight line through two stretches of the curve that hold no peak, and subtracts it.

**Call:** `=CONV.BASELINE_TWO_RANGES(x,y,left,right)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | x unit | Axis values; finite; at least 2 points inside the two ranges. | Axis values; finite; at least 2 points inside the two ranges. |
| `y` | numeric range or array constant | y unit | Curve values; same length as `x`; finite. | Curve values; same length as `x`; finite. |
| `left` | numeric range or array constant | x unit | Left range as two cells: low, high; ends included. | Left range as two cells: low, high; ends included. |
| `right` | numeric range or array constant | x unit | Right range as two cells: low, high; ends included. | Right range as two cells: low, high; ends included. |

**Result:** Two columns: baseline, corrected curve.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.BASELINE_TWO_RANGES({0,1,2,3,4,5,6,7,8},{1,1.2,3,5,3,1.2,1,1.1,1},{0,2},{6,8})
```

Printed:

```text
1.67988505747, -0.679885057471, 1.60574712644, -0.405747126437, 1.5316091954, 1.4683908046, 1.45747126437, 3.54252873563, 1.38333333333, 1.61666666667, 1.3091954023, -0.109195402299, 1.23505747126, -0.235057471264, 1.16091954023, -0.0609195402299, 1.0867816092, -0.0867816091954
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `baseline_polynomial`

**In plain words:** Fits a low-degree polynomial under the curve, ignoring points that stick up into peaks, and subtracts it.

**Call:** `=CONV.BASELINE_POLYNOMIAL(x,y,degree,clips)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | x unit | Axis values; finite; at least two different values. | Axis values; finite; at least two different values. |
| `y` | numeric range or array constant | y unit | Curve values; same length as `x`; finite. | Curve values; same length as `x`; finite. |
| `degree` | numeric cell or constant | none | Polynomial degree; whole number, 0 to 8, less than the number of points. | Polynomial degree; whole number, 0 to 8, less than the number of points. |
| `clips` | numeric cell or constant | none | Number of clipping rounds; whole number, 0 or more. | Number of clipping rounds; whole number, 0 or more. |

**Result:** Two columns: baseline, corrected curve.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.BASELINE_POLYNOMIAL({0,1,2,3,4,5,6,7,8},{1,1.2,3,5,3,1.2,1,1.1,1},1,3)
```

Printed:

```text
1.19408964335, -0.194089643347, 1.17920967936, 0.0207903206447, 1.16432971536, 1.83567028464, 1.14944975137, 3.85055024863, 1.13456978738, 1.86543021262, 1.11968982339, 0.0803101766118, 1.1048098594, -0.104809859396, 1.0899298954, 0.0100701045953, 1.07504993141, -0.0750499314129
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `baseline_asls_work_len`

**In plain words:** Tells you how many `f64` work values `baseline_asls` needs.

**Call:** `=CONV.BASELINE_ASLS_WORK_LEN(n)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric cell or constant | none | Number of points; whole number. | Number of points; whole number. |

**Result:** One number.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.BASELINE_ASLS_WORK_LEN(9)
```

Printed:

```text
54
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `baseline_asls`

**In plain words:** Finds a smooth baseline that stays under the peaks, and subtracts it.

**Call:** `=CONV.BASELINE_ASLS(y,lambda,p,max_iter,tol)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | y unit | Curve values; at least 3; finite. | Curve values; at least 3; finite. |
| `lambda` | numeric cell or constant | none | Smoothness; finite, above 0; larger is stiffer. | Smoothness; finite, above 0; larger is stiffer. |
| `p` | numeric cell or constant | none | Weight of points above the baseline; between 0 and 1, ends not included. | Weight of points above the baseline; between 0 and 1, ends not included. |
| `max_iter` | numeric cell or constant | none | Largest number of solves; whole number, at least 1. | Largest number of solves; whole number, at least 1. |
| `tol` | numeric cell or constant | none | Stop value relative to the largest absolute `y`; finite, not negative. | Stop value relative to the largest absolute `y`; finite, not negative. |

**Result:** Two columns: baseline, corrected curve. An error when the weights do not settle.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.BASELINE_ASLS({1,1.2,3,5,3,1.2,1,1.1,1},100,0.01,50,0.000001)
```

Printed:

```text
1.04565058399, -0.0456505839909, 1.04415608602, 0.15584391398, 1.04220964727, 1.95779035273, 1.03937491134, 3.96062508866, 1.03541130089, 1.96458869911, 1.03047430107, 0.16952569893, 1.0249158559, -0.0249158558989, 1.01910486197, 0.0808951380272, 1.01316354891, -0.0131635489125
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `baseline_blank`

**In plain words:** Subtracts a curve measured without the sample, times a scale factor.

**Call:** `=CONV.BASELINE_BLANK(y,blank,scale)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | y unit | Curve values; finite. | Curve values; finite. |
| `blank` | numeric range or array constant | y unit | Blank curve; same length as `y`; finite. | Blank curve; same length as `y`; finite. |
| `scale` | numeric cell or constant | none | Scale factor; finite. | Scale factor; finite. |

**Result:** Two columns: baseline, corrected curve.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.BASELINE_BLANK({5,6,7},{1,1,1},2)
```

Printed:

```text
2, 3, 2, 4, 2, 5
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `baseline_blank_u`

**In plain words:** Does the same as `baseline_blank` and also gives the uncertainty of each corrected value.

**Call:** `=CONV.BASELINE_BLANK_U(y,blank,scale,std_y,std_blank)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | y unit | Curve values; finite. | Curve values; finite. |
| `blank` | numeric range or array constant | y unit | Blank curve; same length as `y`; finite. | Blank curve; same length as `y`; finite. |
| `scale` | numeric cell or constant | none | Scale factor; finite. | Scale factor; finite. |
| `std_y` | numeric range or array constant | y unit | Standard uncertainty of `y`; one cell or one for each sample; not negative. | Standard uncertainty of `y`; one cell or one for each sample; not negative. |
| `std_blank` | numeric range or array constant | y unit | Standard uncertainty of `blank`; one cell or one for each sample; not negative. | Standard uncertainty of `blank`; one cell or one for each sample; not negative. |

**Result:** Three columns: baseline, corrected curve, standard uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.BASELINE_BLANK_U({5,6,7},{1,1,1},2,{0.1},{0.05})
```

Printed:

```text
2, 3, 0.141421356237, 2, 4, 0.141421356237, 2, 5, 0.141421356237
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `find_peaks_work_len`

**In plain words:** Tells you how many `usize` work values `find_peaks` needs.

**Call:** `=CONV.FIND_PEAKS_WORK_LEN(n)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric cell or constant | none | Number of points; whole number. | Number of points; whole number. |

**Result:** One number.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.FIND_PEAKS_WORK_LEN(9)
```

Printed:

```text
18
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `find_peaks`

**In plain words:** Finds the peaks of a curve and measures position, height, prominence, bases and width.

**Call:** `=CONV.FIND_PEAKS(x,y,min_height,min_prominence,min_distance,min_width,width_fraction)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | x unit | Axis values; finite; strictly increasing. | Axis values; finite; strictly increasing. |
| `y` | numeric range or array constant | y unit | Curve values; same length as `x`; finite. | Curve values; same length as `x`; finite. |
| `min_height` | numeric cell or constant | y unit | Lowest height to keep; leave empty or give text for no limit. | Lowest height to keep; leave empty or give text for no limit. |
| `min_prominence` | numeric cell or constant | y unit | Lowest prominence to keep; not negative; empty or text for no limit. | Lowest prominence to keep; not negative; empty or text for no limit. |
| `min_distance` | numeric cell or constant | x unit | Smallest distance between kept peaks; not negative; empty or text for no limit. | Smallest distance between kept peaks; not negative; empty or text for no limit. |
| `min_width` | numeric cell or constant | x unit | Smallest width to keep; not negative; empty or text for no limit. | Smallest width to keep; not negative; empty or text for no limit. |
| `width_fraction` | numeric cell or constant | none | Fraction of the prominence below the top where the width is taken; above 0, at most 1; 0.5 is the half height. | Fraction of the prominence below the top where the width is taken; above 0, at most 1; 0.5 is the half height. |

**Result:** One row for each peak: index, position, height, fit height, prominence, left base, right base, width, left x, right x.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.FIND_PEAKS({0,1,2,3,4,5,6,7,8},{1,1.2,3,5,3,1.2,1,1.1,1},"none",1,"none","none",0.5)
```

Printed:

```text
3, 3, 5, 5, 4, 0, 6, 2, 2, 4
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `peak_area`

**In plain words:** Gives the area under the curve between two axis values.

**Call:** `=CONV.PEAK_AREA(x,y,lo,hi)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | x unit | Axis values; finite; strictly increasing. | Axis values; finite; strictly increasing. |
| `y` | numeric range or array constant | y unit | Curve values; same length as `x`; finite. | Curve values; same length as `x`; finite. |
| `lo` | numeric cell or constant | x unit | Start of the area; at least the first `x`, below `hi`. | Start of the area; at least the first `x`, below `hi`. |
| `hi` | numeric cell or constant | x unit | End of the area; at most the last `x`. | End of the area; at most the last `x`. |

**Result:** One number: area in x unit times y unit.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.PEAK_AREA({0,1,2,3,4,5,6,7,8},{1,1.2,3,5,3,1.2,1,1.1,1},0,8)
```

Printed:

```text
16.5
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `peak_area_baseline`

**In plain words:** Gives the area of a peak above the straight line between its two limits.

**Call:** `=CONV.PEAK_AREA_BASELINE(x,y,lo,hi)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | x unit | Axis values; finite; strictly increasing. | Axis values; finite; strictly increasing. |
| `y` | numeric range or array constant | y unit | Curve values; same length as `x`; finite. | Curve values; same length as `x`; finite. |
| `lo` | numeric cell or constant | x unit | Start of the area; at least the first `x`, below `hi`. | Start of the area; at least the first `x`, below `hi`. |
| `hi` | numeric cell or constant | x unit | End of the area; at most the last `x`. | End of the area; at most the last `x`. |

**Result:** One number: area in x unit times y unit.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.PEAK_AREA_BASELINE({0,1,2,3,4,5,6,7,8},{1,1.2,3,5,3,1.2,1,1.1,1},0,8)
```

Printed:

```text
8.5
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `peak_area_u`

**In plain words:** Does the same as `peak_area` and also gives the uncertainty of the area.

**Call:** `=CONV.PEAK_AREA_U(x,y,std_dev,lo,hi)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | x unit | Axis values; finite; strictly increasing. | Axis values; finite; strictly increasing. |
| `y` | numeric range or array constant | y unit | Curve values; same length as `x`; finite. | Curve values; same length as `x`; finite. |
| `std_dev` | numeric range or array constant | y unit | Standard uncertainty of `y`; one cell or one for each sample; not negative. | Standard uncertainty of `y`; one cell or one for each sample; not negative. |
| `lo` | numeric cell or constant | x unit | Start of the area. | Start of the area. |
| `hi` | numeric cell or constant | x unit | End of the area. | End of the area. |

**Result:** One row, two columns: area, standard uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.PEAK_AREA_U({0,1,2,3,4,5,6,7,8},{1,1.2,3,5,3,1.2,1,1.1,1},{0.1},0,8)
```

Printed:

```text
16.5, 0.273861278753
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `peak_area_baseline_u`

**In plain words:** Does the same as `peak_area_baseline` and also gives the uncertainty of the area.

**Call:** `=CONV.PEAK_AREA_BASELINE_U(x,y,std_dev,lo,hi)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric range or array constant | x unit | Axis values; finite; strictly increasing. | Axis values; finite; strictly increasing. |
| `y` | numeric range or array constant | y unit | Curve values; same length as `x`; finite. | Curve values; same length as `x`; finite. |
| `std_dev` | numeric range or array constant | y unit | Standard uncertainty of `y`; one cell or one for each sample; not negative. | Standard uncertainty of `y`; one cell or one for each sample; not negative. |
| `lo` | numeric cell or constant | x unit | Start of the area. | Start of the area. |
| `hi` | numeric cell or constant | x unit | End of the area. | End of the area. |

**Result:** One row, two columns: area, standard uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.PEAK_AREA_BASELINE_U({0,1,2,3,4,5,6,7,8},{1,1.2,3,5,3,1.2,1,1.1,1},{0.1},0,8)
```

Printed:

```text
8.5, 0.561248608016
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `peak_resolution`

**In plain words:** Tells how well two neighbour peaks are separated.

**Call:** `=CONV.PEAK_RESOLUTION(position_a,width_a,position_b,width_b)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `position_a` | numeric cell or constant | x unit | Position of peak a. | Position of peak a. |
| `width_a` | numeric cell or constant | x unit | Width of peak a; above 0. | Width of peak a; above 0. |
| `position_b` | numeric cell or constant | x unit | Position of peak b. | Position of peak b. |
| `width_b` | numeric cell or constant | x unit | Width of peak b; above 0. | Width of peak b; above 0. |

**Result:** One number without unit.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.PEAK_RESOLUTION(3,1,5,1)
```

Printed:

```text
2
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `peak_resolution_u`

**In plain words:** Does the same as `peak_resolution` and also gives the uncertainty of `R`.

**Call:** `=CONV.PEAK_RESOLUTION_U(position_a,width_a,position_b,width_b,std_position,std_width)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `position_a` | numeric cell or constant | x unit | Position of peak a. | Position of peak a. |
| `width_a` | numeric cell or constant | x unit | Width of peak a; above 0. | Width of peak a; above 0. |
| `position_b` | numeric cell or constant | x unit | Position of peak b. | Position of peak b. |
| `width_b` | numeric cell or constant | x unit | Width of peak b; above 0. | Width of peak b; above 0. |
| `std_position` | numeric range or array constant | x unit | Standard uncertainty of the two positions as two cells; not negative. | Standard uncertainty of the two positions as two cells; not negative. |
| `std_width` | numeric range or array constant | x unit | Standard uncertainty of the two widths as two cells; not negative. | Standard uncertainty of the two widths as two cells; not negative. |

**Result:** One row, two columns: resolution, standard uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.PEAK_RESOLUTION_U(3,1,5,1,{0.1,0.1},{0.05,0.05})
```

Printed:

```text
2, 0.158113883008
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `noise_std`

**In plain words:** Measures the noise of a stretch of the curve that holds no peak.

**Call:** `=CONV.NOISE_STD(y)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | numeric range or array constant | y unit | Curve values; at least 2; finite. | Curve values; at least 2; finite. |

**Result:** One number in the unit of `y`.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.NOISE_STD({1,1.1,0.9,1.05,0.95,1})
```

Printed:

```text
0.0707106781187
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `peak_snr`

**In plain words:** Gives the signal-to-noise ratio of a peak.

**Call:** `=CONV.PEAK_SNR(prominence,noise)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prominence` | numeric cell or constant | y unit | Prominence of the peak. | Prominence of the peak. |
| `noise` | numeric cell or constant | y unit | Noise value; finite, above 0. | Noise value; finite, above 0. |

**Result:** One number without unit.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.PEAK_SNR(4,0.5)
```

Printed:

```text
8
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

### `peak_snr_u`

**In plain words:** Does the same as `peak_snr` and also gives the uncertainty of the ratio.

**Call:** `=CONV.PEAK_SNR_U(prominence,noise,std_prominence,std_noise)`. A sample range can be `A1:A4`. Replace each name with a cell, range, or numeric constant of the type below.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `prominence` | numeric cell or constant | y unit | Prominence of the peak. | Prominence of the peak. |
| `noise` | numeric cell or constant | y unit | Noise value; finite, above 0. | Noise value; finite, above 0. |
| `std_prominence` | numeric cell or constant | y unit | Standard uncertainty of the prominence; not negative. | Standard uncertainty of the prominence; not negative. |
| `std_noise` | numeric cell or constant | y unit | Standard uncertainty of the noise; not negative. | Standard uncertainty of the noise; not negative. |

**Result:** One row, two columns: ratio, standard uncertainty.

**Errors:** `#NUM!`: An input breaks the limits above. Correct the input that breaks the limits. `#VALUE!` in the Office add-in means a wrong numeric type or a wrapper failure; supply numbers only.

**Example:**

```excel
=CONV.PEAK_SNR_U(4,0.5,0.2,0.05)
```

Printed:

```text
8, 0.894427191
```

**Method:** It calls the same Rust function as the other language packages, through the wasm module.

## Errors

| Failure | Excel cell | Hover message |
| --- | --- | --- |
| Core `invalid_input` (1), including domain checks | `#NUM!` | Argument name and reason |
| Core `no_value` (2), including a length overflow | `#NUM!` | `length` and reason |
| Wrapper `bad_call` (100), including a wrong numeric type | `#VALUE!` | Argument name (or `length`) and reason |

The runtime constructs `CustomFunctions.Error` with the mapped code and a message
of the form `input: reason`. Hover over an error cell to see that message.
For example, `CONV.FFT_LEN(0,2)` reports
`nx: expected integer 1..4294967295`. `#N/A` is reserved in the adapter and is
not emitted by the current status mapping. Exceptions unrelated to wrapper errors
propagate. An input outside a function's mathematical domain is an error, while
floating-point overflow in a numerical result can still yield infinity.

Clear blocked result cells if Excel shows `#SPILL!`. Fix the argument named in the hover message for `#NUM!` or `#VALUE!`. The XLL error differences are given in each function section and in its guide.

## Number types

All worksheet calls use real 64-bit floating-point numbers. There is no single-precision or complex sample option. Cost helpers can estimate work for complex data with the `complex` flag.
Lengths and counts are whole numbers stored in numeric cells. Office lengths must fit 1 to 4294967295. Derived lengths must also fit the 32-bit module. The 64-bit XLL uses its native length range, but Excel numbers cannot represent every whole number above 2^53 exactly.
For sample unit U and kernel unit V, filtering and matching give U·V. No time-spacing factor is applied. Recovery examples use a kernel with no unit.
Direct sums keep non-finite values local to outputs that use them. FFT and overlap-add fill the output with NaN for non-finite input. Automatic selection uses direct sums in that case. Arithmetic overflow can produce infinity without an error.

## Accuracy

The Node checks compare Office binding results with Rust core results for the same real double-precision test cases. The XLL harness compares exported functions with those results. These checks require identical output bits, including the supported NaN cases. The largest difference in these comparisons is zero.
These comparisons check that the binding preserves the core results. They do not give an error bound for every possible input.

## Release notes

The Excel add-ins have no registry release. Build them from this checkout.

Every function in the header has an Excel function, except the allocation-only helpers that stay internal to the wasm module.

- Core 0.1.1 (2026-12-08): keeps the filtering, matching, streaming, and recovery API of 0.1.0.
- Core 0.1.0 (2026-12-07): adds direct, FFT, overlap-add, circular, automatic, and Wiener functions and length helpers. Excel uses real double precision.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-conv/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-conv/issues).

## Technical notes

### How it works

`excel/manifest.xml` declares namespace `CONV` and a long-lived shared runtime
page, `excel/src/functions.html`. The page loads Office.js and `register.js`.
After Office is ready, registration fetches the wasm bytes, loads the JavaScript
wrapper, calls `setEngine`, installs the Office error adapter, and associates every
id with its TypeScript function.

`excel/tools/addin.mjs` generates `excel/generated/functions.json` from the
`@customfunction` JSDoc in `excel/src/functions.ts`. The gate checks that the metadata
matches; never edit the generated file by hand. Excel uses it for names, parameter
help and scalar/matrix result shapes.

The TypeScript functions validate integer parameters, flatten ranges, call the
wrapper's `f64` methods and turn sample arrays into spill columns. The wrapper
calls `ricemath-conv-wasm`, which passes the work to the Rust core. See
[the wasm ABI and wrapper](https://github.com/ricemath/ricemath-conv/blob/main/docs/wasm.md) for the Rust bits and status record layout.
The core's caller-buffer implementation allocates nothing; the wasm boundary owns
its argument, result and working storage.

### Lint and tests

Host tools live outside the repository. Owner setup (not run by the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host prefix. The add-in has no runtime npm
dependency. Run `tools/gate.sh` from the repository root; its last line must be
`GATE GREEN`. Its Excel steps are:

- Check `functions.json` against the JSDoc with `functions-json --check`.
- Run `tsc --strict --noEmit` on the runtime and test files.
- Run typescript-eslint strict checks and Prettier on `excel/`.
- Validate the local manifest and its referenced resources with `check-manifest`.
- Run every `excel/tests/*.test.ts` under Node with the built wasm module and
  generated fixture results (`RICEMATH_CONV_WASM` and `RICEMATH_CONV_RESULTS`).
- Build the add-in with `node excel/tools/addin.mjs build target/excel/dist`.

The gate requires its listed build and lint tools. The gate never runs `npm install`
or the online manifest validation. Lint exceptions use only
`// eslint-disable-next-line <rule> -- <reason>`; the gate checks the syntax.
No exception is needed by the example or documentation tests.

The Node tests use `node:test` and need no Excel installation. `docs.test.ts`
compares the example output with the marked block below, reports the document line
for a difference, checks that the source block equals the example file, and checks
all metadata ids and required document sections. It also changes each output line
in memory to prove that differences fail without modifying this document.

### Checked example program

These are test numbers, not physical measurements. Formulas use comma argument
separators and horizontal array constants; adapt separators to the Excel locale.
The result column lists spilled values from top to bottom. Values are rounded to
12 significant digits with trailing zeros omitted. The hover column contains the
error message; successful cells have no hover entry.

Run from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_conv_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->

```text
formula	result	hover
=CONV.OUTPUT_LEN(5,3,2)	3
=CONV.CONVOLVE({1,2,3,4},{0.5,0.25},0)	0.5, 1.25, 2, 2.75, 1
=CONV.FFTCONVOLVE({1,2,3},{1,2},1)	1, 4, 7
=CONV.CIRCULAR_CONVOLVE({1,2,3,4},{1,1})	5, 3, 5, 7
=CONV.CHOOSE_METHOD(5,3,0,1)	0
=CONV.FFT_LEN(0,2)	#NUM!	nx: expected integer 1..4294967295
=CONV.WIENER_DECONVOLVE({1,2,3,4},{1},"x")	#VALUE!	call: expected number: snr
```

Source (`excel/examples/example.ts`):

```ts
// Example of docs/excel.md.
// Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/conv.js";
import { setEngine } from "../src/engine.ts";
import {
  choose_method,
  circular_convolve,
  convolve,
  fft_len,
  fftconvolve,
  output_len,
  wiener_deconvolve,
} from "../src/functions.ts";

/** Print one number with 12 significant digits, the same rule as printf %.12g. */
function digits(value: number): string {
  if (!Number.isFinite(value)) return String(value);
  const text = value.toPrecision(12);
  const marker = /e/i.exec(text);
  const trim = (body: string): string => body.replace(/(\.\d*?)0+$/u, "$1").replace(/\.$/u, "");
  if (!marker) return trim(text);
  return `${trim(text.slice(0, marker.index))}${text.slice(marker.index)}`;
}

function cells(value: number | number[][]): string {
  const flat = typeof value === "number" ? [value] : value.flat();
  return flat.map((item) => digits(item)).join(", ");
}

function line(formula: string, run: () => number | number[][]): void {
  try {
    process.stdout.write(`${formula}\t${cells(run())}\n`);
    return;
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    const found = /^(#[A-Z/]+!): (.*)$/u.exec(error.message);
    const code = found?.[1];
    const message = found?.[2];
    if (code === undefined || message === undefined) throw error;
    process.stdout.write(`${formula}\t${code}\t${message}\n`);
  }
}

const wasm = process.argv[2];
if (wasm === undefined) throw new Error("usage: example.ts <module.wasm>");
setEngine(await load(readFileSync(wasm)));
process.stdout.write("formula\tresult\thover\n");
line("=CONV.OUTPUT_LEN(5,3,2)", () => output_len(5, 3, 2));
line("=CONV.CONVOLVE({1,2,3,4},{0.5,0.25},0)", () => convolve([[1, 2, 3, 4]], [[0.5, 0.25]], 0));
line("=CONV.FFTCONVOLVE({1,2,3},{1,2},1)", () => fftconvolve([[1, 2, 3]], [[1, 2]], 1));
line("=CONV.CIRCULAR_CONVOLVE({1,2,3,4},{1,1})", () => circular_convolve([[1, 2, 3, 4]], [[1, 1]]));
line("=CONV.CHOOSE_METHOD(5,3,0,1)", () => choose_method(5, 3, 0, 1));
line("=CONV.FFT_LEN(0,2)", () => fft_len(0, 2));
// A text cell is not a number. The wrapper reports bad_call, which Excel shows as #VALUE!.
line('=CONV.WIENER_DECONVOLVE({1,2,3,4},{1},"x")', () =>
  wiener_deconvolve([[1, 2, 3, 4]], [[1]], "x" as unknown as number),
);
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
