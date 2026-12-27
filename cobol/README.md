# COBOL package ricemath_conv

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This package works on lists of numbers, such as a day of temperature readings.
It smooths them, finds patterns in them, and undoes blurring.
You can use it to remove hiss from a recording, to sharpen a blurred instrument reading, or to find an echo in a received signal.
It is a set of copybooks that call the C library of `ricemath-conv`.
Each call is a paragraph that you `PERFORM`, and it leaves a status in `RM-STATUS`.

## Install

You need GnuCOBOL (`cobc`) and a Rust toolchain.
From a clone of the repository, build the C library and run the tests:

```sh
cargo build --release -p ricemath-conv-capi
bash cobol/tests/run.sh
```

In your program, put `COPY "RMCONV-ARGS.cpy".` and `COPY "RMCONV-DETAIL.cpy".` in WORKING-STORAGE, and `COPY "RMCONV-CALLS.cpy".` at the end of the PROCEDURE DIVISION, after the main program stops.
Add `COPY "RMCONV-CODES".` for the names of the status codes and modes.
Compile with the C helper and the static library:

```sh
cobc -x -free -I cobol/copy my-program.cob cobol/src/float_args.c \
  -I capi/include target/release/libricemath_conv_capi.a -ldl -lpthread -lm
```

## Quick start

The program below convolves a signal with a kernel, and then makes one error on purpose.
The text under the program is the output that it prints.
All numbers are test numbers and have no unit.

<!-- code of cobol/examples/quick-start.cob -->

```cobol
       >>SOURCE FORMAT FREE
identification division.
program-id. quick-start.
environment division.
configuration section.
repository. function all intrinsic.
data division.
working-storage section.
copy "RMCONV-ARGS.cpy".
copy "RMCONV-DETAIL.cpy".
01 signal-buffer. 02 sv usage float-long occurs 3.
01 kernel-buffer. 02 kv usage float-long occurs 2.
01 empty-kernel usage float-long.
01 out-buffer. 02 ov usage float-long occurs 4.
01 written usage binary-double unsigned.
01 shown pic -9.9.
01 i pic 9.
01 field-text pic x(32).
01 reason-text pic x(128).
procedure division.
main.
    move 1 to sv(1) kv(1) kv(2)
    move 2 to sv(2)
    move 3 to sv(3)
    set RM-x to address of signal-buffer
    set RM-k to address of kernel-buffer
    set RM-out to address of out-buffer
    set RM-written to address of written
    set RM-detail to address of RM-CONV-DETAIL
    move 3 to RM-nx
    move 2 to RM-nk
    move 4 to RM-nout
    move 0 to RM-mode
    perform rm-conv-convolve
    display "status=" RM-STATUS
    display "convolve=" with no advancing
    perform varying i from 1 by 1 until i > written
        move ov(i) to shown
        display trim(shown) " " with no advancing
    end-perform
    display " "
    set RM-k to address of empty-kernel
    move 0 to RM-nk
    perform rm-conv-convolve
    display "status=" RM-STATUS
    unstring RM-DETAIL-FIELD delimited by x"00" into field-text
    unstring RM-DETAIL-REASON delimited by x"00" into reason-text
    display trim(field-text) ": " trim(reason-text)
    stop run returning 0.
copy "RMCONV-CALLS.cpy".
```

```text
status=+0000000000
convolve=1.0 3.0 5.0 3.0  
status=+0000000769
k: must not be empty
```

## How to read an error

After each `PERFORM`, `RM-STATUS` holds the result. 0 means success.
Any other value is an error, and the output is not set.
The low byte of the status is the kind: 1 is a bad argument, 2 is no value, 3 is a null pointer, 4 is a panic and 5 is unknown.
The higher bits are the position of the wrong argument, counted from 1; in the output above, 769 is kind 1 at argument 3.
`RM-DETAIL-FIELD` and `RM-DETAIL-REASON` hold the name of the argument and the reason.
Both are padded with null bytes, so cut them at the first null as the program above does.

## Units

Samples have the unit of the caller; kernels have the unit of the caller's kernel.
A convolution result has the product unit.
A standard uncertainty has the unit of its value.
Lengths and modes have no unit.
The modes are `RM-CONV-MODE-FULL` (0), `RM-CONV-MODE-SAME` (1) and `RM-CONV-MODE-VALID` (2).

## Functions

The functions below follow the guide in [functions.md](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/functions.md).
Set each pointer slot with `SET RM-x TO ADDRESS OF buffer`, set each number slot with `MOVE`, and then `PERFORM` the paragraph.
Arrays are `float-long` (double) or `float-short` (float, the `-f32` paragraphs); counts are `binary-double unsigned`.
The table of all C arguments is in [cobol.md](https://github.com/ricemath/ricemath-conv/blob/main/docs/cobol.md).

### convolve

**In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

**Call:** `PERFORM rm-conv-convolve` (C name `rm_conv_convolve`).

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`.

### correlate

**In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

**Call:** `PERFORM rm-conv-correlate` (C name `rm_conv_correlate`).

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` needs `k.len() <= x.len()`.
- `out`: output space in `U·V`; at least `output_len(x.len(), k.len(), mode)` samples.

**Result:** Returns the number of samples written to `out`, for the chosen mode.

**It fails when:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`.

### fftconvolve

**In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

**Call:** `PERFORM rm-conv-fftconvolve` (C name `rm_conv_fftconvolve`).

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

**Call:** `PERFORM rm-conv-fftcorrelate` (C name `rm_conv_fftcorrelate`).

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

**Call:** `PERFORM rm-conv-oaconvolve` (C name `rm_conv_oaconvolve`).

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

**Call:** `PERFORM rm-conv-oacorrelate` (C name `rm_conv_oacorrelate`).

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

**Call:** `PERFORM rm-conv-convolve-auto` (C name `rm_conv_convolve_auto`).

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

**Call:** `PERFORM rm-conv-correlate-auto` (C name `rm_conv_correlate_auto`).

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

**Call:** `PERFORM rm-conv-circular-convolve` (C name `rm_conv_circular_convolve`).

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; nonempty and no longer than `x`.
- `out`: output space in `U·V`; at least `x.len()` samples.

**Result:** Writes and returns `x.len()` samples in `U·V`.

**It fails when:** An input is empty, the kernel is longer than the signal, or output space is too short.

### circular_correlate

**In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

**Call:** `PERFORM rm-conv-circular-correlate` (C name `rm_conv_circular_correlate`).

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; nonempty and no longer than `x`.
- `out`: output space in `U·V`; at least `x.len()` samples.

**Result:** Writes and returns `x.len()` samples in `U·V`.

**It fails when:** An input is empty, the kernel is longer than the signal, or output space is too short.

### circular_convolve_2d

**In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

**Call:** `PERFORM rm-conv-circular-convolve-2d` (C name `rm_conv_circular_convolve_2d`).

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

**Call:** `PERFORM rm-conv-circular-correlate-2d` (C name `rm_conv_circular_correlate_2d`).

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

**Call:** `PERFORM rm-conv-convolve-batch` (C name `rm_conv_convolve_batch`).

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

**Call:** `PERFORM rm-conv-correlate-batch` (C name `rm_conv_correlate_batch`).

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

**Call:** `PERFORM rm-conv-convolve-axis` (C name `rm_conv_convolve_axis`).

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

**Call:** `PERFORM rm-conv-correlate-axis` (C name `rm_conv_correlate_axis`).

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

**Call:** `PERFORM rm-conv-overlap-save` (C name `rm_conv_overlap_save`).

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

**Call:** `PERFORM rm-conv-direct-fir` (C name `rm_conv_direct_fir`).

**Inputs:**

- `x`: signal samples in `U`; at least one sample; sample values are not restricted.
- `k`: weights in `V`; at least one weight; sample values are not restricted.
- `out`: output space in `U·V`; at least `x.len() + k.len() - 1` samples.
- `history`: temporary samples in `U`; exactly `k.len() - 1` elements.

**Result:** Writes and returns `x.len() + k.len() - 1` samples and resets history.

**It fails when:** An input is empty, history has the wrong length, or output space is too short. A required length can exceed `usize`.

### wiener_deconvolve

**In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

**Call:** `PERFORM rm-conv-wiener-deconvolve` (C name `rm_conv_wiener_deconvolve`).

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

**Call:** `PERFORM rm-conv-wiener-deconvolve-nsr` (C name `rm_conv_wiener_deconvolve_nsr`).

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

**Call:** `PERFORM rm-conv-tikhonov-gcv` (C name `rm_conv_tikhonov_gcv`).

**Inputs:**

- `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.len()` elements; sample values are not restricted.
- `lambda`: smoothing strength; no unit; finite and greater than zero.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Returns one GCV score in squared observation units (`U²`); smaller scores indicate a better setting by this rule.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `usize`.

### tikhonov_lcurve

**In plain words:** Estimates a record before a known filter blurred it, and picks the smoothing strength itself. Use it when you have no good value for the strength.

**Call:** `PERFORM rm-conv-tikhonov-lcurve` (C name `rm_conv_tikhonov_lcurve`).

**Inputs:**

- `y`: observations in `U`; length is a nonzero power of two; sample values are not restricted.
- `k`: weights with no unit; between 1 and `y.len()` elements.
- `out`: space in `U`; at least `y.len()` samples.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Writes `y.len()` estimated samples and returns the chosen strength, with no unit. The strength is at the corner of the L-curve, the point where the curve bends most.

**It fails when:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. It also fails when the curve has no corner: a zero signal or kernel, a straight curve, or a bend at the end of the tested range.

### tikhonov_lcurve_u

**In plain words:** Does the same as `tikhonov_lcurve` and also tells you how uncertain each estimated sample is. Use it when each observation has a known uncertainty.

**Call:** `PERFORM rm-conv-tikhonov-lcurve-u` (C name `rm_conv_tikhonov_lcurve_u`).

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

**Call:** `PERFORM rm-conv-richardson-lucy` (C name `rm_conv_richardson_lucy`).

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

**Call:** `PERFORM rm-conv-method-cost` (C name `rm_conv_method_cost`).

**Inputs:**

- `method`: `Direct`, `Fft`, or `OverlapAdd`; no unit.
- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.
- `complex`: true for complex samples, false for real samples; no unit.

**Result:** Returns an estimated real-operation count, capped at `usize::MAX`; it is not a time in seconds.

**It fails when:** Either input length is zero, or the selected transform method needs a transform length that exceeds `usize`. Direct counts saturate without failure.

### choose_method

**In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

**Call:** `PERFORM rm-conv-choose-method` (C name `rm_conv_choose_method`).

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.
- `complex`: true for complex samples, false for real samples; no unit.
- `finite`: true only when all input samples are finite; no unit.

**Result:** Returns `Direct`, `Fft`, or `OverlapAdd`; ties prefer them in that order. A false `finite` selects `Direct`.

**It fails when:** Either input length is zero; unavailable transform sizes are skipped.

### output_len

**In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

**Call:** `PERFORM rm-conv-output-len` (C name `rm_conv_output_len`).

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.
- `mode`: `Full`, `Same`, or `Valid`; `Valid` requires `nk <= nx`.

**Result:** Returns a sample count: `nx + nk - 1` for Full, `nx` for Same, or `nx - nk + 1` for Valid.

**It fails when:** Either length is zero, Valid has `nk > nx`, or the Full length exceeds `usize`.

### fft_len

**In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

**Call:** `PERFORM rm-conv-fft-len` (C name `rm_conv_fft_len`).

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns the smallest power of two at least `nx + nk - 1`, in samples.

**It fails when:** Either length is zero or the full length or its next power of two exceeds `usize`.

### fft_scratch_len

**In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

**Call:** `PERFORM rm-conv-fft-scratch-len` (C name `rm_conv_fft_scratch_len`).

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns `2 * L + L / 2` complex elements, where `L = fft_len(nx, nk)`.

**It fails when:** Either length is zero or the transform or work length exceeds `usize`.

### oa_block_len

**In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

**Call:** `PERFORM rm-conv-oa-block-len` (C name `rm_conv_oa_block_len`).

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns an FFT length `N` in samples. It is the smaller of `fft_len(nx, nk)` and the next power of two at least `8 * nk`; if the latter cannot fit, it uses the full FFT length. Each block holds `N - nk + 1` input samples.

**It fails when:** Either length is zero or the full transform length exceeds `usize`.

### oa_scratch_len

**In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

**Call:** `PERFORM rm-conv-oa-scratch-len` (C name `rm_conv_oa_scratch_len`).

**Inputs:**

- `nx`: signal length in samples; 1 to `usize::MAX`.
- `nk`: kernel length in samples; 1 to `usize::MAX`.

**Result:** Returns `2 * N + N / 2` complex elements, where `N = oa_block_len(nx, nk)`.

**It fails when:** Either length is zero or a required transform or work length exceeds `usize`.

### stream_scratch_len

**In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

**Call:** `PERFORM rm-conv-stream-scratch-len` (C name `rm_conv_stream_scratch_len`).

**Inputs:**

- `nk`: kernel length in samples; at least 1.
- `block`: maximum group length in samples; at least 1.

**Result:** Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`.

**It fails when:** Either input is zero or a required length exceeds `usize`.

### wiener_scratch_len

**In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

**Call:** `PERFORM rm-conv-wiener-scratch-len` (C name `rm_conv_wiener_scratch_len`).

**Inputs:**

- `ny`: observed signal length in samples; a nonzero power of two.

**Result:** Returns `2 * ny + ny / 2` complex elements.

**It fails when:** The length is zero, is not a power of two, or the work length exceeds `usize`.

### convolve_exact

**In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

**Call:** `PERFORM rm-conv-convolve-exact` (C name `rm_conv_convolve_exact`).

**Inputs:**

- `x`: `i64` signal values; nonempty.
- `k`: `i64` weights; nonempty.
- `out`: `i128` space; at least `x.len() + k.len() - 1` elements.
- `scratch`: `u64` work elements; at least `exact_scratch_len(x.len(), k.len())`.

**Result:** Writes and returns `x.len() + k.len() - 1` exact sums as `i128`.

**It fails when:** An input is empty, a buffer is too short, or the result could pass the `i128` range (the bound is the shorter length times the largest absolute value of each input). It fails before any work. A transform longer than 2^23 also fails.

### exact_scratch_len

**In plain words:** Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.

**Call:** `PERFORM rm-conv-exact-scratch-len` (C name `rm_conv_exact_scratch_len`).

**Inputs:**

- `nx`: signal length in samples; at least 1.
- `nk`: kernel length in samples; at least 1.

**Result:** Returns 0 when direct sums are used, else `2 * L + 5 * (nx + nk - 1)` elements, where `L` is the smallest power of two at least `nx + nk - 1`.

**It fails when:** Either length is zero, a length exceeds `usize`, or the transform is longer than 2^23.

### circular_convolve_3d

**In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

**Call:** `PERFORM rm-conv-circular-convolve-3d` (C name `rm_conv_circular_convolve_3d`).

**Inputs:**

- `x`: signal samples in row-major order, with the last index fastest; nonempty.
- `shape`: three positive sizes whose product is `x.len()`.
- `k`: weights, nonempty; `k_shape`: three positive sizes whose product is `k.len()`, none larger than `shape`.
- `out`: space; at least `x.len()` samples.

**Result:** Writes and returns `x.len()` samples with the shape of `x`.

**It fails when:** A size or product is wrong (the error names `shape` or `k_shape`), the kernel is larger on an axis, or `out` is too short.

### convolve_3d

**In plain words:** Filters a block of values in three directions. Use it for a volume of measurements.

**Call:** `PERFORM rm-conv-convolve-3d` (C name `rm_conv_convolve_3d`).

**Inputs:**

- `x`, `shape`, `k`, `k_shape`: as for `circular_convolve_3d`.
- `mode`: `Full`, `Same` or `Valid`, applied on each axis as `convolve_axis` does.
- `out`: space; at least `output_len_3d(shape, k_shape, mode)` samples.

**Result:** Writes and returns the number of output samples in row-major order.

**It fails when:** A size or product is wrong, the mode is `Valid` and the kernel is longer than the signal on an axis (the error names `k`), or `out` is too short.

### convolve_3d_u

**In plain words:** Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when each sample has a known uncertainty.

**Call:** `PERFORM rm-conv-convolve-3d-u` (C name `rm_conv_convolve_3d_u`).

**Inputs:**

- `x`, `shape`, `k`, `k_shape`, `mode`, `out`: as for `convolve_3d`.
- `sd`: `std_dev` for the signal and `std_dev_k` for the kernel; one value for all or one for each sample; finite and not negative.
- `out_std`: space for one uncertainty for each output.
- `work`: real work elements; at least `u3_work_len(shape, k_shape, mode)`.

**Result:** Writes the same values as `convolve_3d`, with the same bits, and the standard uncertainty of each output. Errors of two samples are independent.

**It fails when:** `convolve_3d` fails, a value of `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it), or a buffer is too short.

### output_len_3d

**In plain words:** Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.

**Call:** `PERFORM rm-conv-output-len-3d` (C name `rm_conv_output_len_3d`).

**Inputs:**

- `shape`: three signal sizes; `k_shape`: three kernel sizes; `mode`: `Full`, `Same` or `Valid`.

**Result:** Returns the product of the output sizes of the three axes.

**It fails when:** The size rules of `output_len` fail on an axis or the product exceeds `usize`.

### u3_work_len

**In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

**Call:** `PERFORM rm-conv-u3-work-len` (C name `rm_conv_u3_work_len`).

**Inputs:**

- `shape`: three signal sizes; `k_shape`: three kernel sizes; `mode`: `Full`, `Same` or `Valid`.

**Result:** Returns `2 * nx + 2 * nk + nout` elements, with `nx` and `nk` the sample counts of the signal and the kernel.

**It fails when:** `output_len_3d` fails or the sum exceeds `usize`.

### convolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `PERFORM rm-conv-convolve-u` (C name `rm_conv_convolve_u`).

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### correlate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `PERFORM rm-conv-correlate-u` (C name `rm_conv_correlate_u`).

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### fftconvolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `PERFORM rm-conv-fftconvolve-u` (C name `rm_conv_fftconvolve_u`).

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### fftcorrelate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `PERFORM rm-conv-fftcorrelate-u` (C name `rm_conv_fftcorrelate_u`).

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### oaconvolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `PERFORM rm-conv-oaconvolve-u` (C name `rm_conv_oaconvolve_u`).

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### oacorrelate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `PERFORM rm-conv-oacorrelate-u` (C name `rm_conv_oacorrelate_u`).

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### circular_convolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `PERFORM rm-conv-circular-convolve-u` (C name `rm_conv_circular_convolve_u`).

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### circular_correlate_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `PERFORM rm-conv-circular-correlate-u` (C name `rm_conv_circular_correlate_u`).

**Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### u_work_len

**In plain words:** Gives the size of the work space that the `_u` functions need.

**Call:** `PERFORM rm-conv-u-work-len` (C name `rm_conv_u_work_len`).

**Inputs:**

- `nx`, `nk`: signal and kernel lengths.
- `mode`: `Full`, `Same`, or `Valid`.

**Result:** Returns `2 nx + 2 nk + nout` work samples.

**It fails when:** The mode rules of `output_len` fail.

### wiener_deconvolve_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `PERFORM rm-conv-wiener-deconvolve-u` (C name `rm_conv_wiener_deconvolve_u`).

**Inputs:**

- `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.len()` and `2 y.len()`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### wiener_deconvolve_nsr_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `PERFORM rm-conv-wiener-deconvolve-nsr-u` (C name `rm_conv_wiener_deconvolve_nsr_u`).

**Inputs:**

- `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.len()` and `2 y.len()`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

### tikhonov_gcv_u

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `PERFORM rm-conv-tikhonov-gcv-u` (C name `rm_conv_tikhonov_gcv_u`).

**Inputs:**

- `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.len()` and `2 y.len()`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

**Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

**It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

<!-- resampling-and-smoothing -->

<!-- baseline-and-peaks -->
## Baseline, peaks and noise

These paragraphs remove a background from a curve, find peaks in it, measure the area, the
resolution and the signal-to-noise ratio of peaks, and estimate the noise.
A peak is a record of 10 fields in the order of `RmConvPeak` in `ricemath_conv.h`: `index`,
`position`, `height`, `fit_height`, `prominence`, `left_base`, `right_base`, `width`, `left_x` and
`right_x`. `index`, `left_base` and `right_base` are `binary-double unsigned`; the others are
`float-long` (or `float-short` for the `-f32` paragraphs). Set the slot `RM-peaks`, `RM-peak`,
`RM-a` or `RM-b` with `SET ... TO ADDRESS OF` the first record.
`RM-limits` of `rm-conv-find-peaks` points to 5 reals: `min_height`, `min_prominence`,
`min_distance`, `min_width` and `width_fraction`. A value that is not finite means no limit.
Use `rm-conv-baseline-asls-work-len` and `rm-conv-find-peaks-work-len` to size `RM-work`.
The paragraphs with `-u` also give a standard uncertainty in `RM-out-std`.
An invalid input gives a status that is not 0 and fills `RM-CONV-DETAIL`; the output is not changed.

| C function | Paragraph | What it does | C arguments |
| --- | --- | --- | --- |
| `rm_conv_baseline_asls_work_len` | `rm-conv-baseline-asls-work-len` | Core `baseline_asls_work_len` length helper, in `double` words | n, out, detail |
| `rm_conv_baseline_asls_work_len_f32` | `rm-conv-baseline-asls-work-len-f32` | Core `baseline_asls_work_len` length helper, in `double` words | n, out, detail |
| `rm_conv_baseline_two_ranges` | `rm-conv-baseline-two-ranges` | Core `baseline_two_ranges`; `left` and `right` are [low, high] pairs; returns the sample count | x, nx, y, ny, left, right, baseline, nbaseline, corrected, ncorrected, written, detail |
| `rm_conv_baseline_two_ranges_f32` | `rm-conv-baseline-two-ranges-f32` | Core `baseline_two_ranges`; `left` and `right` are [low, high] pairs; returns the sample count | x, nx, y, ny, left, right, baseline, nbaseline, corrected, ncorrected, written, detail |
| `rm_conv_baseline_polynomial` | `rm-conv-baseline-polynomial` | Core `baseline_polynomial`; degree 0 to 8; `clips` rounds of clipping; returns the sample count | x, nx, y, ny, degree, clips, baseline, nbaseline, corrected, ncorrected, written, detail |
| `rm_conv_baseline_polynomial_f32` | `rm-conv-baseline-polynomial-f32` | Core `baseline_polynomial`; degree 0 to 8; `clips` rounds of clipping; returns the sample count | x, nx, y, ny, degree, clips, baseline, nbaseline, corrected, ncorrected, written, detail |
| `rm_conv_baseline_asls` | `rm-conv-baseline-asls` | Core `baseline_asls`; the work buffer holds `double` values; returns the number of solves | y, ny, lambda, p, max_iter, tol, baseline, nbaseline, corrected, ncorrected, work, nwork, written, detail |
| `rm_conv_baseline_asls_f32` | `rm-conv-baseline-asls-f32` | Core `baseline_asls`; the work buffer holds `double` values; returns the number of solves | y, ny, lambda, p, max_iter, tol, baseline, nbaseline, corrected, ncorrected, work, nwork, written, detail |
| `rm_conv_baseline_blank` | `rm-conv-baseline-blank` | Core `baseline_blank`; baseline = scale * blank; returns the sample count | y, ny, blank, nblank, scale, baseline, nbaseline, corrected, ncorrected, written, detail |
| `rm_conv_baseline_blank_f32` | `rm-conv-baseline-blank-f32` | Core `baseline_blank`; baseline = scale * blank; returns the sample count | y, ny, blank, nblank, scale, baseline, nbaseline, corrected, ncorrected, written, detail |
| `rm_conv_baseline_blank_u` | `rm-conv-baseline-blank-u` | Core `baseline_blank_u`; independent standard uncertainties in sample units | y, ny, blank, nblank, scale, std_y, nstd_y, std_blank, nstd_blank, baseline, nbaseline, corrected, ncorrected, out_std, nout_std, written, detail |
| `rm_conv_baseline_blank_u_f32` | `rm-conv-baseline-blank-u-f32` | Core `baseline_blank_u`; independent standard uncertainties in sample units | y, ny, blank, nblank, scale, std_y, nstd_y, std_blank, nstd_blank, baseline, nbaseline, corrected, ncorrected, out_std, nout_std, written, detail |
| `rm_conv_find_peaks_work_len` | `rm-conv-find-peaks-work-len` | Core `find_peaks_work_len` length helper, in `size_t` words | n, out, detail |
| `rm_conv_find_peaks_work_len_f32` | `rm-conv-find-peaks-work-len-f32` | Core `find_peaks_work_len` length helper, in `size_t` words | n, out, detail |
| `rm_conv_find_peaks` | `rm-conv-find-peaks` | Core `find_peaks`; `limits` holds `min_height`, `min_prominence`, `min_distance`, `min_width` and `width_fraction`, a value that is not finite means no limit; at most 512 peaks; returns the peak count | x, nx, y, ny, limits, peaks, npeaks, work, nwork, written, detail |
| `rm_conv_find_peaks_f32` | `rm-conv-find-peaks-f32` | Core `find_peaks`; `limits` holds `min_height`, `min_prominence`, `min_distance`, `min_width` and `width_fraction`, a value that is not finite means no limit; at most 512 peaks; returns the peak count | x, nx, y, ny, limits, peaks, npeaks, work, nwork, written, detail |
| `rm_conv_peak_area` | `rm-conv-peak-area` | Core `peak_area`; area of the curve between `lo` and `hi` | x, nx, y, ny, lo, hi, value, detail |
| `rm_conv_peak_area_f32` | `rm-conv-peak-area-f32` | Core `peak_area`; area of the curve between `lo` and `hi` | x, nx, y, ny, lo, hi, value, detail |
| `rm_conv_peak_area_baseline` | `rm-conv-peak-area-baseline` | Core `peak_area_baseline`; area above the chord between the curve values at `lo` and `hi` | x, nx, y, ny, lo, hi, value, detail |
| `rm_conv_peak_area_baseline_f32` | `rm-conv-peak-area-baseline-f32` | Core `peak_area_baseline`; area above the chord between the curve values at `lo` and `hi` | x, nx, y, ny, lo, hi, value, detail |
| `rm_conv_peak_area_u` | `rm-conv-peak-area-u` | Core `peak_area_u`; independent standard uncertainties of `y` | x, nx, y, ny, std_y, nstd_y, lo, hi, value, out_std, detail |
| `rm_conv_peak_area_u_f32` | `rm-conv-peak-area-u-f32` | Core `peak_area_u`; independent standard uncertainties of `y` | x, nx, y, ny, std_y, nstd_y, lo, hi, value, out_std, detail |
| `rm_conv_peak_area_baseline_u` | `rm-conv-peak-area-baseline-u` | Core `peak_area_baseline_u`; independent standard uncertainties of `y` | x, nx, y, ny, std_y, nstd_y, lo, hi, value, out_std, detail |
| `rm_conv_peak_area_baseline_u_f32` | `rm-conv-peak-area-baseline-u-f32` | Core `peak_area_baseline_u`; independent standard uncertainties of `y` | x, nx, y, ny, std_y, nstd_y, lo, hi, value, out_std, detail |
| `rm_conv_peak_resolution` | `rm-conv-peak-resolution` | Core `peak_resolution` of two peaks | a, b, value, detail |
| `rm_conv_peak_resolution_f32` | `rm-conv-peak-resolution-f32` | Core `peak_resolution` of two peaks | a, b, value, detail |
| `rm_conv_peak_resolution_u` | `rm-conv-peak-resolution-u` | Core `peak_resolution_u`; `std_position` and `std_width` hold two values each | a, b, std_position, std_width, value, out_std, detail |
| `rm_conv_peak_resolution_u_f32` | `rm-conv-peak-resolution-u-f32` | Core `peak_resolution_u`; `std_position` and `std_width` hold two values each | a, b, std_position, std_width, value, out_std, detail |
| `rm_conv_noise_std` | `rm-conv-noise-std` | Core `noise_std` of a curve without a peak | y, ny, value, detail |
| `rm_conv_noise_std_f32` | `rm-conv-noise-std-f32` | Core `noise_std` of a curve without a peak | y, ny, value, detail |
| `rm_conv_peak_snr` | `rm-conv-peak-snr` | Core `peak_snr`; prominence divided by `noise` | peak, noise, value, detail |
| `rm_conv_peak_snr_f32` | `rm-conv-peak-snr-f32` | Core `peak_snr`; prominence divided by `noise` | peak, noise, value, detail |
| `rm_conv_peak_snr_u` | `rm-conv-peak-snr-u` | Core `peak_snr_u`; independent standard uncertainties of the prominence and the noise | peak, noise, std_prominence, std_noise, value, out_std, detail |
| `rm_conv_peak_snr_u_f32` | `rm-conv-peak-snr-u-f32` | Core `peak_snr_u`; independent standard uncertainties of the prominence and the noise | peak, noise, std_prominence, std_noise, value, out_std, detail |

<!-- /baseline-and-peaks -->

## Resampling and smoothing

Every function below is in the C header and in `cobol/copy/RMCONV-CALLS.cpy` (one paragraph for each; set the `RM-` arguments of `cobol/copy/RMCONV-ARGS.cpy` first, then `PERFORM` it).
The `_f32` names take and give `float`; the others take `double`.
Sizes and counts are whole numbers of samples. Samples have the unit of your signal; `up`, `down`, `half_width`, `window`, `degree` and `deriv` have no unit; `delta` is the sample spacing; `sigma` is in samples; `beta` and `truncate` have no unit.
Edge rule `edge`: 0 reflect, 1 nearest, 2 constant, 3 periodic, 4 polynomial (`savgol_filter` only).
**Result:** the status (0 is success) and, through `written` or `out`, the number of samples written.
**It fails when:** an argument is not valid (for example `up` or `down` is 0, a length is 0, or a buffer is too short). The status is not 0, `written` is not changed, and the detail names the argument; `rm_conv_error_kind` gives the kind.
Length helpers (`*_len`, `*_work_len`) tell you how large to make each buffer.

| C name | Paragraph | Purpose | Arguments (C order) |
|---|---|---|---|
| `rm_conv_upfirdn_len` | `rm-conv-upfirdn-len` | Core `upfirdn_len` length helper | nx, nh, up, down, out, detail |
| `rm_conv_upfirdn_len_f32` | `rm-conv-upfirdn-len-f32` | Core `upfirdn_len` length helper | nx, nh, up, down, out, detail |
| `rm_conv_resample_poly_len` | `rm-conv-resample-poly-len` | Core `resample_poly_len` length helper | nx, up, down, out, detail |
| `rm_conv_resample_poly_len_f32` | `rm-conv-resample-poly-len-f32` | Core `resample_poly_len` length helper | nx, up, down, out, detail |
| `rm_conv_kaiser_filter_len` | `rm-conv-kaiser-filter-len` | Core `kaiser_filter_len` length helper | up, down, half_width, out, detail |
| `rm_conv_kaiser_filter_len_f32` | `rm-conv-kaiser-filter-len-f32` | Core `kaiser_filter_len` length helper | up, down, half_width, out, detail |
| `rm_conv_upfirdn` | `rm-conv-upfirdn` | Core `upfirdn`; returns the written sample count | x, nx, h, nh, up, down, out, nout, written, detail |
| `rm_conv_upfirdn_f32` | `rm-conv-upfirdn-f32` | Core `upfirdn`; returns the written sample count | x, nx, h, nh, up, down, out, nout, written, detail |
| `rm_conv_upfirdn_u` | `rm-conv-upfirdn-u` | Core `upfirdn_u`; independent standard uncertainties in sample units | x, nx, h, nh, up, down, std_dev, nstd_dev, out, nout, out_std, nout_std, written, detail |
| `rm_conv_upfirdn_u_f32` | `rm-conv-upfirdn-u-f32` | Core `upfirdn_u`; independent standard uncertainties in sample units | x, nx, h, nh, up, down, std_dev, nstd_dev, out, nout, out_std, nout_std, written, detail |
| `rm_conv_kaiser_lowpass` | `rm-conv-kaiser-lowpass` | Core `kaiser_lowpass`; returns the written filter length | up, down, half_width, beta, h, nh, written, detail |
| `rm_conv_kaiser_lowpass_f32` | `rm-conv-kaiser-lowpass-f32` | Core `kaiser_lowpass`; returns the written filter length | up, down, half_width, beta, h, nh, written, detail |
| `rm_conv_resample_poly` | `rm-conv-resample-poly` | Core `resample_poly`; returns the written sample count | x, nx, up, down, h, nh, out, nout, written, detail |
| `rm_conv_resample_poly_f32` | `rm-conv-resample-poly-f32` | Core `resample_poly`; returns the written sample count | x, nx, up, down, h, nh, out, nout, written, detail |
| `rm_conv_resample_poly_u` | `rm-conv-resample-poly-u` | Core `resample_poly_u`; independent standard uncertainties in sample units | x, nx, up, down, h, nh, std_dev, nstd_dev, out, nout, out_std, nout_std, written, detail |
| `rm_conv_resample_poly_u_f32` | `rm-conv-resample-poly-u-f32` | Core `resample_poly_u`; independent standard uncertainties in sample units | x, nx, up, down, h, nh, std_dev, nstd_dev, out, nout, out_std, nout_std, written, detail |
| `rm_conv_resample_poly_kaiser` | `rm-conv-resample-poly-kaiser` | Core `resample_poly_kaiser`; the filter buffer receives the designed filter | x, nx, up, down, half_width, beta, out, nout, filter, nfilter, written, detail |
| `rm_conv_resample_poly_kaiser_f32` | `rm-conv-resample-poly-kaiser-f32` | Core `resample_poly_kaiser`; the filter buffer receives the designed filter | x, nx, up, down, half_width, beta, out, nout, filter, nfilter, written, detail |
| `rm_conv_resample_fourier` | `rm-conv-resample-fourier` | Core `resample_fourier`; returns the written sample count | x, nx, out, nout, written, detail |
| `rm_conv_resample_fourier_f32` | `rm-conv-resample-fourier-f32` | Core `resample_fourier`; returns the written sample count | x, nx, out, nout, written, detail |
| `rm_conv_resample_fourier_u` | `rm-conv-resample-fourier-u` | Core `resample_fourier_u`; independent standard uncertainties in sample units | x, nx, std_dev, nstd_dev, out, nout, out_std, nout_std, written, detail |
| `rm_conv_resample_fourier_u_f32` | `rm-conv-resample-fourier-u-f32` | Core `resample_fourier_u`; independent standard uncertainties in sample units | x, nx, std_dev, nstd_dev, out, nout, out_std, nout_std, written, detail |
| `rm_conv_savgol_coeffs_work_len` | `rm-conv-savgol-coeffs-work-len` | Core `savgol_coeffs_work_len` length helper, in `double` words | window, degree, out, detail |
| `rm_conv_savgol_coeffs_work_len_f32` | `rm-conv-savgol-coeffs-work-len-f32` | Core `savgol_coeffs_work_len` length helper, in `double` words | window, degree, out, detail |
| `rm_conv_savgol_filter_work_len` | `rm-conv-savgol-filter-work-len` | Core `savgol_filter_work_len` length helper, in `double` words | window, degree, out, detail |
| `rm_conv_savgol_filter_work_len_f32` | `rm-conv-savgol-filter-work-len-f32` | Core `savgol_filter_work_len` length helper, in `double` words | window, degree, out, detail |
| `rm_conv_gaussian_kernel_len` | `rm-conv-gaussian-kernel-len` | Core `gaussian_kernel_len` length helper | sigma, truncate, out, detail |
| `rm_conv_gaussian_kernel_len_f32` | `rm-conv-gaussian-kernel-len-f32` | Core `gaussian_kernel_len` length helper | sigma, truncate, out, detail |
| `rm_conv_savgol_coeffs` | `rm-conv-savgol-coeffs` | Core `savgol_coeffs`; the work buffer holds `double` values; returns the written count | window, degree, deriv, delta, coeffs, ncoeffs, work, nwork, written, detail |
| `rm_conv_savgol_coeffs_f32` | `rm-conv-savgol-coeffs-f32` | Core `savgol_coeffs`; the work buffer holds `double` values; returns the written count | window, degree, deriv, delta, coeffs, ncoeffs, work, nwork, written, detail |
| `rm_conv_savgol_filter` | `rm-conv-savgol-filter` | Core `savgol_filter`; edge 0..4 is reflect, nearest, constant, periodic, polynomial; the work buffer holds `double` values | x, nx, window, degree, deriv, delta, edge, cval, out, nout, work, nwork, written, detail |
| `rm_conv_savgol_filter_f32` | `rm-conv-savgol-filter-f32` | Core `savgol_filter`; edge 0..4 is reflect, nearest, constant, periodic, polynomial; the work buffer holds `double` values | x, nx, window, degree, deriv, delta, edge, cval, out, nout, work, nwork, written, detail |
| `rm_conv_savgol_filter_u` | `rm-conv-savgol-filter-u` | Core `savgol_filter_u`; independent standard uncertainties in sample units | x, nx, window, degree, deriv, delta, edge, cval, std_dev, nstd_dev, out, nout, out_std, nout_std, work, nwork, written, detail |
| `rm_conv_savgol_filter_u_f32` | `rm-conv-savgol-filter-u-f32` | Core `savgol_filter_u`; independent standard uncertainties in sample units | x, nx, window, degree, deriv, delta, edge, cval, std_dev, nstd_dev, out, nout, out_std, nout_std, work, nwork, written, detail |
| `rm_conv_gaussian_kernel` | `rm-conv-gaussian-kernel` | Core `gaussian_kernel`; returns the written kernel length | sigma, order, truncate, kernel, nkernel, written, detail |
| `rm_conv_gaussian_kernel_f32` | `rm-conv-gaussian-kernel-f32` | Core `gaussian_kernel`; returns the written kernel length | sigma, order, truncate, kernel, nkernel, written, detail |
| `rm_conv_gaussian_filter_1d` | `rm-conv-gaussian-filter-1d` | Core `gaussian_filter_1d`; edge 0..3 is reflect, nearest, constant, periodic | x, nx, sigma, order, truncate, edge, cval, kernel, nkernel, out, nout, written, detail |
| `rm_conv_gaussian_filter_1d_f32` | `rm-conv-gaussian-filter-1d-f32` | Core `gaussian_filter_1d`; edge 0..3 is reflect, nearest, constant, periodic | x, nx, sigma, order, truncate, edge, cval, kernel, nkernel, out, nout, written, detail |
| `rm_conv_gaussian_filter_1d_u` | `rm-conv-gaussian-filter-1d-u` | Core `gaussian_filter_1d_u`; independent standard uncertainties in sample units | x, nx, sigma, order, truncate, edge, cval, std_dev, nstd_dev, kernel, nkernel, out, nout, out_std, nout_std, written, detail |
| `rm_conv_gaussian_filter_1d_u_f32` | `rm-conv-gaussian-filter-1d-u-f32` | Core `gaussian_filter_1d_u`; independent standard uncertainties in sample units | x, nx, sigma, order, truncate, edge, cval, std_dev, nstd_dev, kernel, nkernel, out, nout, out_std, nout_std, written, detail |
| `rm_conv_gaussian_filter_2d` | `rm-conv-gaussian-filter-2d` | Core `gaussian_filter_2d`; `shape` has two `size_t` values; `sigma` two reals; `order` two `size_t` values | x, nx, shape, sigma, order, truncate, edge, cval, kernel, nkernel, work, nwork, out, nout, written, detail |
| `rm_conv_gaussian_filter_2d_f32` | `rm-conv-gaussian-filter-2d-f32` | Core `gaussian_filter_2d`; `shape` has two `size_t` values; `sigma` two reals; `order` two `size_t` values | x, nx, shape, sigma, order, truncate, edge, cval, kernel, nkernel, work, nwork, out, nout, written, detail |
| `rm_conv_gaussian_filter_3d` | `rm-conv-gaussian-filter-3d` | Core `gaussian_filter_3d`; `shape` has three `size_t` values; `sigma` three reals; `order` three `size_t` values | x, nx, shape, sigma, order, truncate, edge, cval, kernel, nkernel, work, nwork, out, nout, written, detail |
| `rm_conv_gaussian_filter_3d_f32` | `rm-conv-gaussian-filter-3d-f32` | Core `gaussian_filter_3d`; `shape` has three `size_t` values; `sigma` three reals; `order` three `size_t` values | x, nx, shape, sigma, order, truncate, edge, cval, kernel, nkernel, work, nwork, out, nout, written, detail |



<!-- /resampling-and-smoothing -->

## Not in this language

A COBOL program has no use for these names: they are Rust types, methods, generic helpers or functions that the C header does not offer.
Use the paragraphs above for the same work.

Not in this language: OverlapSave::new, OverlapSave::process, OverlapSave::flush, DirectFir::new, DirectFir::process, DirectFir::flush, Complex::new, Complex::conj, Complex::scale, Complex::norm_sqr, Complex::abs, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::sqrt, Float::hypot, Float::is_finite, Sample::conj, Sample::to_complex, Sample::from_complex, Sample::scale, Sample::modulus, Sample::is_finite

## Release notes

Version 0.1.2: the first user page for COBOL, with every function of the C header and the standard uncertainty calls.

## Help

Open an issue at the project page on GitHub and name your compiler and the call that fails.

## Technical notes

Example: `cobol/tests/replay-peaks.cob` calls each paragraph for each row of
`tests/data/baseline.tsv` and `tests/data/peaks.tsv`, and calls each function once with an
invalid input; the gate runs it and it prints `replay-peaks OK`.

Example: `cobol/tests/replay-resample.cob` calls `rm_conv_upfirdn` and `rm_conv_resample_poly` for each row of `tests/data/resample.tsv`, and calls `rm_conv_resample_poly` with `up` = 0 to check the error; the gate runs it and it prints `replay-resample OK`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
