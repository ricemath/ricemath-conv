# Fortran package ricemath_conv

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This package works on lists of numbers, such as a day of temperature readings.
It smooths them, finds patterns in them, and undoes blurring.
You can use it to remove hiss from a recording, to sharpen a blurred instrument reading, or to find an echo in a received signal.
It is a Fortran 2008 layer over the C library of `ricemath-conv`.
Each call takes `real(c_double)` arrays and gives back a status code.

## Install

You need `gfortran`, `fpm` and a Rust toolchain.
From a clone of the repository, build the C library, then build and test the package:

```sh
bash fortran/run_tests.sh
```

To use the package in your own `fpm` project, add it as a dependency by path, and link the static C library `libricemath_conv_capi.a` from `target/release` with `--whole-archive`.
The file `fortran/run_tests.sh` shows the link flags.

## Quick start

The program below convolves a signal with a kernel, and then makes one error on purpose.
The text under the program is the output that it prints.
All numbers are test numbers and have no unit.

<!-- code of fortran/examples/quick_start.f90 -->

```fortran
program quick_start
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_conv
  implicit none
  real(c_double) :: signal(3), kernel(2)
  real(c_double), allocatable :: out(:)
  integer :: stat
  character(len=120) :: message

  signal = [1.0_c_double, 2.0_c_double, 3.0_c_double]
  kernel = [1.0_c_double, 1.0_c_double]
  call rm_convolve(signal, kernel, rm_full, out, stat, message)
  print '(a,i0)', "status=", stat
  print '(a,*(f4.1,1x))', "convolve=", out
  call rm_convolve(signal, [real(c_double) ::], rm_full, out, stat, message)
  print '(a,i0)', "status=", stat
  print '(a)', trim(message)
end program quick_start
```

```text
status=0
convolve= 1.0  3.0  5.0  3.0
status=1
invalid_input: k: must not be empty
```

## How to read an error

Every call returns a status in `stat`. `rm_ok` is 0 and means success.
Any other value means the call failed, and `out` is not set.
The optional `message` argument holds the kind of the error, the argument that is wrong and the reason, as in the output above.
The kinds are `rm_invalid_input` (1, a bad argument), `rm_no_value` (2), `rm_null_pointer` (3), `rm_panic` (4) and `rm_unknown_error` (5).
Use `rm_error_kind(stat)` and `rm_error_kind_name(stat)` to turn a status into a kind and a name.

## Units

Samples have the unit of the caller; kernels have the unit of the caller's kernel.
A convolution result has the product unit.
A standard uncertainty has the unit of its value.
Lengths and modes have no unit.
The modes are `rm_full`, `rm_same` and `rm_valid`.

## Functions

The functions below follow the guide in [functions.md](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/functions.md).
The high-level calls (`rm_convolve` and the others in module `ricemath_conv`) take Fortran arrays, size the result themselves and return it in an allocatable array.
Every other function is in module `ricemath_conv_c` as the C function `rm_conv_<name>`; pass caller-owned arrays and `integer(c_size_t)` counts in C order.
The table of all C arguments is in [fortran.md](https://github.com/ricemath/ricemath-conv/blob/main/docs/fortran.md).

### convolve

**In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

**Call:** `call rm_convolve(...)` in module `ricemath_conv`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`.

### correlate

**In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

**Call:** `call rm_correlate(...)` in module `ricemath_conv`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`.

### fftconvolve

**In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

**Call:** `call rm_fftconvolve(...)` in module `ricemath_conv`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.
- `scratch`: temporary complex elements; at least `fft_scratch_len(x.len(), k.len())`.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

### fftcorrelate

**In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

**Call:** `call rm_fftcorrelate(...)` in module `ricemath_conv`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.
- `scratch`: temporary complex elements; at least `fft_scratch_len(x.len(), k.len())`.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

### oaconvolve

**In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

**Call:** `call rm_oaconvolve(...)` in module `ricemath_conv`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.
- `scratch`: temporary complex elements; at least `oa_scratch_len(x.len(), k.len())`.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

### oacorrelate

**In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

**Call:** `call rm_oacorrelate(...)` in module `ricemath_conv`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.
- `scratch`: temporary complex elements; at least `oa_scratch_len(x.len(), k.len())`.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

### convolve_auto

**In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

**Call:** `call rm_convolve_auto(...)` in module `ricemath_conv`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.
- `scratch`: temporary complex elements; at least `fft_scratch_len(x.len(), k.len())`; required even for a direct choice.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

### correlate_auto

**In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

**Call:** `call rm_correlate_auto(...)` in module `ricemath_conv`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.
- `scratch`: temporary complex elements; at least `fft_scratch_len(x.len(), k.len())`; required even for a direct choice.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`.

### circular_convolve

**In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

**Call:** `call rm_circular_convolve(...)` in module `ricemath_conv`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; nonempty and no longer than `x`.
- `out`: output space in `U·V`; at least `x.len()` samples.

**Result:** Writes and returns `x.len()` samples in `U·V`.

**It fails when:** An input is empty, the kernel is longer than the signal, or output space is too short.

### circular_correlate

**In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

**Call:** `call rm_circular_correlate(...)` in module `ricemath_conv`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; nonempty and no longer than `x`.
- `out`: output space in `U·V`; at least `x.len()` samples.

**Result:** Writes and returns `x.len()` samples in `U·V`.

**It fails when:** An input is empty, the kernel is longer than the signal, or output space is too short.

### circular_convolve_2d

**In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

**Call:** `rm_conv_circular_convolve_2d` in module `ricemath_conv_c`.

**Inputs:**

- `x`: nonempty row-major grid in `U`; sample values are not restricted.
- `k`: nonempty row-major weights in `V`; each grid dimension must fit inside the corresponding signal dimension.
- `out`: output space in `U·V`; at least `x.len()` samples.
- `rows`: signal row count; positive and divides `x.len()` exactly.
- `k_rows`: kernel row count; positive and divides `k.len()` exactly.

**Result:** Writes and returns `x.len()` samples in `U·V`.

**It fails when:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short.

### circular_correlate_2d

**In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

**Call:** `rm_conv_circular_correlate_2d` in module `ricemath_conv_c`.

**Inputs:**

- `x`: nonempty row-major grid in `U`; sample values are not restricted.
- `k`: nonempty row-major weights in `V`; each grid dimension must fit inside the corresponding signal dimension.
- `out`: output space in `U·V`; at least `x.len()` samples.
- `rows`: signal row count; positive and divides `x.len()` exactly.
- `k_rows`: kernel row count; positive and divides `k.len()` exactly.

**Result:** Writes and returns `x.len()` samples in `U·V`.

**It fails when:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short.

### convolve_batch

**In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

**Call:** `rm_conv_convolve_batch` in module `ricemath_conv_c`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs the kernel to fit every record.
- `out`: samples in `U·V`; space for the sum of `output_len` over all records.
- `lens`: sample counts for consecutive records within `x`; nonempty, all positive, with a checked sum equal to `x.len()`.
- `scratch`: complex work elements; at least `fft_scratch_len(max(lens), k.len())`.

**Result:** Writes each record result in record order and returns their total sample count.

**It fails when:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.len()` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `usize`.

### correlate_batch

**In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

**Call:** `rm_conv_correlate_batch` in module `ricemath_conv_c`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs the kernel to fit every record.
- `out`: samples in `U·V`; space for the sum of `output_len` over all records.
- `lens`: sample counts for consecutive records within `x`; nonempty, all positive, with a checked sum equal to `x.len()`.
- `scratch`: complex work elements; at least `fft_scratch_len(max(lens), k.len())`.

**Result:** Writes each record result in record order and returns their total sample count.

**It fails when:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.len()` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `usize`.

### convolve_axis

**In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

**Call:** `rm_conv_convolve_axis` in module `ricemath_conv_c`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs the kernel to fit the selected axis.
- `out`: samples in `U·V`; at least the product of the unchanged dimension and `output_len(shape[axis], k.len(), mode)`.
- `shape`: `[rows, cols]`, in samples; both positive; their checked product equals `x.len()`.
- `axis`: `0` for columns or `1` for rows.
- `scratch`: complex work elements; at least `fft_scratch_len(shape[axis], k.len())`.
- `lane`: temporary samples; for axis 0, at least `shape[0] + m`, where `m = output_len(shape[0], k.len(), mode)`; axis 1 accepts an empty buffer.

**Result:** Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.

**It fails when:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `x.len()` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed `usize`.

### correlate_axis

**In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

**Call:** `rm_conv_correlate_axis` in module `ricemath_conv_c`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs the kernel to fit the selected axis.
- `out`: samples in `U·V`; at least the product of the unchanged dimension and `output_len(shape[axis], k.len(), mode)`.
- `shape`: `[rows, cols]`, in samples; both positive; their checked product equals `x.len()`.
- `axis`: `0` for columns or `1` for rows.
- `scratch`: complex work elements; at least `fft_scratch_len(shape[axis], k.len())`.
- `lane`: temporary samples; for axis 0, at least `shape[0] + m`, where `m = output_len(shape[0], k.len(), mode)`; axis 1 accepts an empty buffer.

**Result:** Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.

**It fails when:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `x.len()` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed `usize`.

### overlap_save

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Call:** `call rm_overlap_save(...)` in module `ricemath_conv`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `out`: output space in `U·V`; at least `x.len() + k.len() - 1` samples.
- `history`: temporary samples in `U`; exactly `k.len() - 1` elements.
- `block`: input group length in samples; at least 1.
- `scratch`: complex work elements; at least `stream_scratch_len(k.len(), block)`.

**Result:** Writes and returns `x.len() + k.len() - 1` samples and resets history.

**It fails when:** An input is empty, history has the wrong length, or output space is too short. Block can be zero or scratch can be too short. A required length can exceed `usize`.

### direct_fir

**In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

**Call:** `rm_conv_direct_fir` in module `ricemath_conv_c`.

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `out`: output space in `U·V`; at least `x.len() + k.len() - 1` samples.
- `history`: temporary samples in `U`; exactly `k.len() - 1` elements.

**Result:** Writes and returns `x.len() + k.len() - 1` samples and resets history.

**It fails when:** An input is empty, history has the wrong length, or output space is too short. A required length can exceed `usize`.

### wiener_deconvolve

**In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

**Call:** `call rm_wiener_deconvolve(...)` in module `ricemath_conv`.

**Inputs:**

- `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.len()` elements; sample values are not restricted.
- `snr`: signal-to-noise power ratio; no unit; finite and greater than zero.
- `out`: space in `U`; at least `y.len()` samples.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Writes and returns `y.len()` estimated samples in `U`; the model joins the end to the start.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `usize`.

### wiener_deconvolve_nsr

**In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

**Call:** `rm_conv_wiener_deconvolve_nsr` in module `ricemath_conv_c`.

**Inputs:**

- `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.len()` elements; sample values are not restricted.
- `nsr`: noise-to-signal power ratios; no unit; exactly `y.len()` finite positive values in FFT bin order.
- `out`: space in `U`; at least `y.len()` samples.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Writes and returns `y.len()` estimated samples in `U`; the model joins the end to the start.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range and array length. Scratch length can exceed `usize`.

### tikhonov_gcv

**In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

**Call:** `rm_conv_tikhonov_gcv` in module `ricemath_conv_c`.

**Inputs:**

- `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.len()` elements; sample values are not restricted.
- `lambda`: smoothing strength; no unit; finite and greater than zero.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Returns one GCV score in squared observation units (`U²`); smaller scores indicate a better setting by this rule.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `usize`.

### tikhonov_lcurve

**In plain words:** Estimates a record before a known filter blurred it, and picks the smoothing strength itself. Use it when you have no good value for the strength.

**Call:** `rm_conv_tikhonov_lcurve` in module `ricemath_conv_c`.

**Inputs:**

- `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.len()` elements.
- `out`: space in `U`; at least `y.len()` samples.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Writes `y.len()` estimated samples and returns the chosen strength, with no unit. The strength is at the corner of the L-curve, the point where the curve bends most.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. It also fails when the curve has no corner: a zero signal or kernel, a straight curve, or a bend at the end of the tested range.

### tikhonov_lcurve_u

**In plain words:** Does the same as `tikhonov_lcurve` and also tells you how uncertain each estimated sample is. Use it when each observation has a known uncertainty.

**Call:** `rm_conv_tikhonov_lcurve_u` in module `ricemath_conv_c`.

**Inputs:**

- `y`, `k`: as for `tikhonov_lcurve`.
- `std_dev`: uncertainty of each observation in `U`; one value for all or one for each; finite and not negative.
- `out`, `out_std`: space in `U`; at least `y.len()` samples each.
- `work`: real work elements; at least `2 * y.len()` samples.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Writes the same estimate as `tikhonov_lcurve`, with the same bits, and one standard uncertainty for each sample. Returns the strength. Errors of two observations are independent, and the strength is treated as fixed.

**It fails when:** `tikhonov_lcurve` fails, or `std_dev` has a wrong length or a value that is negative or not finite (the error names `std_dev`), or a buffer is too short.

### richardson_lucy

**In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

**Call:** `rm_conv_richardson_lucy` in module `ricemath_conv_c`.

**Inputs:**

- `y`: real `f32` or `f64` samples in `U`; nonempty, finite, and nonnegative.
- `k`: real weights with no unit; nonempty, finite, nonnegative, no longer than `y`, and with sum greater than zero.
- `iterations`: correction count; at least 1; no unit.
- `out`: space in `U`; at least `y.len()` samples.
- `scratch`: real work elements; at least `2 * y.len()` samples.

**Result:** Writes and returns `y.len()` estimated samples in `U` for a circular filter model.

**It fails when:** A sample or length violates the stated range, the kernel sum is not positive, the iteration count is zero, or a buffer is too short. Work length can exceed `usize`.

### method_cost

**In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

**Call:** `rm_conv_method_cost` in module `ricemath_conv_c`.

**Inputs:**

- `method`: `Direct`, `Fft`, or `OverlapAdd`; no unit.
- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.
- `complex`: true for complex samples, false for real samples; no unit.

**Result:** Returns an estimated real-operation count, capped at `usize::MAX`; it is not a time in seconds.

**It fails when:** Either input length is zero, or the selected transform method needs a transform length that exceeds `usize`. Direct counts saturate without failure.

### choose_method

**In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

**Call:** `rm_conv_choose_method` in module `ricemath_conv_c`.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.
- `complex`: true for complex samples, false for real samples; no unit.
- `finite`: true only when all input samples are finite; no unit.

**Result:** Returns `Direct`, `Fft`, or `OverlapAdd`; ties prefer them in that order. A false `finite` selects `Direct`.

**It fails when:** Either input length is zero; unavailable transform sizes are skipped.

### output_len

**In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

**Call:** `call rm_output_len(...)` in module `ricemath_conv`.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` requires `nk <= nx`.

**Result:** Returns a sample count: `nx + nk - 1` for Full, `nx` for Same, or `nx - nk + 1` for Valid.

**It fails when:** Either length is zero, Valid has `nk > nx`, or the Full length exceeds `usize`.

### fft_len

**In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

**Call:** `call rm_fft_len(...)` in module `ricemath_conv`.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns the smallest power of two at least `nx + nk - 1`, in samples.

**It fails when:** Either length is zero or the full length or its next power of two exceeds `usize`.

### fft_scratch_len

**In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

**Call:** `call rm_fft_scratch_len(...)` in module `ricemath_conv`.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns `2 * L + L / 2` complex elements, where `L = fft_len(nx, nk)`.

**It fails when:** Either length is zero or the transform or work length exceeds `usize`.

### oa_block_len

**In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

**Call:** `call rm_oa_block_len(...)` in module `ricemath_conv`.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns an FFT length `N` in samples. It is the smaller of `fft_len(nx, nk)` and the next power of two at least `8 * nk`; if the latter cannot fit, it uses the full FFT length. Each block holds `N - nk + 1` input samples.

**It fails when:** Either length is zero or the full transform length exceeds `usize`.

### oa_scratch_len

**In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

**Call:** `call rm_oa_scratch_len(...)` in module `ricemath_conv`.

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns `2 * N + N / 2` complex elements, where `N = oa_block_len(nx, nk)`.

**It fails when:** Either length is zero or a required transform or work length exceeds `usize`.

### stream_scratch_len

**In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

**Call:** `call rm_stream_scratch_len(...)` in module `ricemath_conv`.

**Inputs:**

- `nk`: kernel length in samples; at least 1.
- `block`: maximum group length in samples; at least 1.

**Result:** Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`.

**It fails when:** Either input is zero or a required length exceeds `usize`.

### wiener_scratch_len

**In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

**Call:** `call rm_wiener_scratch_len(...)` in module `ricemath_conv`.

**Inputs:**

- `ny`: observed signal length in samples; a nonzero power of two.

**Result:** Returns `2 * ny + ny / 2` complex elements.

**It fails when:** The length is zero, is not a power of two, or the work length exceeds `usize`.

### convolve_exact

**In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

**Call:** `rm_conv_convolve_exact` in module `ricemath_conv_c`.

**Inputs:**

- `x`: `i64` signal values; nonempty.
- `k`: `i64` weights; nonempty.
- `out`: `i128` space; at least `x.len() + k.len() - 1` elements.
- `scratch`: `u64` work elements; at least `exact_scratch_len(x.len(), k.len())`.

**Result:** Writes and returns `x.len() + k.len() - 1` exact sums as `i128`.

**It fails when:** An input is empty, a buffer is too short, or the result could pass the `i128` range (the bound is the shorter length times the largest absolute value of each input). It fails before any work. A transform longer than 2^23 also fails.

### exact_scratch_len

**In plain words:** Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.

**Call:** `rm_conv_exact_scratch_len` in module `ricemath_conv_c`.

**Inputs:**

- `nx`: signal length in samples; at least 1.
- `nk`: kernel length in samples; at least 1.

**Result:** Returns 0 when direct sums are used, else `2 * L + 5 * (nx + nk - 1)` elements, where `L` is the smallest power of two at least `nx + nk - 1`.

**It fails when:** Either length is zero, a length exceeds `usize`, or the transform is longer than 2^23.

### circular_convolve_3d

**In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

**Call:** `rm_conv_circular_convolve_3d` in module `ricemath_conv_c`.

**Inputs:**

- `x`: signal samples in row-major order, with the last index fastest; nonempty.
- `shape`: three positive sizes whose product is `x.len()`.
- `k`: weights, nonempty; `k_shape`: three positive sizes whose product is `k.len()`, none larger than `shape`.
- `out`: space; at least `x.len()` samples.

**Result:** Writes and returns `x.len()` samples with the shape of `x`.

**It fails when:** A size or product is wrong (the error names `shape` or `k_shape`), the kernel is larger on an axis, or `out` is too short.

### convolve_3d

**In plain words:** Filters a block of values in three directions. Use it for a volume of measurements.

**Call:** `rm_conv_convolve_3d` in module `ricemath_conv_c`.

**Inputs:**

- `x`, `shape`, `k`, `k_shape`: as for `circular_convolve_3d`.
- `mode`: `Full`, `Same` or `Valid`, applied on each axis as `convolve_axis` does.
- `out`: space; at least `output_len_3d(shape, k_shape, mode)` samples.

**Result:** Writes and returns the number of output samples in row-major order.

**It fails when:** A size or product is wrong, the mode is `Valid` and the kernel is longer than the signal on an axis (the error names `k`), or `out` is too short.

### convolve_3d_u

**In plain words:** Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when each sample has a known uncertainty.

**Call:** `rm_conv_convolve_3d_u` in module `ricemath_conv_c`.

**Inputs:**

- `x`, `shape`, `k`, `k_shape`, `mode`, `out`: as for `convolve_3d`.
- `sd`: `std_dev` for the signal and `std_dev_k` for the kernel; one value for all or one for each sample; finite and not negative.
- `out_std`: space for one uncertainty for each output.
- `work`: real work elements; at least `u3_work_len(shape, k_shape, mode)`.

**Result:** Writes the same values as `convolve_3d`, with the same bits, and the standard uncertainty of each output. Errors of two samples are independent.

**It fails when:** `convolve_3d` fails, a value of `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it), or a buffer is too short.

### output_len_3d

**In plain words:** Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.

**Call:** `rm_conv_output_len_3d` in module `ricemath_conv_c`.

**Inputs:**

- `shape`: three signal sizes; `k_shape`: three kernel sizes; `mode`: `Full`, `Same` or `Valid`.

**Result:** Returns the product of the output sizes of the three axes.

**It fails when:** The size rules of `output_len` fail on an axis or the product exceeds `usize`.

### u3_work_len

**In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

**Call:** `rm_conv_u3_work_len` in module `ricemath_conv_c`.

**Inputs:**

- `shape`: three signal sizes; `k_shape`: three kernel sizes; `mode`: `Full`, `Same` or `Valid`.

**Result:** Returns `2 * nx + 2 * nk + nout` elements, with `nx` and `nk` the sample counts of the signal and the kernel.

**It fails when:** `output_len_3d` fails or the sum exceeds `usize`.

### convolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_convolve_u` in module `ricemath_conv_c`.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### correlate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_correlate_u` in module `ricemath_conv_c`.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### fftconvolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_fftconvolve_u` in module `ricemath_conv_c`.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### fftcorrelate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_fftcorrelate_u` in module `ricemath_conv_c`.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### oaconvolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_oaconvolve_u` in module `ricemath_conv_c`.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### oacorrelate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_oacorrelate_u` in module `ricemath_conv_c`.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### circular_convolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_circular_convolve_u` in module `ricemath_conv_c`.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### circular_correlate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_circular_correlate_u` in module `ricemath_conv_c`.

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### u_work_len

**In plain words:** Gives the size of the work space that the `_u` functions need.

**Call:** `rm_conv_u_work_len` in module `ricemath_conv_c`.

**Inputs:**

- `nx`, `nk`: signal and kernel lengths.
- `mode`: `Full`, `Same`, or `Valid`.

**Result:** Returns `2 nx + 2 nk + nout` work samples.

**It fails when:** The mode rules of `output_len` fail.

### wiener_deconvolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_wiener_deconvolve_u` in module `ricemath_conv_c`.

**Inputs:**

- `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.len()` and `2 y.len()`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### wiener_deconvolve_nsr_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_wiener_deconvolve_nsr_u` in module `ricemath_conv_c`.

**Inputs:**

- `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.len()` and `2 y.len()`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### tikhonov_gcv_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_tikhonov_gcv_u` in module `ricemath_conv_c`.

**Inputs:**

- `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.len()` and `2 y.len()`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

<!-- resampling-and-smoothing -->

## Resampling and smoothing

Every function below is in the C header and in `ricemath_conv_c` (module of `fortran/src/ricemath_conv_c.f90`, C arguments in the order of the header).
The `_f32` names take and give `float`; the others take `double`.
Sizes and counts are whole numbers of samples. Samples have the unit of your signal; `up`, `down`, `half_width`, `window`, `degree` and `deriv` have no unit; `delta` is the sample spacing; `sigma` is in samples; `beta` and `truncate` have no unit.
Edge rule `edge`: 0 reflect, 1 nearest, 2 constant, 3 periodic, 4 polynomial (`savgol_filter` only).
**Result:** the status (0 is success) and, through `written` or `out`, the number of samples written.
**It fails when:** an argument is not valid (for example `up` or `down` is 0, a length is 0, or a buffer is too short). The status is not 0, `written` is not changed, and the detail names the argument; `rm_conv_error_kind` gives the kind.
Length helpers (`*_len`, `*_work_len`) tell you how large to make each buffer.

| C name | Fortran name | Purpose | Arguments (C order) |
|---|---|---|---|
| `rm_conv_upfirdn_len` | `rm_conv_upfirdn_len` | Core `upfirdn_len` length helper | nx, nh, up, down, out, detail |
| `rm_conv_upfirdn_len_f32` | `rm_conv_upfirdn_len_f32` | Core `upfirdn_len` length helper | nx, nh, up, down, out, detail |
| `rm_conv_resample_poly_len` | `rm_conv_resample_poly_len` | Core `resample_poly_len` length helper | nx, up, down, out, detail |
| `rm_conv_resample_poly_len_f32` | `rm_conv_resample_poly_len_f32` | Core `resample_poly_len` length helper | nx, up, down, out, detail |
| `rm_conv_kaiser_filter_len` | `rm_conv_kaiser_filter_len` | Core `kaiser_filter_len` length helper | up, down, half_width, out, detail |
| `rm_conv_kaiser_filter_len_f32` | `rm_conv_kaiser_filter_len_f32` | Core `kaiser_filter_len` length helper | up, down, half_width, out, detail |
| `rm_conv_upfirdn` | `rm_conv_upfirdn` | Core `upfirdn`; returns the written sample count | x, nx, h, nh, up, down, out, nout, written, detail |
| `rm_conv_upfirdn_f32` | `rm_conv_upfirdn_f32` | Core `upfirdn`; returns the written sample count | x, nx, h, nh, up, down, out, nout, written, detail |
| `rm_conv_upfirdn_u` | `rm_conv_upfirdn_u` | Core `upfirdn_u`; independent standard uncertainties in sample units | x, nx, h, nh, up, down, std_dev, nstd_dev, out, nout, out_std, nout_std, written, detail |
| `rm_conv_upfirdn_u_f32` | `rm_conv_upfirdn_u_f32` | Core `upfirdn_u`; independent standard uncertainties in sample units | x, nx, h, nh, up, down, std_dev, nstd_dev, out, nout, out_std, nout_std, written, detail |
| `rm_conv_kaiser_lowpass` | `rm_conv_kaiser_lowpass` | Core `kaiser_lowpass`; returns the written filter length | up, down, half_width, beta, h, nh, written, detail |
| `rm_conv_kaiser_lowpass_f32` | `rm_conv_kaiser_lowpass_f32` | Core `kaiser_lowpass`; returns the written filter length | up, down, half_width, beta, h, nh, written, detail |
| `rm_conv_resample_poly` | `rm_conv_resample_poly` | Core `resample_poly`; returns the written sample count | x, nx, up, down, h, nh, out, nout, written, detail |
| `rm_conv_resample_poly_f32` | `rm_conv_resample_poly_f32` | Core `resample_poly`; returns the written sample count | x, nx, up, down, h, nh, out, nout, written, detail |
| `rm_conv_resample_poly_u` | `rm_conv_resample_poly_u` | Core `resample_poly_u`; independent standard uncertainties in sample units | x, nx, up, down, h, nh, std_dev, nstd_dev, out, nout, out_std, nout_std, written, detail |
| `rm_conv_resample_poly_u_f32` | `rm_conv_resample_poly_u_f32` | Core `resample_poly_u`; independent standard uncertainties in sample units | x, nx, up, down, h, nh, std_dev, nstd_dev, out, nout, out_std, nout_std, written, detail |
| `rm_conv_resample_poly_kaiser` | `rm_conv_resample_poly_kaiser` | Core `resample_poly_kaiser`; the filter buffer receives the designed filter | x, nx, up, down, half_width, beta, out, nout, filter, nfilter, written, detail |
| `rm_conv_resample_poly_kaiser_f32` | `rm_conv_resample_poly_kaiser_f32` | Core `resample_poly_kaiser`; the filter buffer receives the designed filter | x, nx, up, down, half_width, beta, out, nout, filter, nfilter, written, detail |
| `rm_conv_resample_fourier` | `rm_conv_resample_fourier` | Core `resample_fourier`; returns the written sample count | x, nx, out, nout, written, detail |
| `rm_conv_resample_fourier_f32` | `rm_conv_resample_fourier_f32` | Core `resample_fourier`; returns the written sample count | x, nx, out, nout, written, detail |
| `rm_conv_resample_fourier_u` | `rm_conv_resample_fourier_u` | Core `resample_fourier_u`; independent standard uncertainties in sample units | x, nx, std_dev, nstd_dev, out, nout, out_std, nout_std, written, detail |
| `rm_conv_resample_fourier_u_f32` | `rm_conv_resample_fourier_u_f32` | Core `resample_fourier_u`; independent standard uncertainties in sample units | x, nx, std_dev, nstd_dev, out, nout, out_std, nout_std, written, detail |
| `rm_conv_savgol_coeffs_work_len` | `rm_conv_savgol_coeffs_work_len` | Core `savgol_coeffs_work_len` length helper, in `double` words | window, degree, out, detail |
| `rm_conv_savgol_coeffs_work_len_f32` | `rm_conv_savgol_coeffs_work_len_f32` | Core `savgol_coeffs_work_len` length helper, in `double` words | window, degree, out, detail |
| `rm_conv_savgol_filter_work_len` | `rm_conv_savgol_filter_work_len` | Core `savgol_filter_work_len` length helper, in `double` words | window, degree, out, detail |
| `rm_conv_savgol_filter_work_len_f32` | `rm_conv_savgol_filter_work_len_f32` | Core `savgol_filter_work_len` length helper, in `double` words | window, degree, out, detail |
| `rm_conv_gaussian_kernel_len` | `rm_conv_gaussian_kernel_len` | Core `gaussian_kernel_len` length helper | sigma, truncate, out, detail |
| `rm_conv_gaussian_kernel_len_f32` | `rm_conv_gaussian_kernel_len_f32` | Core `gaussian_kernel_len` length helper | sigma, truncate, out, detail |
| `rm_conv_savgol_coeffs` | `rm_conv_savgol_coeffs` | Core `savgol_coeffs`; the work buffer holds `double` values; returns the written count | window, degree, deriv, delta, coeffs, ncoeffs, work, nwork, written, detail |
| `rm_conv_savgol_coeffs_f32` | `rm_conv_savgol_coeffs_f32` | Core `savgol_coeffs`; the work buffer holds `double` values; returns the written count | window, degree, deriv, delta, coeffs, ncoeffs, work, nwork, written, detail |
| `rm_conv_savgol_filter` | `rm_conv_savgol_filter` | Core `savgol_filter`; edge 0..4 is reflect, nearest, constant, periodic, polynomial; the work buffer holds `double` values | x, nx, window, degree, deriv, delta, edge, cval, out, nout, work, nwork, written, detail |
| `rm_conv_savgol_filter_f32` | `rm_conv_savgol_filter_f32` | Core `savgol_filter`; edge 0..4 is reflect, nearest, constant, periodic, polynomial; the work buffer holds `double` values | x, nx, window, degree, deriv, delta, edge, cval, out, nout, work, nwork, written, detail |
| `rm_conv_savgol_filter_u` | `rm_conv_savgol_filter_u` | Core `savgol_filter_u`; independent standard uncertainties in sample units | x, nx, window, degree, deriv, delta, edge, cval, std_dev, nstd_dev, out, nout, out_std, nout_std, work, nwork, written, detail |
| `rm_conv_savgol_filter_u_f32` | `rm_conv_savgol_filter_u_f32` | Core `savgol_filter_u`; independent standard uncertainties in sample units | x, nx, window, degree, deriv, delta, edge, cval, std_dev, nstd_dev, out, nout, out_std, nout_std, work, nwork, written, detail |
| `rm_conv_gaussian_kernel` | `rm_conv_gaussian_kernel` | Core `gaussian_kernel`; returns the written kernel length | sigma, order, truncate, kernel, nkernel, written, detail |
| `rm_conv_gaussian_kernel_f32` | `rm_conv_gaussian_kernel_f32` | Core `gaussian_kernel`; returns the written kernel length | sigma, order, truncate, kernel, nkernel, written, detail |
| `rm_conv_gaussian_filter_1d` | `rm_conv_gaussian_filter_1d` | Core `gaussian_filter_1d`; edge 0..3 is reflect, nearest, constant, periodic | x, nx, sigma, order, truncate, edge, cval, kernel, nkernel, out, nout, written, detail |
| `rm_conv_gaussian_filter_1d_f32` | `rm_conv_gaussian_filter_1d_f32` | Core `gaussian_filter_1d`; edge 0..3 is reflect, nearest, constant, periodic | x, nx, sigma, order, truncate, edge, cval, kernel, nkernel, out, nout, written, detail |
| `rm_conv_gaussian_filter_1d_u` | `rm_conv_gaussian_filter_1d_u` | Core `gaussian_filter_1d_u`; independent standard uncertainties in sample units | x, nx, sigma, order, truncate, edge, cval, std_dev, nstd_dev, kernel, nkernel, out, nout, out_std, nout_std, written, detail |
| `rm_conv_gaussian_filter_1d_u_f32` | `rm_conv_gaussian_filter_1d_u_f32` | Core `gaussian_filter_1d_u`; independent standard uncertainties in sample units | x, nx, sigma, order, truncate, edge, cval, std_dev, nstd_dev, kernel, nkernel, out, nout, out_std, nout_std, written, detail |
| `rm_conv_gaussian_filter_2d` | `rm_conv_gaussian_filter_2d` | Core `gaussian_filter_2d`; `shape` has two `size_t` values; `sigma` two reals; `order` two `size_t` values | x, nx, shape, sigma, order, truncate, edge, cval, kernel, nkernel, work, nwork, out, nout, written, detail |
| `rm_conv_gaussian_filter_2d_f32` | `rm_conv_gaussian_filter_2d_f32` | Core `gaussian_filter_2d`; `shape` has two `size_t` values; `sigma` two reals; `order` two `size_t` values | x, nx, shape, sigma, order, truncate, edge, cval, kernel, nkernel, work, nwork, out, nout, written, detail |
| `rm_conv_gaussian_filter_3d` | `rm_conv_gaussian_filter_3d` | Core `gaussian_filter_3d`; `shape` has three `size_t` values; `sigma` three reals; `order` three `size_t` values | x, nx, shape, sigma, order, truncate, edge, cval, kernel, nkernel, work, nwork, out, nout, written, detail |
| `rm_conv_gaussian_filter_3d_f32` | `rm_conv_gaussian_filter_3d_f32` | Core `gaussian_filter_3d`; `shape` has three `size_t` values; `sigma` three reals; `order` three `size_t` values | x, nx, shape, sigma, order, truncate, edge, cval, kernel, nkernel, work, nwork, out, nout, written, detail |

Example (`fortran/examples/resample.f90`):

```text
status=0 length=4
status=0 written=4
upfirdn= 1.0  3.0  5.0  3.0
status=1281
```

<!-- /resampling-and-smoothing -->

<!-- baseline-and-peaks -->

## Baseline and peaks

These functions remove a baseline from a curve, find peaks and measure them. Each one has the same name as in the C library, with a form for `real(c_double)` and a form with the ending `_f32` for `real(c_float)`. A peak is the type `rm_peak` (`rm_peak_f32` for single precision). Its parts are `index`, `position`, `height`, `fit_height`, `prominence`, `left_base`, `right_base`, `width`, `left_x` and `right_x`. The functions that end in `_u` also take a standard uncertainty for each input and give the standard uncertainty of the result in `out_std`. Each function returns a status: 0 is success, and any other value is an error kind (see How to read an error).

| Function | What it does | Arguments |
|---|---|---|
| `rm_conv_baseline_asls_work_len` | Core `baseline_asls_work_len` length helper, in `double` words. | n, out, detail |
| `rm_conv_baseline_asls_work_len_f32` | Core `baseline_asls_work_len` length helper, in `double` words. | n, out, detail |
| `rm_conv_baseline_two_ranges` | Core `baseline_two_ranges`; `left` and `right` are [low, high] pairs; returns the sample count. | x, nx, y, ny, left, right, baseline, nbaseline, corrected, ncorrected, written, detail |
| `rm_conv_baseline_two_ranges_f32` | Core `baseline_two_ranges`; `left` and `right` are [low, high] pairs; returns the sample count. | x, nx, y, ny, left, right, baseline, nbaseline, corrected, ncorrected, written, detail |
| `rm_conv_baseline_polynomial` | Core `baseline_polynomial`; degree 0 to 8; `clips` rounds of clipping; returns the sample count. | x, nx, y, ny, degree, clips, baseline, nbaseline, corrected, ncorrected, written, detail |
| `rm_conv_baseline_polynomial_f32` | Core `baseline_polynomial`; degree 0 to 8; `clips` rounds of clipping; returns the sample count. | x, nx, y, ny, degree, clips, baseline, nbaseline, corrected, ncorrected, written, detail |
| `rm_conv_baseline_asls` | Core `baseline_asls`; the work buffer holds `double` values; returns the number of solves. | y, ny, lambda, p, max_iter, tol, baseline, nbaseline, corrected, ncorrected, work, nwork, written, detail |
| `rm_conv_baseline_asls_f32` | Core `baseline_asls`; the work buffer holds `double` values; returns the number of solves. | y, ny, lambda, p, max_iter, tol, baseline, nbaseline, corrected, ncorrected, work, nwork, written, detail |
| `rm_conv_baseline_blank` | Core `baseline_blank`; baseline = scale * blank; returns the sample count. | y, ny, blank, nblank, scale, baseline, nbaseline, corrected, ncorrected, written, detail |
| `rm_conv_baseline_blank_f32` | Core `baseline_blank`; baseline = scale * blank; returns the sample count. | y, ny, blank, nblank, scale, baseline, nbaseline, corrected, ncorrected, written, detail |
| `rm_conv_baseline_blank_u` | Core `baseline_blank_u`; independent standard uncertainties in sample units. | y, ny, blank, nblank, scale, std_y, nstd_y, std_blank, nstd_blank, baseline, nbaseline, corrected, ncorrected, out_std, nout_std, written, detail |
| `rm_conv_baseline_blank_u_f32` | Core `baseline_blank_u`; independent standard uncertainties in sample units. | y, ny, blank, nblank, scale, std_y, nstd_y, std_blank, nstd_blank, baseline, nbaseline, corrected, ncorrected, out_std, nout_std, written, detail |
| `rm_conv_find_peaks_work_len` | Core `find_peaks_work_len` length helper, in `size_t` words. | n, out, detail |
| `rm_conv_find_peaks_work_len_f32` | Core `find_peaks_work_len` length helper, in `size_t` words. | n, out, detail |
| `rm_conv_find_peaks` | Core `find_peaks`; `limits` holds `min_height`, `min_prominence`, `min_distance`, `min_width` and `width_fraction`, a value that is not finite means no limit; at most 512 peaks; returns the peak count. | x, nx, y, ny, limits, peaks, npeaks, work, nwork, written, detail |
| `rm_conv_find_peaks_f32` | Core `find_peaks`; `limits` holds `min_height`, `min_prominence`, `min_distance`, `min_width` and `width_fraction`, a value that is not finite means no limit; at most 512 peaks; returns the peak count. | x, nx, y, ny, limits, peaks, npeaks, work, nwork, written, detail |
| `rm_conv_peak_area` | Core `peak_area`; area of the curve between `lo` and `hi`. | x, nx, y, ny, lo, hi, value, detail |
| `rm_conv_peak_area_f32` | Core `peak_area`; area of the curve between `lo` and `hi`. | x, nx, y, ny, lo, hi, value, detail |
| `rm_conv_peak_area_baseline` | Core `peak_area_baseline`; area above the chord between the curve values at `lo` and `hi`. | x, nx, y, ny, lo, hi, value, detail |
| `rm_conv_peak_area_baseline_f32` | Core `peak_area_baseline`; area above the chord between the curve values at `lo` and `hi`. | x, nx, y, ny, lo, hi, value, detail |
| `rm_conv_peak_area_u` | Core `peak_area_u`; independent standard uncertainties of `y`. | x, nx, y, ny, std_y, nstd_y, lo, hi, value, out_std, detail |
| `rm_conv_peak_area_u_f32` | Core `peak_area_u`; independent standard uncertainties of `y`. | x, nx, y, ny, std_y, nstd_y, lo, hi, value, out_std, detail |
| `rm_conv_peak_area_baseline_u` | Core `peak_area_baseline_u`; independent standard uncertainties of `y`. | x, nx, y, ny, std_y, nstd_y, lo, hi, value, out_std, detail |
| `rm_conv_peak_area_baseline_u_f32` | Core `peak_area_baseline_u`; independent standard uncertainties of `y`. | x, nx, y, ny, std_y, nstd_y, lo, hi, value, out_std, detail |
| `rm_conv_peak_resolution` | Core `peak_resolution` of two peaks. | a, b, value, detail |
| `rm_conv_peak_resolution_f32` | Core `peak_resolution` of two peaks. | a, b, value, detail |
| `rm_conv_peak_resolution_u` | Core `peak_resolution_u`; `std_position` and `std_width` hold two values each. | a, b, std_position, std_width, value, out_std, detail |
| `rm_conv_peak_resolution_u_f32` | Core `peak_resolution_u`; `std_position` and `std_width` hold two values each. | a, b, std_position, std_width, value, out_std, detail |
| `rm_conv_noise_std` | Core `noise_std` of a curve without a peak. | y, ny, value, detail |
| `rm_conv_noise_std_f32` | Core `noise_std` of a curve without a peak. | y, ny, value, detail |
| `rm_conv_peak_snr` | Core `peak_snr`; prominence divided by `noise`. | peak, noise, value, detail |
| `rm_conv_peak_snr_f32` | Core `peak_snr`; prominence divided by `noise`. | peak, noise, value, detail |
| `rm_conv_peak_snr_u` | Core `peak_snr_u`; independent standard uncertainties of the prominence and the noise. | peak, noise, std_prominence, std_noise, value, out_std, detail |
| `rm_conv_peak_snr_u_f32` | Core `peak_snr_u`; independent standard uncertainties of the prominence and the noise. | peak, noise, std_prominence, std_noise, value, out_std, detail |

In `find_peaks`, the array `limits` holds `min_height`, `min_prominence`, `min_distance`, `min_width` and `width_fraction` in this order; a value that is not a number means no limit. The work array `work` needs the length that `rm_conv_find_peaks_work_len` gives. The work array of `rm_conv_baseline_asls` needs the length that `rm_conv_baseline_asls_work_len` gives.

The test `fortran/test/check_peaks.f90` replays `tests/data/baseline.tsv` and `tests/data/peaks.tsv` and checks one invalid input for each function. The bindings come from `tools/gen_baseline_peaks_fortran.py`.

<!-- /baseline-and-peaks -->

## Not in this language

A Fortran program has no use for these names: they are Rust types, methods, generic helpers or functions that the C header does not offer.
Use the C functions above for the same work.

Not in this language: OverlapSave::new, OverlapSave::process, OverlapSave::flush, DirectFir::new, DirectFir::process, DirectFir::flush, Complex::new, Complex::conj, Complex::scale, Complex::norm_sqr, Complex::abs, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::sqrt, Float::hypot, Float::is_finite, Sample::conj, Sample::to_complex, Sample::from_complex, Sample::scale, Sample::modulus, Sample::is_finite

## Release notes

Version 0.1.2: the first user page for Fortran, with the high-level calls, every function of the C header, and the standard uncertainty calls.

## Help

Open an issue at the project page on GitHub and name your compiler and the call that fails.

## Technical notes

The gate runs `fortran/examples/resample.f90` and compares the output with `fortran/examples/resample.out`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
