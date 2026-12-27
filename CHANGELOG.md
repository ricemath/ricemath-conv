# Release notes

- The native and musl jobs of `release-ci.yml` run every test of the C package (`cargo test --release --locked -p ricemath-conv-capi`); before, five files were named and `capi/tests/value_equality.rs`, `c_release_workflow.rs` and `release_ci_package.rs` ran on no platform. The list of exceptions in the workflow is empty, and `tests/release_ci_capi_tests.rs` fails when a test file of `capi/tests/` is in neither place.
- The gate and `release-ci.yml` test the crate package as a user gets it (unpacked, no python3, node or git). Tests of the repository itself leave the package and still run in the gate and on the platforms through the repository checkout: `tests/bibliography.rs`, `tests/docs_functions.rs`, `tests/docs_rustdoc.rs`, `tests/package_descriptions.rs`, `tests/pypi_publish_workflow.rs`, `tests/python_version.rs`, `tests/sverif.rs`, `tests/validation_report_coverage.rs` (with `tests/lint_standard.rs` and `tests/doc_examples.rs`, left out before). No platform job of release-ci.yml runs them any more, nor `capi/tests/c_release_workflow.rs`.
- Fixed a panic in `baseline_asls` (`copy_from_slice`) when the work slice is longer than `baseline_asls_work_len(n)`: the slice is now cut to the needed length; the same bits are returned for any longer work slice.
- Perl and R: added `baseline_asls`, `baseline_blank`, `baseline_polynomial`, `baseline_two_ranges`, `find_peaks`, `noise_std`, `peak_area`, `peak_area_baseline`, `peak_resolution` and `peak_snr`, with their length helpers, uncertainty and `f32` forms, pages and replay tests; the header coverage test now requires them.
- The feature `simd` also has AVX2 and NEON butterflies in the private FFT (used by `fftconvolve`, overlap-add and the stream object), with the same result bits; 1.4 to 1.6 times as fast on AVX2.
- The gate prints the file, line and column of each finding when the Ada gnatcheck step fails, and no finding of an earlier run.
- Added the optional feature `simd`: AVX2 and NEON kernels for direct `convolve` and `correlate` of real `f64` and `f32` samples, with the same result bits. It is off by default; without it the crate still forbids unsafe code.
- Added a Python source package that needs no built C library, and wheels for free-threaded Python 3.14t (`wheels.yml` jobs `sdist` and `freethreaded`, artifacts `extra-*`).
- Added baseline correction and peak finding to the C library (`rm_conv_baseline_*`, `rm_conv_find_peaks`, `rm_conv_peak_*`, `rm_conv_noise_std`, in `double` and `float`) and to C# (`Conv.BaselineTwoRanges`, `Conv.FindPeaks`, `Conv.PeakArea` and the others), Java (`Conv.baselineTwoRanges`, `Conv.findPeaks`, `Conv.peakArea` and the others) and Python (`baseline_two_ranges`, `find_peaks`, `peak_area` and the others); no change to present results.
- COBOL: added the baseline, peak and noise functions (`rm-conv-baseline-two-ranges`, `rm-conv-baseline-asls`, `rm-conv-baseline-blank`, `rm-conv-find-peaks`, `rm-conv-peak-area`, `rm-conv-peak-resolution`, `rm-conv-noise-std`, `rm-conv-peak-snr` and the others, in `double` and `float`, with the `-u` forms); the test `cobol/tests/replay-peaks.cob` replays `tests/data/baseline.tsv` and `tests/data/peaks.tsv`.
- Added user pages for Fortran and COBOL (`fortran/README.md`, `cobol/README.md`) with examples and function lists.
- Added complete C header bindings for Perl, R, Fortran and COBOL, optional
  standard uncertainties in Perl and R, native coverage and uncertainty tests.

For packages built from this checkout, use the build steps on the
[Go](docs/go.md), [C](docs/c-api.md), [Perl](docs/perl.md),
[MATLAB and Octave](docs/matlab.md), or [Excel](docs/excel.md) page.
These packages have no registry release listed here.
Go is not released: `go get` does not work yet.

## Unreleased

- The GitHub `gate` workflow runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests; pushes of `task/...` branches no longer start it.
- Ada: added `convolve_axis` and `correlate_axis`. Fortran, MATLAB and the Excel add-in: added the baseline, peak, noise and peak-resolution functions (`baseline_asls`, `baseline_blank`, `baseline_polynomial`, `baseline_two_ranges`, `find_peaks`, `noise_std`, `peak_area`, `peak_area_baseline`, `peak_resolution`, `peak_snr`, with their `_u` forms and length helpers). A header coverage test now fails when a header function is missing from Ada.
- Resampling and smoothing functions (`upfirdn`, `resample_poly`, `resample_fourier`, `savgol_filter`, `gaussian_filter_1d`, 2d and 3d, with their `_u` forms and length helpers) are now in the C library, C#, Java and Python (ctypes), for `double` and `float`.
- C archives: added Windows on ARM64 and the x86-64-v3 and x86-64-v4 level archives (Linux and Windows), built without fused multiply-add and replayed against the baseline results; the normal archives stay baseline.
- Perl and R: added the resampling and smoothing functions (`upfirdn`, `resample_poly`, `resample_poly_kaiser`, `resample_fourier`, `savgol_coeffs`, `savgol_filter`, `gaussian_kernel`, `gaussian_filter_1d`, 2d and 3d, with their `_u` forms and length helpers), for `double` and `float`.
- Go: added resampling (`Upfirdn`, `ResamplePoly`, `ResamplePolyKaiser`, `ResampleFourier` and their helpers), Savitzky-Golay smoothing and Gaussian filters.
- MATLAB, Octave and the Excel XLL: added the resampling and smoothing functions (22 names; MATLAB and Octave take `double` and `single`, the XLL takes `double`); tests replay `tests/data/resample.tsv` and `tests/data/smoothing.tsv`; `docs/bindings-coverage.mjs` now checks MATLAB and the XLL.
- Fortran and COBOL: added the resampling and smoothing functions (all 44 of `ricemath_conv.h`, `double` and `float`); `docs/bindings-coverage.mjs` no longer leaves them out. 
- Ada: added the generic packages `Ricemath_Conv.Resample` and `Ricemath_Conv.Smoothing` with the same functions.
- New `peaks` module (Rust, Go, Ada, JavaScript and Excel): `find_peaks` (position, height, prominence, bases, width), trapezoid areas with and without a local baseline, resolution, noise and signal-to-noise ratio, and `_u` forms; no change to present results.

- New `baseline` module (Rust, Go, Ada, JavaScript and Excel): baseline by two ranges, clipped polynomial, penalized least squares with asymmetric weights, and blank subtraction with a `_u` form; no change to present functions.

- New `smoothing` module (Rust only): Savitzky-Golay weights and filter (edge modes reflect, nearest, constant, periodic and polynomial fit), Gaussian filters in 1, 2 and 3 dimensions with derivative orders 0 to 2, and `_u` forms for the 1-D filters; no change to present functions.

- New `resample` module (Rust only): `upfirdn`, polyphase `resample_poly` with a Kaiser low-pass filter, `resample_fourier`, and `_u` forms; no change to present functions.

- Direct convolution and correlation compute 16 outputs together for finite inputs, preserving scalar result bits. Automatic method estimates and scratch lengths stay the same.

- New `uncertainty` module: `_u` forms of the convolution, correlation, Wiener and Tikhonov GCV functions with `std_dev`; real samples only.

## Python 0.1.2 — 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Rust 0.1.2 — 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Python 0.1.1 — 2026-12-13

- Install the Python package as `pyrmathconv` from PyPI.
- Filter signals, find pattern matches, and estimate a signal before filtering through the C library.
- Use real or complex samples. Supply Python lists or compatible arrays.
- See [the Python guide](docs/python.md) for use and error handling.

## JavaScript 0.1.1 — 2026-12-10

- Install `@ricemath/conv` from npm for JavaScript or TypeScript.
- Use the WebAssembly module through the JavaScript wrapper for signal filtering and recovery.
- See [the JavaScript guide](wasm/js/README.md) for setup and an example.

## Rust 0.1.1 — 2026-12-08

- Use the `ricemath-conv` crate from crates.io.
- This patch release keeps the convolution, correlation, streaming, and recovery API of 0.1.0.

## Rust 0.1.0 — 2026-12-07

- Filter a signal with direct sums, a fast Fourier transform (FFT), or overlap-add, which filters smaller blocks.
- Find where a known pattern matches a signal with correlation.
- Select all outputs with `Full`, keep the signal length with `Same`, or keep only positions where the kernel fits with `Valid`.
- Filter or compare repeating signals with circular convolution and correlation.
- Filter incoming blocks with `OverlapSave`, or call `overlap_save` for a complete record.
- Let `convolve_auto` or `correlate_auto` choose a method from a fixed estimate of the work.
- Estimate a signal before a known circular filter with `wiener_deconvolve` and a supplied signal-to-noise ratio.
- Use length helpers to reserve output and temporary work space. All main functions are available at the crate root.
- Use `f32`, `f64`, or complex samples. The library allocates no memory and supports `no_std` without the default `std` feature.
- Check `Error::InvalidInput` for an invalid argument or `Error::NoValue` for a length that is too large.

- The FFT stores its twiddle factors in bit-reversed slot order; output bits are unchanged.
