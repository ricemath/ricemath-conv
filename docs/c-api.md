# ricemath-conv, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conv/blob/main/vb/README.md)

This library helps a program work with a list of measurements.
It can smooth sudden changes in the list.
It can find where a known pattern best matches the measurements.
It can also estimate the original measurements after a known effect has spread them out.
For example, a program can smooth a room temperature record to make a daily trend easier to see.
People who write measurement, sound, and control programs can use it.

This page describes the C library of `ricemath-conv`. It has no formula of its own: each C function checks its pointers, calls one function of the Rust crate and gives back the same numbers. The library allocates no memory. You supply every buffer. The header `ricemath_conv.h` also works in C++ (C++11 and later).

## Install

The C library is in this repository only. No package registry has it. Build it from a checkout with Rust 1.85 or later:

```sh
cargo build --release -p ricemath-conv-capi
```

- This makes `target/release/libricemath_conv_capi.a` (static) and `target/release/libricemath_conv_capi.so` (shared; `.dylib` or `.dll` on other systems).
- A program finds the shared library through the `-rpath` of its link, or through a standard folder of the system. The library names itself `libricemath_conv_capi.so` (SONAME) on Linux and `@rpath/libricemath_conv_capi.dylib` on macOS, not a folder of the build machine.
- The header is `capi/include/ricemath_conv.h`. It is valid C99 and C++11.
- The import line is `#include "ricemath_conv.h"`.

Link a program:

```sh
# static
cc -std=c99 -I capi/include prog.c target/release/libricemath_conv_capi.a -ldl -lpthread -lm -o prog
# shared
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_conv_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Quick start

**A result.** The call writes the result to `out` and the count of values to `written`. The code `0` means success.

```c
#include <stdio.h>
#include "ricemath_conv.h"

int main(void)
{
    const double x[3] = {1, 2, 3};
    const double k[2] = {1, 2};
    double out[4];
    size_t written = 0;
    size_t i;
    int32_t code = rm_conv_convolve(x, 3, k, 2, 0, out, 4, &written, NULL);

    printf("code %d, %zu values:", code, written);
    for (i = 0; i < written; i++) {
        printf(" %g", out[i]);
    }
    printf("\n");
    return 0;
}
```

```text
code 0, 4 values: 1 4 7 6
```

**An error.** The mode `7` is not valid. The code names the kind of error and the position of the argument. The detail holds the name of the argument and a reason.

```c
#include <stdio.h>
#include "ricemath_conv.h"

int main(void)
{
    const double x[3] = {1, 2, 3};
    const double k[2] = {1, 2};
    double out[4];
    size_t written = 0;
    RmConvErrorDetail detail;
    int32_t code = rm_conv_convolve(x, 3, k, 2, 7, out, 4, &written, &detail);

    printf("code %d, kind %d (%s), position %d\n", code, rm_conv_error_kind(code),
           rm_conv_error_kind_name(code), code / 256 - 1);
    printf("field '%s', reason '%s'\n", detail.field, detail.reason);
    return 0;
}
```

```text
code 1281, kind 1 (invalid_input), position 4
field 'mode', reason 'must be 0, 1 or 2'
```

## Functions

Every function returns an `int32_t` code (see [Errors](#errors)). The name rule: a C function is `rm_conv_` plus the name of the Rust function. A name with the suffix `_f32` uses `float` and `RmConvComplex_f32`. A name with no suffix uses `double` and `RmConvComplex`. The library exports 65 functions: 31 pairs and three helpers. The sections use the Rust name as the heading and show the C call. A function that writes samples gives the count in `written`. The last argument of each function is `RmConvErrorDetail *detail`, which can be null.

- **Pointers and memory:** The caller owns every buffer: inputs, `out`, `scratch`, `history`, `lane` and `detail`. The library keeps no pointer after the call. A required pointer that is null gives the code kind 3 (`RM_CONV_NULL_POINTER`). Only `detail` may be null.
- **Modes:** `0` full, `1` same, `2` valid. **Methods:** `0` direct, `1` fft, `2` overlap-add.
- **Scratch:** work space; its final values have no meaning. Use the length functions to find its size.

| Function | What it does |
| --- | --- |
| [`convolve`](#convolve) | Combines nearby measurements with your chosen weights. |
| [`correlate`](#correlate) | Shows where a known pattern matches your measurements. |
| [`fftconvolve`](#fftconvolve) | Applies your filter to a whole signal with a fast transform. |
| [`fftcorrelate`](#fftcorrelate) | Compares a pattern with a whole signal with a fast transform. |
| [`oaconvolve`](#oaconvolve) | Filters a long record in smaller pieces. |
| [`oacorrelate`](#oacorrelate) | Searches a long record for a short pattern in smaller pieces. |
| [`convolve_auto`](#convolveauto) | Applies your filter and chooses how to do the work. |
| [`correlate_auto`](#correlateauto) | Finds pattern matches and chooses how to do the work. |
| [`circular_convolve`](#circularconvolve) | Filters a repeating record. |
| [`circular_correlate`](#circularcorrelate) | Finds pattern matches in a repeating record. |
| [`circular_convolve_2d`](#circularconvolve2d) | Filters a grid whose opposite edges join. |
| [`circular_correlate_2d`](#circularcorrelate2d) | Finds where a small pattern matches a repeating grid. |
| [`convolve_batch`](#convolvebatch) | Filters several separate records with one set of weights. |
| [`correlate_batch`](#correlatebatch) | Finds pattern matches in several separate records with one set of weights. |
| [`convolve_axis`](#convolveaxis) | Filters each row or column of a grid separately. |
| [`correlate_axis`](#correlateaxis) | Finds pattern matches in each row or column of a grid separately. |
| [`overlap_save`](#overlapsave) | Filters a complete record with the stream filter. |
| [`direct_fir`](#directfir) | Filters a complete record with the stream filter. |
| [`wiener_deconvolve`](#wienerdeconvolve) | Estimates a record before a known filter changed it. |
| [`wiener_deconvolve_nsr`](#wienerdeconvolvensr) | Estimates a record before filtering with a different noise level for each frequency. |
| [`tikhonov_gcv`](#tikhonovgcv) | Scores a smoothing setting for a blurred record. |
| [`richardson_lucy`](#richardsonlucy) | Estimates a nonnegative record before a known filter spread it out. |
| [`method_cost`](#methodcost) | Estimates how much arithmetic a filter method will need. |
| [`choose_method`](#choosemethod) | Suggests a filter method from the record and filter sizes. |
| [`output_len`](#outputlen) | Tells you how much output space your chosen part of the result needs. |
| [`fft_len`](#fftlen) | Tells you how long a transform must be to filter the whole record. |
| [`fft_scratch_len`](#fftscratchlen) | Tells you how much work space a whole-record transform needs. |
| [`oa_block_len`](#oablocklen) | Tells you the transform size for filtering in smaller pieces. |
| [`oa_scratch_len`](#oascratchlen) | Tells you how much work space piece-by-piece filtering needs. |
| [`stream_scratch_len`](#streamscratchlen) | Tells you how much work space a stream filter needs. |
| [`wiener_scratch_len`](#wienerscratchlen) | Tells you how much work space transform-based signal recovery needs. |
| [`rm_conv_error_kind`](#rm_conv_error_kind) | Gives the kind of an error code. |
| [`rm_conv_error_kind_name`](#rm_conv_error_kind_name) | Gives the name of the kind of an error code. |
| [`rm_conv_version`](#rm_conv_version) | Gives the library version text. |

### `convolve`

- **In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

- **Call:**

  ```c
  int32_t rm_conv_convolve(const double *x, size_t nx, const double *k, size_t nk, int32_t mode, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_convolve_f32(const float *x, size_t nx, const float *k, size_t nk, int32_t mode, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | at least one weight; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `mode` | `int32_t` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `nk <= nx` |
  | `out` | `double *`; not null | signal unit times weight unit | output space in signal units times weight units | at least `rm_conv_output_len(nx, nk, mode)` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns the number of samples written to `out`, for the chosen mode.
- **Errors:** The code is not `0` when: An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[3] = {1, 2, 3};
const double k[2] = {1, 2};
double out[8];
size_t n = 0;
int32_t code = rm_conv_convolve(x, 3, k, 2, 0, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 4 values: 1 4 7 6
```

- **Method:** It sums weighted input samples in increasing kernel order.
- **Single precision:** `rm_conv_convolve_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `correlate`

- **In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

- **Call:**

  ```c
  int32_t rm_conv_correlate(const double *x, size_t nx, const double *k, size_t nk, int32_t mode, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_correlate_f32(const float *x, size_t nx, const float *k, size_t nk, int32_t mode, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | at least one weight; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `mode` | `int32_t` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `nk <= nx` |
  | `out` | `double *`; not null | signal unit times weight unit | output space in signal units times weight units | at least `rm_conv_output_len(nx, nk, mode)` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns the number of samples written to `out`, for the chosen mode.
- **Errors:** The code is not `0` when: An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[3] = {1, 2, 3};
const double k[2] = {0, 1};
double out[8];
size_t n = 0;
int32_t code = rm_conv_correlate(x, 3, k, 2, 1, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 3 values: 1 2 3
```

- **Method:** It uses direct sums with the reversed conjugate kernel.
- **Single precision:** `rm_conv_correlate_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `fftconvolve`

- **In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

- **Call:**

  ```c
  int32_t rm_conv_fftconvolve(const double *x, size_t nx, const double *k, size_t nk, int32_t mode, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_fftconvolve_f32(const float *x, size_t nx, const float *k, size_t nk, int32_t mode, RmConvComplex_f32 *scratch, size_t nscratch, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | at least one weight; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `mode` | `int32_t` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `nk <= nx` |
  | `scratch` | `RmConvComplex *`; not null | none | temporary complex elements | at least `rm_conv_fft_scratch_len(nx, nk)` |
  | `nscratch` | `size_t` | samples | number of elements that `scratch` can hold | none stated |
  | `out` | `double *`; not null | signal unit times weight unit | output space in signal units times weight units | at least `rm_conv_output_len(nx, nk, mode)` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns the number of samples written to `out`, for the chosen mode.
- **Errors:** The code is not `0` when: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[3] = {1, 2, 3};
const double k[2] = {1, 2};
RmConvComplex scratch[64];
double out[8];
size_t n = 0;
int32_t code = rm_conv_fftconvolve(x, 3, k, 2, 0, scratch, 64, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 4 values: 1 4 7 6
```

- **Method:** It pads both inputs with zeros and uses FFT multiplication.
- **Single precision:** `rm_conv_fftconvolve_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `fftcorrelate`

- **In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

- **Call:**

  ```c
  int32_t rm_conv_fftcorrelate(const double *x, size_t nx, const double *k, size_t nk, int32_t mode, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_fftcorrelate_f32(const float *x, size_t nx, const float *k, size_t nk, int32_t mode, RmConvComplex_f32 *scratch, size_t nscratch, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | at least one weight; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `mode` | `int32_t` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `nk <= nx` |
  | `scratch` | `RmConvComplex *`; not null | none | temporary complex elements | at least `rm_conv_fft_scratch_len(nx, nk)` |
  | `nscratch` | `size_t` | samples | number of elements that `scratch` can hold | none stated |
  | `out` | `double *`; not null | signal unit times weight unit | output space in signal units times weight units | at least `rm_conv_output_len(nx, nk, mode)` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns the number of samples written to `out`, for the chosen mode.
- **Errors:** The code is not `0` when: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[3] = {1, 2, 3};
const double k[2] = {0, 1};
RmConvComplex scratch[64];
double out[8];
size_t n = 0;
int32_t code = rm_conv_fftcorrelate(x, 3, k, 2, 1, scratch, 64, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 3 values: 1 2 3
```

- **Method:** It uses FFT multiplication with the reversed conjugate kernel.
- **Single precision:** `rm_conv_fftcorrelate_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `oaconvolve`

- **In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

- **Call:**

  ```c
  int32_t rm_conv_oaconvolve(const double *x, size_t nx, const double *k, size_t nk, int32_t mode, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_oaconvolve_f32(const float *x, size_t nx, const float *k, size_t nk, int32_t mode, RmConvComplex_f32 *scratch, size_t nscratch, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | at least one weight; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `mode` | `int32_t` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `nk <= nx` |
  | `scratch` | `RmConvComplex *`; not null | none | temporary complex elements | at least `rm_conv_oa_scratch_len(nx, nk)` |
  | `nscratch` | `size_t` | samples | number of elements that `scratch` can hold | none stated |
  | `out` | `double *`; not null | signal unit times weight unit | output space in signal units times weight units | at least `rm_conv_output_len(nx, nk, mode)` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns the number of samples written to `out`, for the chosen mode.
- **Errors:** The code is not `0` when: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[3] = {1, 2, 3};
const double k[2] = {1, 2};
RmConvComplex scratch[64];
double out[8];
size_t n = 0;
int32_t code = rm_conv_oaconvolve(x, 3, k, 2, 0, scratch, 64, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 4 values: 1 4 7 6
```

- **Method:** It transforms blocks and adds their shared output parts.
- **Single precision:** `rm_conv_oaconvolve_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `oacorrelate`

- **In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

- **Call:**

  ```c
  int32_t rm_conv_oacorrelate(const double *x, size_t nx, const double *k, size_t nk, int32_t mode, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_oacorrelate_f32(const float *x, size_t nx, const float *k, size_t nk, int32_t mode, RmConvComplex_f32 *scratch, size_t nscratch, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | at least one weight; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `mode` | `int32_t` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `nk <= nx` |
  | `scratch` | `RmConvComplex *`; not null | none | temporary complex elements | at least `rm_conv_oa_scratch_len(nx, nk)` |
  | `nscratch` | `size_t` | samples | number of elements that `scratch` can hold | none stated |
  | `out` | `double *`; not null | signal unit times weight unit | output space in signal units times weight units | at least `rm_conv_output_len(nx, nk, mode)` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns the number of samples written to `out`, for the chosen mode.
- **Errors:** The code is not `0` when: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[3] = {1, 2, 3};
const double k[2] = {0, 1};
RmConvComplex scratch[64];
double out[8];
size_t n = 0;
int32_t code = rm_conv_oacorrelate(x, 3, k, 2, 1, scratch, 64, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 3 values: 1 2 3
```

- **Method:** It uses overlap-add with the reversed conjugate kernel.
- **Single precision:** `rm_conv_oacorrelate_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `convolve_auto`

- **In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

- **Call:**

  ```c
  int32_t rm_conv_convolve_auto(const double *x, size_t nx, const double *k, size_t nk, int32_t mode, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_convolve_auto_f32(const float *x, size_t nx, const float *k, size_t nk, int32_t mode, RmConvComplex_f32 *scratch, size_t nscratch, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | at least one weight; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `mode` | `int32_t` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `nk <= nx` |
  | `scratch` | `RmConvComplex *`; not null | none | temporary complex elements | at least `rm_conv_fft_scratch_len(nx, nk)`; required even for a direct choice |
  | `nscratch` | `size_t` | samples | number of elements that `scratch` can hold | none stated |
  | `out` | `double *`; not null | signal unit times weight unit | output space in signal units times weight units | at least `rm_conv_output_len(nx, nk, mode)` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns the number of samples written to `out`, for the chosen mode.
- **Errors:** The code is not `0` when: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[3] = {1, 2, 3};
const double k[2] = {1, 2};
RmConvComplex scratch[64];
double out[8];
size_t n = 0;
int32_t code = rm_conv_convolve_auto(x, 3, k, 2, 0, scratch, 64, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 4 values: 1 4 7 6
```

- **Method:** It chooses direct sums, FFT, or overlap-add from estimated operation counts.
- **Single precision:** `rm_conv_convolve_auto_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `correlate_auto`

- **In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

- **Call:**

  ```c
  int32_t rm_conv_correlate_auto(const double *x, size_t nx, const double *k, size_t nk, int32_t mode, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_correlate_auto_f32(const float *x, size_t nx, const float *k, size_t nk, int32_t mode, RmConvComplex_f32 *scratch, size_t nscratch, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | at least one weight; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `mode` | `int32_t` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `nk <= nx` |
  | `scratch` | `RmConvComplex *`; not null | none | temporary complex elements | at least `rm_conv_fft_scratch_len(nx, nk)`; required even for a direct choice |
  | `nscratch` | `size_t` | samples | number of elements that `scratch` can hold | none stated |
  | `out` | `double *`; not null | signal unit times weight unit | output space in signal units times weight units | at least `rm_conv_output_len(nx, nk, mode)` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns the number of samples written to `out`, for the chosen mode.
- **Errors:** The code is not `0` when: An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[3] = {1, 2, 3};
const double k[2] = {0, 1};
RmConvComplex scratch[64];
double out[8];
size_t n = 0;
int32_t code = rm_conv_correlate_auto(x, 3, k, 2, 1, scratch, 64, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 3 values: 1 2 3
```

- **Method:** It chooses direct, FFT, or overlap-add correlation from estimated operation counts.
- **Single precision:** `rm_conv_correlate_auto_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `circular_convolve`

- **In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

- **Call:**

  ```c
  int32_t rm_conv_circular_convolve(const double *x, size_t nx, const double *k, size_t nk, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_circular_convolve_f32(const float *x, size_t nx, const float *k, size_t nk, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | nonempty and no longer than `x` |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `out` | `double *`; not null | signal unit times weight unit | output space in signal units times weight units | at least `nx` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Writes and returns `nx` samples in signal units times weight units.
- **Errors:** The code is not `0` when: An input is empty, the kernel is longer than the signal, or output space is too short. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[4] = {1, 2, 3, 4};
const double k[2] = {1, 1};
double out[8];
size_t n = 0;
int32_t code = rm_conv_circular_convolve(x, 4, k, 2, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 4 values: 5 3 5 7
```

- **Method:** It sums wrapped input positions in kernel order.
- **Single precision:** `rm_conv_circular_convolve_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `circular_correlate`

- **In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

- **Call:**

  ```c
  int32_t rm_conv_circular_correlate(const double *x, size_t nx, const double *k, size_t nk, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_circular_correlate_f32(const float *x, size_t nx, const float *k, size_t nk, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | nonempty and no longer than `x` |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `out` | `double *`; not null | signal unit times weight unit | output space in signal units times weight units | at least `nx` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Writes and returns `nx` samples in signal units times weight units.
- **Errors:** The code is not `0` when: An input is empty, the kernel is longer than the signal, or output space is too short. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[4] = {1, 2, 3, 4};
const double k[2] = {1, 1};
double out[8];
size_t n = 0;
int32_t code = rm_conv_circular_correlate(x, 4, k, 2, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 4 values: 3 5 7 5
```

- **Method:** It sums wrapped input positions in kernel order with conjugated weights.
- **Single precision:** `rm_conv_circular_correlate_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `circular_convolve_2d`

- **In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

- **Call:**

  ```c
  int32_t rm_conv_circular_convolve_2d(const double *x, size_t nx, size_t rows, const double *k, size_t nk, size_t k_rows, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_circular_convolve_2d_f32(const float *x, size_t nx, size_t rows, const float *k, size_t nk, size_t k_rows, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | nonempty row-major grid in signal units | sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `rows` | `size_t` | none | signal row count | positive and divides `nx` exactly |
  | `k` | `const double *`; not null | weight unit | nonempty row-major weights in weight units | each grid dimension must fit inside the corresponding signal dimension |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `k_rows` | `size_t` | none | kernel row count | positive and divides `nk` exactly |
  | `out` | `double *`; not null | signal unit times weight unit | output space in signal units times weight units | at least `nx` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Writes and returns `nx` samples in signal units times weight units.
- **Errors:** The code is not `0` when: An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[4] = {1, 2, 3, 4};
const double k[2] = {1, 1};
double out[8];
size_t n = 0;
int32_t code = rm_conv_circular_convolve_2d(x, 4, 2, k, 2, 1, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 4 values: 3 3 7 7
```

- **Method:** It sums wrapped input positions in kernel order.
- **Single precision:** `rm_conv_circular_convolve_2d_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `circular_correlate_2d`

- **In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

- **Call:**

  ```c
  int32_t rm_conv_circular_correlate_2d(const double *x, size_t nx, size_t rows, const double *k, size_t nk, size_t k_rows, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_circular_correlate_2d_f32(const float *x, size_t nx, size_t rows, const float *k, size_t nk, size_t k_rows, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | nonempty row-major grid in signal units | sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `rows` | `size_t` | none | signal row count | positive and divides `nx` exactly |
  | `k` | `const double *`; not null | weight unit | nonempty row-major weights in weight units | each grid dimension must fit inside the corresponding signal dimension |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `k_rows` | `size_t` | none | kernel row count | positive and divides `nk` exactly |
  | `out` | `double *`; not null | signal unit times weight unit | output space in signal units times weight units | at least `nx` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Writes and returns `nx` samples in signal units times weight units.
- **Errors:** The code is not `0` when: An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[4] = {1, 2, 3, 4};
const double k[2] = {1, 1};
double out[8];
size_t n = 0;
int32_t code = rm_conv_circular_correlate_2d(x, 4, 2, k, 2, 1, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 4 values: 3 3 7 7
```

- **Method:** It sums wrapped input positions in kernel order with conjugated weights.
- **Single precision:** `rm_conv_circular_correlate_2d_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `convolve_batch`

- **In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

- **Call:**

  ```c
  int32_t rm_conv_convolve_batch(const double *x, size_t nx, const size_t *lens, size_t nlens, const double *k, size_t nk, int32_t mode, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_convolve_batch_f32(const float *x, size_t nx, const size_t *lens, size_t nlens, const float *k, size_t nk, int32_t mode, RmConvComplex_f32 *scratch, size_t nscratch, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `lens` | `const size_t *`; not null | none | sample counts for consecutive records within `x` | nonempty, all positive, with a checked sum equal to `nx` |
  | `nlens` | `size_t` | samples | number of values in `lens` | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | at least one weight; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `mode` | `int32_t` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `nk <= nx` |
  | `scratch` | `RmConvComplex *`; not null | none | complex work elements | at least `rm_conv_fft_scratch_len(max(lens), nk)` |
  | `nscratch` | `size_t` | samples | number of elements that `scratch` can hold | none stated |
  | `out` | `double *`; not null | signal unit times weight unit | samples in signal units times weight units | space for the sum of `output_len` over all records |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Writes each record result in record order and returns their total sample count.
- **Errors:** The code is not `0` when: `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `nx` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[5] = {1, 2, 3, 4, 5};
const size_t lens[2] = {2, 3};
const double k[2] = {1, 1};
RmConvComplex scratch[64];
double out[8];
size_t n = 0;
int32_t code = rm_conv_convolve_batch(x, 5, lens, 2, k, 2, 0, scratch, 64, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 7 values: 1 3 2 3 7 9 5
```

- **Method:** It applies automatic convolution separately to each record or lane.
- **Single precision:** `rm_conv_convolve_batch_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `correlate_batch`

- **In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

- **Call:**

  ```c
  int32_t rm_conv_correlate_batch(const double *x, size_t nx, const size_t *lens, size_t nlens, const double *k, size_t nk, int32_t mode, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_correlate_batch_f32(const float *x, size_t nx, const size_t *lens, size_t nlens, const float *k, size_t nk, int32_t mode, RmConvComplex_f32 *scratch, size_t nscratch, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `lens` | `const size_t *`; not null | none | sample counts for consecutive records within `x` | nonempty, all positive, with a checked sum equal to `nx` |
  | `nlens` | `size_t` | samples | number of values in `lens` | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | at least one weight; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `mode` | `int32_t` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `nk <= nx` |
  | `scratch` | `RmConvComplex *`; not null | none | complex work elements | at least `rm_conv_fft_scratch_len(max(lens), nk)` |
  | `nscratch` | `size_t` | samples | number of elements that `scratch` can hold | none stated |
  | `out` | `double *`; not null | signal unit times weight unit | samples in signal units times weight units | space for the sum of `output_len` over all records |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Writes each record result in record order and returns their total sample count.
- **Errors:** The code is not `0` when: `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `nx` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[5] = {1, 2, 3, 4, 5};
const size_t lens[2] = {2, 3};
const double k[2] = {1, 1};
RmConvComplex scratch[64];
double out[8];
size_t n = 0;
int32_t code = rm_conv_correlate_batch(x, 5, lens, 2, k, 2, 0, scratch, 64, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 7 values: 1 3 2 3 7 9 5
```

- **Method:** It applies automatic correlation separately to each record or lane.
- **Single precision:** `rm_conv_correlate_batch_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `convolve_axis`

- **In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

- **Call:**

  ```c
  int32_t rm_conv_convolve_axis(const double *x, size_t nx, const size_t *shape, size_t axis, const double *k, size_t nk, int32_t mode, RmConvComplex *scratch, size_t nscratch, double *lane, size_t nlane, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_convolve_axis_f32(const float *x, size_t nx, const size_t *shape, size_t axis, const float *k, size_t nk, int32_t mode, RmConvComplex_f32 *scratch, size_t nscratch, float *lane, size_t nlane, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `shape` | `const size_t *`; not null | none | `[rows, cols]`, in samples | both positive; their checked product equals `nx` |
  | `axis` | `size_t` | none | `0` for columns or `1` for rows | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | at least one weight; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `mode` | `int32_t` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `nk <= nx` |
  | `scratch` | `RmConvComplex *`; not null | none | complex work elements | at least `rm_conv_fft_scratch_len(shape[axis], nk)` |
  | `nscratch` | `size_t` | samples | number of elements that `scratch` can hold | none stated |
  | `lane` | `double *`; not null | none | temporary samples | for axis 0, at least `shape[0] + m`, where `m = rm_conv_output_len(shape[0], nk, mode)`; axis 1 accepts an empty buffer |
  | `nlane` | `size_t` | samples | number of values that `lane` can hold | none stated |
  | `out` | `double *`; not null | signal unit times weight unit | samples in signal units times weight units | at least the product of the unchanged dimension and `rm_conv_output_len(shape[axis], nk, mode)` |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.
- **Errors:** The code is not `0` when: `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `nx` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[6] = {1, 2, 3, 4, 5, 6};
const size_t shape[2] = {2, 3};
const double k[2] = {1, 1};
RmConvComplex scratch[64];
double lane[8];
double out[8];
size_t n = 0;
int32_t code = rm_conv_convolve_axis(x, 6, shape, 1, k, 2, 0, scratch, 64, lane, 8, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 8 values: 1 3 5 3 4 9 11 6
```

- **Method:** It applies automatic convolution separately to each record or lane.
- **Single precision:** `rm_conv_convolve_axis_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `correlate_axis`

- **In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

- **Call:**

  ```c
  int32_t rm_conv_correlate_axis(const double *x, size_t nx, const size_t *shape, size_t axis, const double *k, size_t nk, int32_t mode, RmConvComplex *scratch, size_t nscratch, double *lane, size_t nlane, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_correlate_axis_f32(const float *x, size_t nx, const size_t *shape, size_t axis, const float *k, size_t nk, int32_t mode, RmConvComplex_f32 *scratch, size_t nscratch, float *lane, size_t nlane, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `shape` | `const size_t *`; not null | none | `[rows, cols]`, in samples | both positive; their checked product equals `nx` |
  | `axis` | `size_t` | none | `0` for columns or `1` for rows | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | at least one weight; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `mode` | `int32_t` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `nk <= nx` |
  | `scratch` | `RmConvComplex *`; not null | none | complex work elements | at least `rm_conv_fft_scratch_len(shape[axis], nk)` |
  | `nscratch` | `size_t` | samples | number of elements that `scratch` can hold | none stated |
  | `lane` | `double *`; not null | none | temporary samples | for axis 0, at least `shape[0] + m`, where `m = rm_conv_output_len(shape[0], nk, mode)`; axis 1 accepts an empty buffer |
  | `nlane` | `size_t` | samples | number of values that `lane` can hold | none stated |
  | `out` | `double *`; not null | signal unit times weight unit | samples in signal units times weight units | at least the product of the unchanged dimension and `rm_conv_output_len(shape[axis], nk, mode)` |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.
- **Errors:** The code is not `0` when: `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `nx` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[6] = {1, 2, 3, 4, 5, 6};
const size_t shape[2] = {2, 3};
const double k[2] = {1, 1};
RmConvComplex scratch[64];
double lane[8];
double out[8];
size_t n = 0;
int32_t code = rm_conv_correlate_axis(x, 6, shape, 1, k, 2, 0, scratch, 64, lane, 8, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 8 values: 1 3 5 3 4 9 11 6
```

- **Method:** It applies automatic correlation separately to each record or lane.
- **Single precision:** `rm_conv_correlate_axis_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `overlap_save`

- **In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

- **Call:**

  ```c
  int32_t rm_conv_overlap_save(const double *x, size_t nx, const double *k, size_t nk, size_t block, RmConvComplex *scratch, size_t nscratch, double *history, size_t nhistory, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_overlap_save_f32(const float *x, size_t nx, const float *k, size_t nk, size_t block, RmConvComplex_f32 *scratch, size_t nscratch, float *history, size_t nhistory, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | at least one weight; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `block` | `size_t` | none | input group length in samples | at least 1 |
  | `scratch` | `RmConvComplex *`; not null | none | complex work elements | at least `rm_conv_stream_scratch_len(nk, block)` |
  | `nscratch` | `size_t` | samples | number of elements that `scratch` can hold | none stated |
  | `history` | `double *`; not null | signal unit | temporary samples in signal units | exactly `nk - 1` elements |
  | `nhistory` | `size_t` | samples | number of values that `history` can hold | none stated |
  | `out` | `double *`; not null | signal unit times weight unit | output space in signal units times weight units | at least `nx + nk - 1` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Writes and returns `nx + nk - 1` samples and resets history.
- **Errors:** The code is not `0` when: An input is empty, history has the wrong length, or output space is too short. Block can be zero or scratch can be too short. A required length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[6] = {1, 2, 3, 4, 5, 6};
const double k[2] = {1, 1};
RmConvComplex scratch[64];
double history[1] = {0};
double out[8];
size_t n = 0;
int32_t code = rm_conv_overlap_save(x, 6, k, 2, 4, scratch, 64, history, 1, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 7 values: 1 3 5 7 9 11 6
```

- **Method:** It constructs a transform stream filter, processes the input, and flushes the tail.
- **Single precision:** `rm_conv_overlap_save_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `direct_fir`

- **In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

- **Call:**

  ```c
  int32_t rm_conv_direct_fir(const double *x, size_t nx, const double *k, size_t nk, double *history, size_t nhistory, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_direct_fir_f32(const float *x, size_t nx, const float *k, size_t nk, float *history, size_t nhistory, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `const double *`; not null | signal unit | signal samples in signal units | at least one sample; sample values are not restricted |
  | `nx` | `size_t` | samples | number of values in `x` | none stated |
  | `k` | `const double *`; not null | weight unit | weights in weight units | at least one weight; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `history` | `double *`; not null | signal unit | temporary samples in signal units | exactly `nk - 1` elements |
  | `nhistory` | `size_t` | samples | number of values that `history` can hold | none stated |
  | `out` | `double *`; not null | signal unit times weight unit | output space in signal units times weight units | at least `nx + nk - 1` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Writes and returns `nx + nk - 1` samples and resets history.
- **Errors:** The code is not `0` when: An input is empty, history has the wrong length, or output space is too short. A required length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[3] = {1, 2, 3};
const double k[2] = {1, 1};
double history[1] = {0};
double out[8];
size_t n = 0;
int32_t code = rm_conv_direct_fir(x, 3, k, 2, history, 1, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 4 values: 1 3 5 3
```

- **Method:** It constructs a direct stream filter, processes the input, and flushes the tail.
- **Single precision:** `rm_conv_direct_fir_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `wiener_deconvolve`

- **In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

- **Call:**

  ```c
  int32_t rm_conv_wiener_deconvolve(const double *y, size_t ny, const double *k, size_t nk, double snr, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_wiener_deconvolve_f32(const float *y, size_t ny, const float *k, size_t nk, float snr, RmConvComplex_f32 *scratch, size_t nscratch, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | `const double *`; not null | signal unit | observations in signal units | length is a nonzero power of two; sample values are not restricted |
  | `ny` | `size_t` | samples | number of values in `y` | none stated |
  | `k` | `const double *`; not null | none | weights with no unit | between 1 and `ny` elements; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `snr` | `double` | none | signal-to-noise power ratio | no unit; finite and greater than zero |
  | `scratch` | `RmConvComplex *`; not null | none | complex work elements | at least `rm_conv_wiener_scratch_len(ny)` |
  | `nscratch` | `size_t` | samples | number of elements that `scratch` can hold | none stated |
  | `out` | `double *`; not null | signal unit | space in signal units | at least `ny` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Writes and returns `ny` estimated samples in signal units; the model joins the end to the start.
- **Errors:** The code is not `0` when: The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double y[4] = {1, 2, 1, 0};
const double k[2] = {1, 0.5};
RmConvComplex scratch[64];
double out[8];
size_t n = 0;
int32_t code = rm_conv_wiener_deconvolve(y, 4, k, 2, 100, scratch, 64, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 4 values: 1.06054 1.45737 0.266891 -0.129934
```

- **Method:** It applies a Wiener filter in frequency space with the reciprocal of `snr` as noise strength.
- **Single precision:** `rm_conv_wiener_deconvolve_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `wiener_deconvolve_nsr`

- **In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

- **Call:**

  ```c
  int32_t rm_conv_wiener_deconvolve_nsr(const double *y, size_t ny, const double *k, size_t nk, const double *nsr, size_t nnsr, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_wiener_deconvolve_nsr_f32(const float *y, size_t ny, const float *k, size_t nk, const float *nsr, size_t nnsr, RmConvComplex_f32 *scratch, size_t nscratch, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | `const double *`; not null | signal unit | observations in signal units | length is a nonzero power of two; sample values are not restricted |
  | `ny` | `size_t` | samples | number of values in `y` | none stated |
  | `k` | `const double *`; not null | none | weights with no unit | between 1 and `ny` elements; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `nsr` | `const double *`; not null | none | noise-to-signal power ratios | no unit; exactly `ny` finite positive values in FFT bin order |
  | `nnsr` | `size_t` | samples | number of values in `nsr` | none stated |
  | `scratch` | `RmConvComplex *`; not null | none | complex work elements | at least `rm_conv_wiener_scratch_len(ny)` |
  | `nscratch` | `size_t` | samples | number of elements that `scratch` can hold | none stated |
  | `out` | `double *`; not null | signal unit | space in signal units | at least `ny` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Writes and returns `ny` estimated samples in signal units; the model joins the end to the start.
- **Errors:** The code is not `0` when: The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range and array length. Scratch length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double y[4] = {1, 2, 1, 0};
const double k[2] = {1, 0.5};
const double nsr[4] = {0.01, 0.01, 0.01, 0.01};
RmConvComplex scratch[64];
double out[8];
size_t n = 0;
int32_t code = rm_conv_wiener_deconvolve_nsr(y, 4, k, 2, nsr, 4, scratch, 64, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 4 values: 1.06054 1.45737 0.266891 -0.129934
```

- **Method:** It applies a Wiener filter with one noise strength per frequency bin.
- **Single precision:** `rm_conv_wiener_deconvolve_nsr_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `tikhonov_gcv`

- **In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

- **Call:**

  ```c
  int32_t rm_conv_tikhonov_gcv(const double *y, size_t ny, const double *k, size_t nk, double lambda, RmConvComplex *scratch, size_t nscratch, double *written, RmConvErrorDetail *detail);
  int32_t rm_conv_tikhonov_gcv_f32(const float *y, size_t ny, const float *k, size_t nk, float lambda, RmConvComplex_f32 *scratch, size_t nscratch, float *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | `const double *`; not null | signal unit | observations in signal units | length is a nonzero power of two; sample values are not restricted |
  | `ny` | `size_t` | samples | number of values in `y` | none stated |
  | `k` | `const double *`; not null | none | weights with no unit | between 1 and `ny` elements; sample values are not restricted |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `lambda` | `double` | none | smoothing strength | no unit; finite and greater than zero |
  | `scratch` | `RmConvComplex *`; not null | none | complex work elements | at least `rm_conv_wiener_scratch_len(ny)` |
  | `nscratch` | `size_t` | samples | number of elements that `scratch` can hold | none stated |
  | `written` | `double *`; not null | see Result | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns one GCV score in squared observation units (squared signal units); smaller scores indicate a better setting by this rule.
- **Errors:** The code is not `0` when: The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double y[4] = {1, 2, 1, 0};
const double k[2] = {1, 0.5};
RmConvComplex scratch[64];
double score = 0;
int32_t code = rm_conv_tikhonov_gcv(y, 4, k, 2, 0.1, scratch, 64, &score, NULL);
printf("code %d, score %g\n", code, score);
```

```text
code 0, score 0.321045
```

- **Method:** It transforms the inputs and sums residual weights in frequency order to compute a GCV score.
- **Single precision:** `rm_conv_tikhonov_gcv_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `richardson_lucy`

- **In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

- **Call:**

  ```c
  int32_t rm_conv_richardson_lucy(const double *y, size_t ny, const double *k, size_t nk, size_t iterations, double *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_richardson_lucy_f32(const float *y, size_t ny, const float *k, size_t nk, size_t iterations, float *scratch, size_t nscratch, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `y` | `const double *`; not null | signal unit | real `f32` or `f64` samples in signal units | nonempty, finite, and nonnegative |
  | `ny` | `size_t` | samples | number of values in `y` | none stated |
  | `k` | `const double *`; not null | none | real weights with no unit | nonempty, finite, nonnegative, no longer than `y`, and with sum greater than zero |
  | `nk` | `size_t` | samples | number of values in `k` | none stated |
  | `iterations` | `size_t` | none | correction count | at least 1; no unit |
  | `scratch` | `double *`; not null | none | real work elements | at least `2 * ny` samples |
  | `nscratch` | `size_t` | samples | number of elements that `scratch` can hold | none stated |
  | `out` | `double *`; not null | signal unit | space in signal units | at least `ny` samples |
  | `nout` | `size_t` | samples | number of values that `out` can hold | none stated |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Writes and returns `ny` estimated samples in signal units for a circular filter model.
- **Errors:** The code is not `0` when: A sample or length violates the stated range, the kernel sum is not positive, the iteration count is zero, or a buffer is too short. Work length can exceed `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double y[4] = {1, 2, 1, 0};
const double k[2] = {0.5, 0.5};
double scratch[64];
double out[8];
size_t n = 0;
int32_t code = rm_conv_richardson_lucy(y, 4, k, 2, 5, scratch, 64, out, 8, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```

```text
code 0, 4 values: 2.01474 1.96816 0.0170996 0
```

- **Method:** It starts with the observations and repeats direct circular filtering with corrections made by multiplication.
- **Single precision:** `rm_conv_richardson_lucy_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `method_cost`

- **In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

- **Call:**

  ```c
  int32_t rm_conv_method_cost(int32_t method, size_t nx, size_t nk, int32_t complex, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_method_cost_f32(int32_t method, size_t nx, size_t nk, int32_t complex, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `method` | `int32_t` | none | `Direct`, `Fft`, or `OverlapAdd` | no unit |
  | `nx` | `size_t` | none | signal length in samples | 1 to `the largest `size_t`::MAX` |
  | `nk` | `size_t` | none | kernel length in samples | 1 to `the largest `size_t`::MAX` |
  | `complex` | `int32_t` | none | true for complex samples, false for real samples | no unit |
  | `written` | `size_t *`; not null | samples | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns an estimated real-operation count, capped at `the largest `size_t`::MAX`; it is not a time in seconds.
- **Errors:** The code is not `0` when: Either input length is zero, or the selected transform method needs a transform length that exceeds `the largest `size_t``. Direct counts saturate without failure. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t n = 0;
int32_t code = rm_conv_method_cost(0, 100, 10, 0, &n, NULL);
printf("code %d, cost %zu\n", code, n);
```

```text
code 0, cost 2000
```

- **Method:** It counts operations with a fixed cost model.
- **Single precision:** `rm_conv_method_cost_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `choose_method`

- **In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

- **Call:**

  ```c
  int32_t rm_conv_choose_method(size_t nx, size_t nk, int32_t complex, int32_t finite, int32_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_choose_method_f32(size_t nx, size_t nk, int32_t complex, int32_t finite, int32_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx` | `size_t` | none | signal length in samples | 1 to `the largest `size_t`::MAX` |
  | `nk` | `size_t` | none | kernel length in samples | 1 to `the largest `size_t`::MAX` |
  | `complex` | `int32_t` | none | true for complex samples, false for real samples | no unit |
  | `finite` | `int32_t` | none | true only when all input samples are finite | no unit |
  | `written` | `int32_t *`; not null | see Result | the count that the call wrote | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns `Direct`, `Fft`, or `OverlapAdd`; ties prefer them in that order. A false `finite` selects `Direct`.
- **Errors:** The code is not `0` when: Either input length is zero; unavailable transform sizes are skipped. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
int32_t chosen = 0;
int32_t code = rm_conv_choose_method(100, 10, 0, 1, &chosen, NULL);
printf("code %d, method %d\n", code, (int)chosen);
```

```text
code 0, method 0
```

- **Method:** It compares fixed operation estimates and chooses the least cost.
- **Single precision:** `rm_conv_choose_method_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `output_len`

- **In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

- **Call:**

  ```c
  int32_t rm_conv_output_len(size_t nx, size_t nk, int32_t mode, size_t *out, RmConvErrorDetail *detail);
  int32_t rm_conv_output_len_f32(size_t nx, size_t nk, int32_t mode, size_t *out, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx` | `size_t` | none | signal length in samples | 1 to `the largest `size_t`::MAX` |
  | `nk` | `size_t` | none | kernel length in samples | 1 to `the largest `size_t`::MAX` |
  | `mode` | `int32_t` | none | Mode code: `0` full, `1` same, `2` valid. | `2` (valid) needs `nk <= nx` |
  | `out` | `size_t *`; not null | none | output space | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns a sample count: `nx + nk - 1` for Full, `nx` for Same, or `nx - nk + 1` for Valid.
- **Errors:** The code is not `0` when: Either length is zero, Valid has `nk > nx`, or the Full length exceeds `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t len = 0;
int32_t code = rm_conv_output_len(5, 3, 2, &len, NULL);
printf("code %d, value %zu\n", code, len);
```

```text
code 0, value 3
```

- **Method:** It selects the requested output window with checked integer arithmetic.
- **Single precision:** `rm_conv_output_len_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `fft_len`

- **In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

- **Call:**

  ```c
  int32_t rm_conv_fft_len(size_t nx, size_t nk, size_t *out, RmConvErrorDetail *detail);
  int32_t rm_conv_fft_len_f32(size_t nx, size_t nk, size_t *out, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx` | `size_t` | none | signal length in samples | 1 to `the largest `size_t`::MAX` |
  | `nk` | `size_t` | none | kernel length in samples | 1 to `the largest `size_t`::MAX` |
  | `out` | `size_t *`; not null | none | output space | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns the smallest power of two at least `nx + nk - 1`, in samples.
- **Errors:** The code is not `0` when: Either length is zero or the full length or its next power of two exceeds `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t len = 0;
int32_t code = rm_conv_fft_len(3, 2, &len, NULL);
printf("code %d, value %zu\n", code, len);
```

```text
code 0, value 4
```

- **Method:** It rounds the full output length up to a power of two.
- **Single precision:** `rm_conv_fft_len_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `fft_scratch_len`

- **In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

- **Call:**

  ```c
  int32_t rm_conv_fft_scratch_len(size_t nx, size_t nk, size_t *out, RmConvErrorDetail *detail);
  int32_t rm_conv_fft_scratch_len_f32(size_t nx, size_t nk, size_t *out, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx` | `size_t` | none | signal length in samples | 1 to `the largest `size_t`::MAX` |
  | `nk` | `size_t` | none | kernel length in samples | 1 to `the largest `size_t`::MAX` |
  | `out` | `size_t *`; not null | none | output space | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns `2 * L + L / 2` complex elements, where `L = rm_conv_fft_len(nx, nk)`.
- **Errors:** The code is not `0` when: Either length is zero or the transform or work length exceeds `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t len = 0;
int32_t code = rm_conv_fft_scratch_len(3, 2, &len, NULL);
printf("code %d, value %zu\n", code, len);
```

```text
code 0, value 10
```

- **Method:** It counts two transform buffers and their shared rotation factors.
- **Single precision:** `rm_conv_fft_scratch_len_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `oa_block_len`

- **In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

- **Call:**

  ```c
  int32_t rm_conv_oa_block_len(size_t nx, size_t nk, size_t *out, RmConvErrorDetail *detail);
  int32_t rm_conv_oa_block_len_f32(size_t nx, size_t nk, size_t *out, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx` | `size_t` | none | signal length in samples | 1 to `the largest `size_t`::MAX` |
  | `nk` | `size_t` | none | kernel length in samples | 1 to `the largest `size_t`::MAX` |
  | `out` | `size_t *`; not null | none | output space | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns an FFT length `N` in samples. It is the smaller of `rm_conv_fft_len(nx, nk)` and the next power of two at least `8 * nk`; if the latter cannot fit, it uses the full FFT length. Each block holds `N - nk + 1` input samples.
- **Errors:** The code is not `0` when: Either length is zero or the full transform length exceeds `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t len = 0;
int32_t code = rm_conv_oa_block_len(100, 10, &len, NULL);
printf("code %d, value %zu\n", code, len);
```

```text
code 0, value 128
```

- **Method:** It chooses a power-of-two transform length from the kernel size and full length.
- **Single precision:** `rm_conv_oa_block_len_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `oa_scratch_len`

- **In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

- **Call:**

  ```c
  int32_t rm_conv_oa_scratch_len(size_t nx, size_t nk, size_t *out, RmConvErrorDetail *detail);
  int32_t rm_conv_oa_scratch_len_f32(size_t nx, size_t nk, size_t *out, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nx` | `size_t` | none | signal length in samples | 1 to `the largest `size_t`::MAX` |
  | `nk` | `size_t` | none | kernel length in samples | 1 to `the largest `size_t`::MAX` |
  | `out` | `size_t *`; not null | none | output space | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns `2 * N + N / 2` complex elements, where `N = rm_conv_oa_block_len(nx, nk)`.
- **Errors:** The code is not `0` when: Either length is zero or a required transform or work length exceeds `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t len = 0;
int32_t code = rm_conv_oa_scratch_len(100, 10, &len, NULL);
printf("code %d, value %zu\n", code, len);
```

```text
code 0, value 320
```

- **Method:** It counts the overlap-add transform buffers and rotation factors.
- **Single precision:** `rm_conv_oa_scratch_len_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `stream_scratch_len`

- **In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

- **Call:**

  ```c
  int32_t rm_conv_stream_scratch_len(size_t nk, size_t block, size_t *out, RmConvErrorDetail *detail);
  int32_t rm_conv_stream_scratch_len_f32(size_t nk, size_t block, size_t *out, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nk` | `size_t` | none | kernel length in samples | at least 1 |
  | `block` | `size_t` | none | maximum group length in samples | at least 1 |
  | `out` | `size_t *`; not null | none | output space | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`.
- **Errors:** The code is not `0` when: Either input is zero or a required length exceeds `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t len = 0;
int32_t code = rm_conv_stream_scratch_len(3, 4, &len, NULL);
printf("code %d, value %zu\n", code, len);
```

```text
code 0, value 20
```

- **Method:** It rounds the combined group and history length up and counts transform work space.
- **Single precision:** `rm_conv_stream_scratch_len_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `wiener_scratch_len`

- **In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

- **Call:**

  ```c
  int32_t rm_conv_wiener_scratch_len(size_t ny, size_t *out, RmConvErrorDetail *detail);
  int32_t rm_conv_wiener_scratch_len_f32(size_t ny, size_t *out, RmConvErrorDetail *detail);
  ```
- **Inputs:** (each row is one C argument; the `f32` call uses `float` where the table says `double`)

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ny` | `size_t` | none | observed signal length in samples | a nonzero power of two |
  | `out` | `size_t *`; not null | none | output space | none stated |
  | `detail` | `RmConvErrorDetail *`; may be null | none | storage for the error detail | may be null |
- **Result:** `int32_t` code, `0` on success. The values are written through the pointers. Returns `2 * ny + ny / 2` complex elements.
- **Errors:** The code is not `0` when: The length is zero, is not a power of two, or the work length exceeds `the largest `size_t``. The kind `RM_CONV_INVALID_INPUT` (1) gives the position of the faulty argument in the code and its name in `detail.field`; correct that argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means a length is too large to calculate.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t len = 0;
int32_t code = rm_conv_wiener_scratch_len(8, &len, NULL);
printf("code %d, value %zu\n", code, len);
```

```text
code 0, value 20
```

- **Method:** It counts two transform buffers and rotation factors.
- **Single precision:** `rm_conv_wiener_scratch_len_f32` takes the same arguments with `float` and `RmConvComplex_f32`.

### `rm_conv_error_kind`

- **In plain words:** Gives the kind of an error code: the low byte of the code.

- **Call:** `int32_t rm_conv_error_kind(int32_t code);`
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `code` | `int32_t` | none | An error code from another call. | any value |
- **Result:** `int32_t`. The kind, from `0` to `5`.
- **Errors:** None. The function cannot fail.
- **Example:**

```c
printf("%d\n", rm_conv_error_kind(769));
```

```text
1
```

- **Method:** It keeps the low byte of the code.

### `rm_conv_error_kind_name`

- **In plain words:** Gives the name of the kind of an error code.

- **Call:** `const char *rm_conv_error_kind_name(int32_t code);`
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `code` | `int32_t` | none | An error code from another call. | any value |
- **Result:** `const char *`. A static text such as `invalid_input`. Do not free it.
- **Errors:** None. The function cannot fail.
- **Example:**

```c
printf("%s\n", rm_conv_error_kind_name(769));
```

```text
invalid_input
```

- **Method:** It looks up the kind in a fixed list of names.

### `rm_conv_version`

- **In plain words:** Gives the version text of the library.

- **Call:** `const char *rm_conv_version(void);`
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | none | none | none | The function takes no argument. | none |
- **Result:** `const char *`. A static text such as `0.1.2`. Do not free it.
- **Errors:** None. The function cannot fail.
- **Example:**

```c
printf("%s\n", rm_conv_version());
```

```text
0.1.2
```

- **Method:** It returns the version of the crate that built the library.

Not in this language: OverlapSave::new, OverlapSave::process, OverlapSave::flush, DirectFir::new, DirectFir::process, DirectFir::flush, Complex::new, Complex::conj, Complex::scale, Complex::norm_sqr, Complex::abs, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::sqrt, Float::hypot, Float::is_finite, Sample::conj, Sample::to_complex, Sample::from_complex, Sample::scale, Sample::modulus, Sample::is_finite

The Rust crate has streaming objects, complex number helpers and number helpers. The C library has none of them. Use `rm_conv_overlap_save` and `rm_conv_direct_fir` to filter a whole record.

### `upfirdn_len`
- **In plain words:** Tells you how many samples `upfirdn` writes.

- **Call:**
  ```c
  int32_t rm_conv_upfirdn_len(size_t nx, size_t nh, size_t up, size_t down, size_t *out, RmConvErrorDetail *detail);
  int32_t rm_conv_upfirdn_len_f32(size_t nx, size_t nh, size_t up, size_t down, size_t *out, RmConvErrorDetail *detail);
  ```
- **Inputs:** `nx` signal samples, `nh` filter taps, `up` and `down` the integer factors (each at least 1), `out` the result (not null), `detail` may be null.
- **Result:** `int32_t` code, `0` on success. `*out` is the output length in samples.
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names `up`, `down`, `nx` or `nh` when a value is 0. A null `out` gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means the length does not fit in `size_t`.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t n = 0;
int32_t code = rm_conv_upfirdn_len(5, 3, 2, 1, &n, NULL);
printf("code %d, length %zu\n", code, n);
```
```text
code 0, length 11
```
- **Method:** Counts the samples of the upsampled signal, the full filtering and the downsampling.

### `resample_poly_len`
- **In plain words:** Tells you how many samples the polyphase resampler writes.

- **Call:**
  ```c
  int32_t rm_conv_resample_poly_len(size_t nx, size_t up, size_t down, size_t *out, RmConvErrorDetail *detail);
  int32_t rm_conv_resample_poly_len_f32(size_t nx, size_t up, size_t down, size_t *out, RmConvErrorDetail *detail);
  ```
- **Inputs:** `nx` signal samples, `up` and `down` the factors (each at least 1), `out` the result (not null), `detail` may be null.
- **Result:** `int32_t` code, `0` on success. `*out` is `ceil(nx * up / down)` samples.
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names `up` or `down` when it is 0. A null `out` gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means the length does not fit in `size_t`.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t n = 0;
int32_t code = rm_conv_resample_poly_len(10, 3, 2, &n, NULL);
printf("code %d, length %zu\n", code, n);
```
```text
code 0, length 15
```
- **Method:** The ratio is divided by its greatest common divisor, then the length is rounded up.

### `kaiser_filter_len`
- **In plain words:** Tells you how many taps the designed low-pass filter has.

- **Call:**
  ```c
  int32_t rm_conv_kaiser_filter_len(size_t up, size_t down, size_t half_width, size_t *out, RmConvErrorDetail *detail);
  int32_t rm_conv_kaiser_filter_len_f32(size_t up, size_t down, size_t half_width, size_t *out, RmConvErrorDetail *detail);
  ```
- **Inputs:** `up` and `down` the factors (each at least 1), `half_width` the half width in input samples (at least 1), `out` the result (not null), `detail` may be null.
- **Result:** `int32_t` code, `0` on success. `*out` is `2 * half_width * max(up, down) + 1` after the ratio is reduced.
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names the argument that is 0. A null `out` gives `RM_CONV_NULL_POINTER` (3). `RM_CONV_NO_VALUE` (2) means the length does not fit in `size_t`.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t n = 0;
int32_t code = rm_conv_kaiser_filter_len(2, 1, 4, &n, NULL);
printf("code %d, taps %zu\n", code, n);
```
```text
code 0, taps 17
```
- **Method:** The filter is odd in length so that it has a centre tap.

### `savgol_coeffs_work_len`
- **In plain words:** Tells you how many `f64` work values `savgol_coeffs` needs.

- **Call:**
  ```c
  int32_t rm_conv_savgol_coeffs_work_len(size_t window, size_t degree, size_t *out, RmConvErrorDetail *detail);
  int32_t rm_conv_savgol_coeffs_work_len_f32(size_t window, size_t degree, size_t *out, RmConvErrorDetail *detail);
  ```
- **Inputs:** `window` the window length (odd), `degree` the polynomial degree (less than `window`), `out` the result (not null), `detail` may be null.
- **Result:** `int32_t` code, `0` on success. `*out` is `window + 6 * (degree + 1)` values.
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names `window` or `degree` when the window is even or the degree is too large. A null `out` gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t n = 0;
int32_t code = rm_conv_savgol_coeffs_work_len(5, 2, &n, NULL);
printf("code %d, work %zu\n", code, n);
```
```text
code 0, work 23
```
- **Method:** The three-term recurrence of discrete orthogonal polynomials keeps the work memory small.

### `savgol_filter_work_len`
- **In plain words:** Tells you how many `f64` work values `savgol_filter` and `savgol_filter_u` need.

- **Call:**
  ```c
  int32_t rm_conv_savgol_filter_work_len(size_t window, size_t degree, size_t *out, RmConvErrorDetail *detail);
  int32_t rm_conv_savgol_filter_work_len_f32(size_t window, size_t degree, size_t *out, RmConvErrorDetail *detail);
  ```
- **Inputs:** `window` the window length (odd), `degree` the polynomial degree (less than `window`), `out` the result (not null), `detail` may be null.
- **Result:** `int32_t` code, `0` on success. `*out` is `2 * window + 6 * (degree + 1)` values.
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names `window` or `degree` when the window is even or the degree is too large. A null `out` gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t n = 0;
int32_t code = rm_conv_savgol_filter_work_len(5, 2, &n, NULL);
printf("code %d, work %zu\n", code, n);
```
```text
code 0, work 28
```
- **Method:** The work holds the weights and the recurrence terms.

### `gaussian_kernel_len`
- **In plain words:** Tells you how many taps a Gaussian kernel has.

- **Call:**
  ```c
  int32_t rm_conv_gaussian_kernel_len(double sigma, double truncate, size_t *out, RmConvErrorDetail *detail);
  int32_t rm_conv_gaussian_kernel_len_f32(float sigma, float truncate, size_t *out, RmConvErrorDetail *detail);
  ```
- **Inputs:** `sigma` the standard deviation in samples (finite, above 0), `truncate` the radius in standard deviations (finite, above 0), `out` the result (not null), `detail` may be null.
- **Result:** `int32_t` code, `0` on success. `*out` is `2 * ceil(truncate * sigma) + 1` taps.
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names `sigma` or `truncate` when it is not finite or not above 0. A null `out` gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t n = 0;
int32_t code = rm_conv_gaussian_kernel_len(1.0, 4.0, &n, NULL);
printf("code %d, taps %zu\n", code, n);
```
```text
code 0, taps 9
```
- **Method:** The radius is the cut-off times sigma, rounded up.

### `upfirdn`
- **In plain words:** Inserts zeros, filters, and keeps one sample in each group. Use it with a filter of your own.

- **Call:**
  ```c
  int32_t rm_conv_upfirdn(const double *x, size_t nx, const double *h, size_t nh, size_t up, size_t down, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_upfirdn_f32(const float *x, size_t nx, const float *h, size_t nh, size_t up, size_t down, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** `x` signal samples, `h` filter taps (in the unit of the filter), `up` and `down` the factors (at least 1), `out` the result space of at least `rm_conv_upfirdn_len` samples, `written` the count written. All pointers except `detail` are not null.
- **Result:** `int32_t` code, `0` on success. Writes the samples and the count `*written`.
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names `out` when it is too short, or `up`, `down`, `x` or `h` when a value is 0 or empty. A null required pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[2] = {1, 2};
const double h[2] = {1, 1};
double out[4];
size_t n = 0;
int32_t code = rm_conv_upfirdn(x, 2, h, 2, 2, 1, out, 4, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```
```text
code 0, 4 values: 1 1 2 2
```
- **Method:** Only the filter taps that meet a non-zero sample are summed, so no work is spent on the inserted zeros.

### `upfirdn_u`
- **In plain words:** Does the same as `upfirdn` and also gives the uncertainty of each output.

- **Call:**
  ```c
  int32_t rm_conv_upfirdn_u(const double *x, size_t nx, const double *h, size_t nh, size_t up, size_t down, const double *std_dev, size_t nstd_dev, double *out, size_t nout, double *out_std, size_t nout_std, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_upfirdn_u_f32(const float *x, size_t nx, const float *h, size_t nh, size_t up, size_t down, const float *std_dev, size_t nstd_dev, float *out, size_t nout, float *out_std, size_t nout_std, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** as `rm_conv_upfirdn`, plus `std_dev` (one value, or one per sample; finite and not negative) and `out_std` (as long as `out`). The filter is treated as exact.
- **Result:** `int32_t` code, `0` on success. `out_std` holds the standard uncertainties in the unit of `out`.
- **Errors:** as `rm_conv_upfirdn`; `RM_CONV_INVALID_INPUT` (1) names `std_dev` when its length is wrong or a value is negative or not finite.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[2] = {1, 2};
const double h[2] = {1, 1};
const double s[1] = {0.5};
double out[4], os[4];
size_t n = 0;
int32_t code = rm_conv_upfirdn_u(x, 2, h, 2, 2, 1, s, 1, out, 4, os, 4, &n, NULL);
printf("code %d, %zu values, first std %g\n", code, n, os[0]);
```
```text
code 0, 4 values, first std 0.5
```
- **Method:** The variance of each output is the sum of the squared taps times the variance of each sample.

### `kaiser_lowpass`
- **In plain words:** Designs the low-pass filter that `resample_poly_kaiser` uses.

- **Call:**
  ```c
  int32_t rm_conv_kaiser_lowpass(size_t up, size_t down, size_t half_width, double beta, double *h, size_t nh, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_kaiser_lowpass_f32(size_t up, size_t down, size_t half_width, float beta, float *h, size_t nh, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** `up`, `down` and `half_width` as for `rm_conv_kaiser_filter_len`; `beta` the window shape from 0 to 100 (larger is stronger stop-band rejection and a wider transition); `h` the space for the taps (at least `rm_conv_kaiser_filter_len` values).
- **Result:** `int32_t` code, `0` on success. The taps have gain `up`; `*written` is the tap count.
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names `beta` when it is outside 0 to 100, `h` when it is too short, or the factor that is 0. A null required pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
double h[17];
size_t n = 0;
int32_t code = rm_conv_kaiser_lowpass(2, 1, 4, 8.0, h, 17, &n, NULL);
printf("code %d, taps %zu, centre %g\n", code, n, h[8]);
```
```text
code 0, taps 17, centre 1
```
- **Method:** A windowed sinc with a Kaiser window; the caller gives `beta`, so no attenuation formula is used.

### `resample_poly`
- **In plain words:** Changes the sample rate by `up / down` with a filter of your own and keeps sample 0 at time 0.

- **Call:**
  ```c
  int32_t rm_conv_resample_poly(const double *x, size_t nx, size_t up, size_t down, const double *h, size_t nh, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_resample_poly_f32(const float *x, size_t nx, size_t up, size_t down, const float *h, size_t nh, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** `x` signal samples, `up` and `down` the factors, `h` the filter taps (odd length; its centre is the delay), `out` space for `rm_conv_resample_poly_len` samples.
- **Result:** `int32_t` code, `0` on success. Writes `ceil(nx * up / down)` samples; the first and last `ceil(delay / down)` samples depend on the edge of the signal.
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names `h` when its length is even, `out` when it is too short, or the factor that is 0. A null required pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[3] = {1, 2, 3};
const double h[1] = {1};
double out[6];
size_t n = 0;
int32_t code = rm_conv_resample_poly(x, 3, 2, 1, h, 1, out, 6, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```
```text
code 0, 6 values: 1 0 2 0 3 0
```
- **Method:** Polyphase form: each output sums only the taps that meet a real sample.

### `resample_poly_u`
- **In plain words:** Does the same as `resample_poly` and also gives the uncertainty of each output.

- **Call:**
  ```c
  int32_t rm_conv_resample_poly_u(const double *x, size_t nx, size_t up, size_t down, const double *h, size_t nh, const double *std_dev, size_t nstd_dev, double *out, size_t nout, double *out_std, size_t nout_std, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_resample_poly_u_f32(const float *x, size_t nx, size_t up, size_t down, const float *h, size_t nh, const float *std_dev, size_t nstd_dev, float *out, size_t nout, float *out_std, size_t nout_std, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** as `rm_conv_resample_poly`, plus `std_dev` (one value, or one per sample; finite and not negative) and `out_std`. The filter is treated as exact.
- **Result:** `int32_t` code, `0` on success. `out_std` holds standard uncertainties in the unit of `out`.
- **Errors:** as `rm_conv_resample_poly`; `RM_CONV_INVALID_INPUT` (1) names `std_dev` when its length is wrong or a value is negative or not finite.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[3] = {1, 2, 3};
const double h[1] = {1};
const double s[1] = {0.25};
double out[6], os[6];
size_t n = 0;
int32_t code = rm_conv_resample_poly_u(x, 3, 2, 1, h, 1, s, 1, out, 6, os, 6, &n, NULL);
printf("code %d, %zu values, first std %g\n", code, n, os[0]);
```
```text
code 0, 6 values, first std 0.25
```
- **Method:** The variance of each output is the sum of the squared taps times the variance of each sample.

### `resample_poly_kaiser`
- **In plain words:** Changes the sample rate by `up / down` with a Kaiser low-pass filter that the library designs. This is the plain call.

- **Call:**
  ```c
  int32_t rm_conv_resample_poly_kaiser(const double *x, size_t nx, size_t up, size_t down, size_t half_width, double beta, double *out, size_t nout, double *filter, size_t nfilter, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_resample_poly_kaiser_f32(const float *x, size_t nx, size_t up, size_t down, size_t half_width, float beta, float *out, size_t nout, float *filter, size_t nfilter, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** `x`, `up`, `down` as before; `half_width` and `beta` as for `rm_conv_kaiser_lowpass` (a half width of 10 and a `beta` of 8 are a usual start); `out` space for `rm_conv_resample_poly_len` samples; `filter` space for `rm_conv_kaiser_filter_len` taps.
- **Result:** `int32_t` code, `0` on success. The designed filter is left in `filter`.
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names `beta`, `filter`, `out` or the factor that is wrong. A null required pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[3] = {1, 2, 3};
double out[3], filter[3];
size_t n = 0;
int32_t code = rm_conv_resample_poly_kaiser(x, 3, 1, 1, 1, 0.0, out, 3, filter, 3, &n, NULL);
printf("code %d, %zu values, %zu filter taps\n", code, n, (size_t)3);
```
```text
code 0, 3 values, 3 filter taps
```
- **Method:** Designs with `rm_conv_kaiser_lowpass`, then runs `rm_conv_resample_poly`.

### `resample_fourier`
- **In plain words:** Resamples a periodic signal to a new length.

- **Call:**
  ```c
  int32_t rm_conv_resample_fourier(const double *x, size_t nx, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_resample_fourier_f32(const float *x, size_t nx, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** `x` signal samples (at least one), `out` the space; `nout` is the new sample count (at least one).
- **Result:** `int32_t` code, `0` on success. Writes `nout` samples; going up and back returns the input.
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names `x` or `out` when it is empty. A null required pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[2] = {1, 1};
double out[4];
size_t n = 0;
int32_t code = rm_conv_resample_fourier(x, 2, out, 4, &n, NULL);
size_t i;
printf("code %d, %zu values:", code, n);
for (i = 0; i < n; i++) printf(" %g", out[i]);
printf("\n");
```
```text
code 0, 4 values: 1 1 1 1
```
- **Method:** A direct sum over the kept frequency bins; the cost is `nx * nout`, for any length.

### `resample_fourier_u`
- **In plain words:** Does the same as `resample_fourier` and also gives the uncertainty of each output.

- **Call:**
  ```c
  int32_t rm_conv_resample_fourier_u(const double *x, size_t nx, const double *std_dev, size_t nstd_dev, double *out, size_t nout, double *out_std, size_t nout_std, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_resample_fourier_u_f32(const float *x, size_t nx, const float *std_dev, size_t nstd_dev, float *out, size_t nout, float *out_std, size_t nout_std, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** as `rm_conv_resample_fourier`, plus `std_dev` (one value, or one per sample; finite and not negative) and `out_std`.
- **Result:** `int32_t` code, `0` on success. `out_std` holds standard uncertainties in the unit of `out`.
- **Errors:** as `rm_conv_resample_fourier`; `RM_CONV_INVALID_INPUT` (1) names `std_dev` when its length is wrong or a value is negative or not finite.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[2] = {1, 1};
const double s[1] = {0.0};
double out[4], os[4];
size_t n = 0;
int32_t code = rm_conv_resample_fourier_u(x, 2, s, 1, out, 4, os, 4, &n, NULL);
printf("code %d, %zu values, first std %g\n", code, n, os[0]);
```
```text
code 0, 4 values, first std 0
```
- **Method:** First-order propagation through the same direct sum.

### `savgol_coeffs`
- **In plain words:** Gives the weights of a Savitzky-Golay window, for smoothing or for a derivative.

- **Call:**
  ```c
  int32_t rm_conv_savgol_coeffs(size_t window, size_t degree, size_t deriv, double delta, double *coeffs, size_t ncoeffs, double *work, size_t nwork, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_savgol_coeffs_f32(size_t window, size_t degree, size_t deriv, float delta, float *coeffs, size_t ncoeffs, double *work, size_t nwork, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** `window` (odd), `degree` (less than `window`), `deriv` (at most `degree`; 0 smooths), `delta` the sample spacing (finite, above 0; the derivative is divided by `delta` to the power `deriv`), `coeffs` space for `window` values, `work` space of `rm_conv_savgol_coeffs_work_len` `double` values (also for `f32`).
- **Result:** `int32_t` code, `0` on success. `coeffs[t]` weights the offset `t - window / 2`.
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names `window`, `degree`, `deriv`, `delta`, `coeffs` or `work` when the value is wrong or the space is short. A null required pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
double c[5], work[23];
size_t n = 0;
int32_t code = rm_conv_savgol_coeffs(5, 2, 0, 1.0, c, 5, work, 23, &n, NULL);
size_t i;
printf("code %d, %zu weights:", code, n);
for (i = 0; i < n; i++) printf(" %g", c[i]);
printf("\n");
```
```text
code 0, 5 weights: -0.0857143 0.342857 0.485714 0.342857 -0.0857143
```
- **Method:** Discrete orthogonal polynomials by a three-term recurrence; no matrix is solved.

### `savgol_filter`
- **In plain words:** Smooths a signal, or takes its derivative, and keeps the height and width of peaks.

- **Call:**
  ```c
  int32_t rm_conv_savgol_filter(const double *x, size_t nx, size_t window, size_t degree, size_t deriv, double delta, int32_t edge, double cval, double *out, size_t nout, double *work, size_t nwork, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_savgol_filter_f32(const float *x, size_t nx, size_t window, size_t degree, size_t deriv, float delta, int32_t edge, float cval, float *out, size_t nout, double *work, size_t nwork, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** `x` signal samples; `window`, `degree`, `deriv`, `delta` as for `rm_conv_savgol_coeffs`; `edge` what is read beyond the ends: 0 reflect, 1 nearest, 2 constant (uses `cval`), 3 periodic, 4 polynomial (the ends use the fitted polynomial; needs `nx` at least `window`); `out` space for `nx` samples; `work` space of `rm_conv_savgol_filter_work_len` `double` values.
- **Result:** `int32_t` code, `0` on success. Writes `nx` samples in the unit of `x` (per `delta` to the power `deriv` when `deriv` is above 0).
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names `edge` when it is not 0 to 4, `x` when polynomial edge needs more samples, or any other wrong argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[5] = {2, 2, 2, 2, 2};
double out[5], work[28];
size_t n = 0;
int32_t code = rm_conv_savgol_filter(x, 5, 5, 2, 0, 1.0, 1, 0.0, out, 5, work, 28, &n, NULL);
printf("code %d, %zu values, first %g\n", code, n, out[0]);
```
```text
code 0, 5 values, first 2
```
- **Method:** Each output is the weights times the window; the edge mode supplies the missing samples.

### `savgol_filter_u`
- **In plain words:** Does the same as `savgol_filter` and also gives the uncertainty of each output.

- **Call:**
  ```c
  int32_t rm_conv_savgol_filter_u(const double *x, size_t nx, size_t window, size_t degree, size_t deriv, double delta, int32_t edge, double cval, const double *std_dev, size_t nstd_dev, double *out, size_t nout, double *out_std, size_t nout_std, double *work, size_t nwork, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_savgol_filter_u_f32(const float *x, size_t nx, size_t window, size_t degree, size_t deriv, float delta, int32_t edge, float cval, const float *std_dev, size_t nstd_dev, float *out, size_t nout, float *out_std, size_t nout_std, double *work, size_t nwork, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** as `rm_conv_savgol_filter`, plus `std_dev` (one value, or one per sample; finite and not negative) and `out_std`. `cval` has no error.
- **Result:** `int32_t` code, `0` on success. `out_std` holds standard uncertainties in the unit of `out`.
- **Errors:** as `rm_conv_savgol_filter`; `RM_CONV_INVALID_INPUT` (1) names `std_dev` when its length is wrong or a value is negative or not finite.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[5] = {2, 2, 2, 2, 2};
const double s[1] = {0.0};
double out[5], os[5], work[28];
size_t n = 0;
int32_t code = rm_conv_savgol_filter_u(x, 5, 5, 2, 0, 1.0, 1, 0.0, s, 1, out, 5, os, 5, work, 28, &n, NULL);
printf("code %d, %zu values, first std %g\n", code, n, os[0]);
```
```text
code 0, 5 values, first std 0
```
- **Method:** A sample that an edge mode uses twice counts with the sum of its weights.

### `gaussian_kernel`
- **In plain words:** Gives the sampled Gaussian kernel or its first or second derivative.

- **Call:**
  ```c
  int32_t rm_conv_gaussian_kernel(double sigma, size_t order, double truncate, double *kernel, size_t nkernel, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_gaussian_kernel_f32(float sigma, size_t order, float truncate, float *kernel, size_t nkernel, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** `sigma` in samples, `order` 0, 1 or 2, `truncate` the radius in standard deviations, `kernel` space for `rm_conv_gaussian_kernel_len` taps.
- **Result:** `int32_t` code, `0` on success. Order 0 taps add up to 1.
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names `order` when it is above 2, `kernel` when it is too short, or `sigma` or `truncate` when it is not above 0. A null `kernel` gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
double k[9];
size_t n = 0;
int32_t code = rm_conv_gaussian_kernel(1.0, 0, 4.0, k, 9, &n, NULL);
printf("code %d, %zu taps, centre %.4f\n", code, n, k[4]);
```
```text
code 0, 9 taps, centre 0.3989
```
- **Method:** Samples the Gaussian and divides by its sum; orders 1 and 2 are sampled, not corrected.

### `gaussian_filter_1d`
- **In plain words:** Blurs a signal with a Gaussian, or takes its smoothed derivative.

- **Call:**
  ```c
  int32_t rm_conv_gaussian_filter_1d(const double *x, size_t nx, double sigma, size_t order, double truncate, int32_t edge, double cval, double *kernel, size_t nkernel, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_gaussian_filter_1d_f32(const float *x, size_t nx, float sigma, size_t order, float truncate, int32_t edge, float cval, float *kernel, size_t nkernel, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** `x` signal samples; `sigma`, `order`, `truncate` as for `rm_conv_gaussian_kernel`; `edge` 0 reflect, 1 nearest, 2 constant (uses `cval`), 3 periodic (4 is not valid here); `kernel` space for the taps; `out` space for `nx` samples.
- **Result:** `int32_t` code, `0` on success. Writes `nx` samples in the unit of `x`.
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names `edge` when it is not 0 to 3, or any other wrong argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[5] = {3, 3, 3, 3, 3};
double k[9], out[5];
size_t n = 0;
int32_t code = rm_conv_gaussian_filter_1d(x, 5, 1.0, 0, 4.0, 1, 0.0, k, 9, out, 5, &n, NULL);
printf("code %d, %zu values, first %.4f\n", code, n, out[0]);
```
```text
code 0, 5 values, first 3.0000
```
- **Method:** The output is the sum of the taps times the samples, with the edge mode supplying the missing ones.

### `gaussian_filter_1d_u`
- **In plain words:** Does the same as `gaussian_filter_1d` and also gives the uncertainty of each output.

- **Call:**
  ```c
  int32_t rm_conv_gaussian_filter_1d_u(const double *x, size_t nx, double sigma, size_t order, double truncate, int32_t edge, double cval, const double *std_dev, size_t nstd_dev, double *kernel, size_t nkernel, double *out, size_t nout, double *out_std, size_t nout_std, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_gaussian_filter_1d_u_f32(const float *x, size_t nx, float sigma, size_t order, float truncate, int32_t edge, float cval, const float *std_dev, size_t nstd_dev, float *kernel, size_t nkernel, float *out, size_t nout, float *out_std, size_t nout_std, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** as `rm_conv_gaussian_filter_1d`, plus `std_dev` (one value, or one per sample; finite and not negative) and `out_std`.
- **Result:** `int32_t` code, `0` on success. `out_std` holds standard uncertainties in the unit of `out`.
- **Errors:** as `rm_conv_gaussian_filter_1d`; `RM_CONV_INVALID_INPUT` (1) names `std_dev` when its length is wrong or a value is negative or not finite.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[5] = {3, 3, 3, 3, 3};
const double s[1] = {0.0};
double k[9], out[5], os[5];
size_t n = 0;
int32_t code = rm_conv_gaussian_filter_1d_u(x, 5, 1.0, 0, 4.0, 1, 0.0, s, 1, k, 9, out, 5, os, 5, &n, NULL);
printf("code %d, %zu values, first std %g\n", code, n, os[0]);
```
```text
code 0, 5 values, first std 0
```
- **Method:** The variance of each output is the sum of the squared effective weights times the variance of each sample.

### `gaussian_filter_2d`
- **In plain words:** Blurs an image with a Gaussian, or takes a smoothed derivative along one axis.

- **Call:**
  ```c
  int32_t rm_conv_gaussian_filter_2d(const double *x, size_t nx, const size_t *shape, const double *sigma, const size_t *order, double truncate, int32_t edge, double cval, double *kernel, size_t nkernel, double *work, size_t nwork, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_gaussian_filter_2d_f32(const float *x, size_t nx, const size_t *shape, const float *sigma, const size_t *order, float truncate, int32_t edge, float cval, float *kernel, size_t nkernel, float *work, size_t nwork, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** `x` row-major samples; `shape` points to two `size_t` values (rows, columns), and `nx` must be their product; `sigma` two values and `order` two values (rows first); `truncate`, `edge`, `cval` as for the 1-D filter; `kernel` space for the longest kernel; `work` and `out` space for `nx` samples each.
- **Result:** `int32_t` code, `0` on success. Writes `nx` samples. With `edge` 2 the `cval` applies in each pass, so use 0 when the result must equal the direct sum.
- **Errors:** `RM_CONV_INVALID_INPUT` (1) names `shape` when it does not match `nx`, or any other wrong argument. A null required pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[4] = {5, 5, 5, 5};
const size_t shape[2] = {2, 2};
const double sigma[2] = {1.0, 1.0};
const size_t order[2] = {0, 0};
double k[9], work[4], out[4];
size_t n = 0;
int32_t code = rm_conv_gaussian_filter_2d(x, 4, shape, sigma, order, 4.0, 1, 0.0, k, 9, work, 4, out, 4, &n, NULL);
printf("code %d, %zu values, first %.4f\n", code, n, out[0]);
```
```text
code 0, 4 values, first 5.0000
```
- **Method:** One 1-D pass along each axis, last axis first.

### `gaussian_filter_3d`
- **In plain words:** Blurs a volume with a Gaussian, or takes a smoothed derivative along one axis.

- **Call:**
  ```c
  int32_t rm_conv_gaussian_filter_3d(const double *x, size_t nx, const size_t *shape, const double *sigma, const size_t *order, double truncate, int32_t edge, double cval, double *kernel, size_t nkernel, double *work, size_t nwork, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  int32_t rm_conv_gaussian_filter_3d_f32(const float *x, size_t nx, const size_t *shape, const float *sigma, const size_t *order, float truncate, int32_t edge, float cval, float *kernel, size_t nkernel, float *work, size_t nwork, float *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** as `rm_conv_gaussian_filter_2d`, with three values in `shape`, `sigma` and `order`.
- **Result:** `int32_t` code, `0` on success. Writes `nx` samples.
- **Errors:** as `rm_conv_gaussian_filter_2d`.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[8] = {1, 1, 1, 1, 1, 1, 1, 1};
const size_t shape[3] = {2, 2, 2};
const double sigma[3] = {1.0, 1.0, 1.0};
const size_t order[3] = {0, 0, 0};
double k[9], work[8], out[8];
size_t n = 0;
int32_t code = rm_conv_gaussian_filter_3d(x, 8, shape, sigma, order, 4.0, 1, 0.0, k, 9, work, 8, out, 8, &n, NULL);
printf("code %d, %zu values, first %.4f\n", code, n, out[0]);
```
```text
code 0, 8 values, first 1.0000
```
- **Method:** One 1-D pass along each axis, last axis first.

## Errors

Every function returns an `int32_t` code. `0` is success.

- The low byte is the kind. Read it with `rm_conv_error_kind(code)`.
- `rm_conv_error_kind_name(code)` gives a static name.
- The higher part is `position + 1`, where `position` is the zero-based index of the faulty argument. So the position is `code / 256 - 1`. A code below 256 names no argument.

| Kind | Name | Meaning |
|---|---|---|
| 0 | `RM_CONV_OK` | Success. |
| 1 | `RM_CONV_INVALID_INPUT` | An argument is not valid. |
| 2 | `RM_CONV_NO_VALUE` | A length is too large to calculate. |
| 3 | `RM_CONV_NULL_POINTER` | A required pointer is null. |
| 4 | `RM_CONV_PANIC` | An internal panic was caught. |
| 5 | `RM_CONV_UNKNOWN_ERROR` | An error of an unknown kind. |

The last argument of each function is `RmConvErrorDetail *detail`. It is storage that you own, or null. A null `detail` still returns the full code. The struct holds:

- `code`: the same code.
- `set`: a bit set that tells which of the next five fields are set (`RM_CONV_DETAIL_EXPECTED`, `RM_CONV_DETAIL_FOUND`, `RM_CONV_DETAIL_INDEX`, `RM_CONV_DETAIL_EXPECTED_VALUE`, `RM_CONV_DETAIL_FOUND_VALUE`).
- `expected`, `found`, `index`: unsigned 64-bit numbers.
- `expected_value`, `found_value`: `double` numbers.
- `field`: the name of the argument (32 bytes).
- `reason`: a sentence (128 bytes).

Error texts cross only through `detail`.

## Number types

- `double` and `RmConvComplex` (two `double` fields, `re` and `im`) are the `f64` types.
- `float` and `RmConvComplex_f32` are the `f32` types, in functions with the suffix `_f32`.
- A length or an index is a `size_t`. A mode, a method, a flag and a code is an `int32_t`.
- The library stores no state. Calls with separate buffers and separate `detail` storage may run at the same time on different threads. Do not share one output, scratch, history or `detail` between calls.

## Accuracy

The tests compare each function with a reference calculation that uses 50 digits. The table gives the largest error found in the tests, in units of `eps` times the size of the sum (`eps` is the rounding size of the number type). The C functions give the same bits as the Rust functions, and the tests check this.

| Function | Largest error, `double` | Largest error, `float` |
| --- | --- | --- |
| `convolve` | 3.01 | 4.05 |
| `correlate` | 1.01 | 1.20 |
| `fftconvolve` | 0.611 | 0.620 |
| `fftcorrelate` | 0.239 | 0.209 |
| `circular_convolve` | 0.942 | 0.648 |
| `circular_correlate` | 0.721 | 0.783 |
| `oaconvolve` | 0.212 | 0.238 |
| `oacorrelate` | 0.239 | 0.217 |
| `overlap_save` | 0.195 | 0.348 |
| `convolve_auto` | 3.01 | 4.05 |
| `correlate_auto` | 1.01 | 1.20 |
| `wiener_deconvolve` | 0.111 | 0.196 |

The length and cost functions give exact whole numbers. The numbers are test results, not a speed measurement.

## Prebuilt archives

Prebuilt archives are on the release page: `https://github.com/ricemath/ricemath-conv/releases`.
Use the normal archive unless you know your processor level. It runs on every processor of its target.
On Windows the name ends in `.zip`; on other systems it ends in `.tar.gz`.

| Archive name | Target | Processor level | Use |
| --- | --- | --- | --- |
| `ricemath-conv-capi-<version>-x86_64-unknown-linux-gnu` | Linux, x86-64 | baseline | Normal, recommended |
| `ricemath-conv-capi-<version>-aarch64-unknown-linux-gnu` | Linux, ARM64 | baseline | Normal, recommended |
| `ricemath-conv-capi-<version>-x86_64-apple-darwin` | macOS, Intel | baseline | Normal, recommended |
| `ricemath-conv-capi-<version>-aarch64-apple-darwin` | macOS, Apple silicon | baseline | Normal, recommended |
| `ricemath-conv-capi-<version>-x86_64-pc-windows-msvc` | Windows, x86-64 | baseline | Normal, recommended |
| `ricemath-conv-capi-<version>-aarch64-pc-windows-msvc` | Windows, ARM64 | baseline | Normal, recommended |
| `ricemath-conv-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | Linux, x86-64 | x86-64-v3 | Only for a processor with this level |
| `ricemath-conv-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | Linux, x86-64 | x86-64-v4 | Only for a processor with this level |
| `ricemath-conv-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | Windows, x86-64 | x86-64-v3 | Only for a processor with this level |
| `ricemath-conv-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | Windows, x86-64 | x86-64-v4 | Only for a processor with this level |

The level builds use `-C target-cpu=<level> -C target-feature=-fma`, so no fused multiply-add changes a result bit.
The results are equal to those of the normal archive. The release checks this: it replays the results of the normal build on the level library.
If the build machine has no x86-64-v4 processor, the archive is built and not run. The release text then has a line `<target> <level>: built and not run`.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`.
The list at the end of the output marks each level as `(supported, searched)`.
A program stops on a processor below the level of its archive. When you are not sure, use the normal archive.

Each archive holds `include/ricemath_conv.h`, the shared and static libraries in `lib/`, and the licence files.

Each release also has a `SHA256SUMS.txt` file.
Download it with the archives.
Then run `sha256sum -c SHA256SUMS.txt`.

## Release notes

The C library has no registry release. It is built from a checkout. The library version (`rm_conv_version`) is `0.1.2`. The change log has no entry that is only about C. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-conv/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on [the issues page](https://github.com/ricemath/ricemath-conv/issues).



## Measured samples, volume data and exact integers

Standard uncertainties have the same unit as their sample. Use one value for all samples or one per sample. Each must be finite and nonnegative. The errors of different samples are independent. Convolution includes both input uncertainties and their product term. Recovery holds the kernel fixed. L-curve recovery also holds the selected strength fixed. GCV uses the first derivative. These real-sample APIs return standard uncertainties; they do not accept complex samples.

### `convolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_convolve_u` (and `_f32` for real single precision).

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_convolve_u(const double *x, size_t nx, const double *k, size_t nk, const double *std_dev, size_t nstd_dev, const double *std_dev_k, size_t nstd_dev_k, int32_t mode, double *out_std, size_t nout_std, double *work, size_t nwork, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
```


### `correlate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_correlate_u` (and `_f32` for real single precision).

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_correlate_u(const double *x, size_t nx, const double *k, size_t nk, const double *std_dev, size_t nstd_dev, const double *std_dev_k, size_t nstd_dev_k, int32_t mode, double *out_std, size_t nout_std, double *work, size_t nwork, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
```


### `fftconvolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_fftconvolve_u` (and `_f32` for real single precision).

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_fftconvolve_u(const double *x, size_t nx, const double *k, size_t nk, const double *std_dev, size_t nstd_dev, const double *std_dev_k, size_t nstd_dev_k, int32_t mode, double *out_std, size_t nout_std, double *work, size_t nwork, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
```


### `fftcorrelate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_fftcorrelate_u` (and `_f32` for real single precision).

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_fftcorrelate_u(const double *x, size_t nx, const double *k, size_t nk, const double *std_dev, size_t nstd_dev, const double *std_dev_k, size_t nstd_dev_k, int32_t mode, double *out_std, size_t nout_std, double *work, size_t nwork, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
```


### `oaconvolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_oaconvolve_u` (and `_f32` for real single precision).

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_oaconvolve_u(const double *x, size_t nx, const double *k, size_t nk, const double *std_dev, size_t nstd_dev, const double *std_dev_k, size_t nstd_dev_k, int32_t mode, double *out_std, size_t nout_std, double *work, size_t nwork, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
```


### `oacorrelate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_oacorrelate_u` (and `_f32` for real single precision).

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_oacorrelate_u(const double *x, size_t nx, const double *k, size_t nk, const double *std_dev, size_t nstd_dev, const double *std_dev_k, size_t nstd_dev_k, int32_t mode, double *out_std, size_t nout_std, double *work, size_t nwork, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
```


### `circular_convolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_circular_convolve_u` (and `_f32` for real single precision).

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_circular_convolve_u(const double *x, size_t nx, const double *k, size_t nk, const double *std_dev, size_t nstd_dev, const double *std_dev_k, size_t nstd_dev_k, double *out_std, size_t nout_std, double *work, size_t nwork, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
```


### `circular_correlate_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_circular_correlate_u` (and `_f32` for real single precision).

**Inputs:** `x` has unit U and `k` has unit V. Supply output buffers for the chosen mode. For uncertainty calls, `std_dev` and `std_dev_k` contain standard uncertainties in U and V; `out_std` has output unit U times V. Use `u_work_len` for real work space and the method scratch helper for complex scratch.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_circular_correlate_u(const double *x, size_t nx, const double *k, size_t nk, const double *std_dev, size_t nstd_dev, const double *std_dev_k, size_t nstd_dev_k, double *out_std, size_t nout_std, double *work, size_t nwork, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
```


### `u_work_len`

**In plain words:** Gives the size of the work space that the `_u` functions need.

**Call:** `rm_conv_u_work_len` (and `_f32` for real single precision).

**Inputs:** `nx` and `nk` count samples; `mode` selects full, same or valid. The result counts real workspace elements.

**Result:** The required element count, with no physical unit.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_u_work_len(size_t nx, size_t nk, int32_t mode, size_t *written, RmConvErrorDetail *detail);
```


### `wiener_deconvolve_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_wiener_deconvolve_u` (and `_f32` for real single precision).

**Inputs:** `y` holds observations in unit U; `k` holds dimensionless weights. The observation count must be a nonzero power of two. Use the Wiener scratch length helper. `work` holds at least four times the observation count for uncertainty calls.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_wiener_deconvolve_u(const double *y, size_t ny, const double *k, size_t nk, double snr, const double *std_dev, size_t nstd_dev, double *out_std, size_t nout_std, double *work, size_t nwork, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
```


### `wiener_deconvolve_nsr_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_wiener_deconvolve_nsr_u` (and `_f32` for real single precision).

**Inputs:** `y` holds observations in unit U; `k` holds dimensionless weights. The observation count must be a nonzero power of two. Use the Wiener scratch length helper. `work` holds at least four times the observation count for uncertainty calls.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_wiener_deconvolve_nsr_u(const double *y, size_t ny, const double *k, size_t nk, const double *nsr, size_t nnsr, const double *std_dev, size_t nstd_dev, double *out_std, size_t nout_std, double *work, size_t nwork, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
```


### `tikhonov_gcv_u`

**In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

**Call:** `rm_conv_tikhonov_gcv_u` (and `_f32` for real single precision).

**Inputs:** `y` holds observations in unit U; `k` holds dimensionless weights. The observation count must be a nonzero power of two. Use the Wiener scratch length helper. `work` holds at least four times the observation count for uncertainty calls.

**Result:** The dimensionless GCV score and its standard uncertainty, in `score` and `score_std`.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_tikhonov_gcv_u(const double *y, size_t ny, const double *k, size_t nk, double lambda, const double *std_dev, size_t nstd_dev, double *work, size_t nwork, RmConvComplex *scratch, size_t nscratch, double *score, double *score_std, RmConvErrorDetail *detail);
```


### `convolve_exact`

**In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

**Call:** `rm_conv_convolve_exact` (and `_f32` for real single precision).

**Inputs:** Inputs are signed 64-bit integers. The output has `nx + nk - 1` entries. The helper counts 64-bit workspace words, including space for aligned result staging; this count can exceed the Rust helper count.

**Result:** The written count. Each signed 128-bit result is `out_hi * 2^64 + out_lo`, with a signed high limb and unsigned low limb. No float conversion occurs.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_convolve_exact(const int64_t *x, size_t nx, const int64_t *k, size_t nk, uint64_t *scratch, size_t nscratch, uint64_t *out_lo, int64_t *out_hi, size_t nout, size_t *written, RmConvErrorDetail *detail);
```


### `exact_scratch_len`

**In plain words:** Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.

**Call:** `rm_conv_exact_scratch_len` (and `_f32` for real single precision).

**Inputs:** Inputs are signed 64-bit integers. The output has `nx + nk - 1` entries. The helper counts 64-bit workspace words, including space for aligned result staging; this count can exceed the Rust helper count.

**Result:** The required element count, with no physical unit.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_exact_scratch_len(size_t nx, size_t nk, size_t *out, RmConvErrorDetail *detail);
```


### `circular_convolve_3d`

**In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

**Call:** `rm_conv_circular_convolve_3d` (and `_f32` for real single precision).

**Inputs:** `shape` and `k_shape` have three positive dimensions in row-major order. Signal and kernel lengths must equal the products of their dimensions. Modes apply separately on each axis.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_circular_convolve_3d(const double *x, size_t nx, const size_t *shape, const double *k, size_t nk, const size_t *k_shape, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
```


### `convolve_3d`

**In plain words:** Filters a block of values in three directions. Use it for a volume of measurements.

**Call:** `rm_conv_convolve_3d` (and `_f32` for real single precision).

**Inputs:** `shape` and `k_shape` have three positive dimensions in row-major order. Signal and kernel lengths must equal the products of their dimensions. Modes apply separately on each axis.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_convolve_3d(const double *x, size_t nx, const size_t *shape, const double *k, size_t nk, const size_t *k_shape, int32_t mode, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
```


### `convolve_3d_u`

**In plain words:** Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when each sample has a known uncertainty.

**Call:** `rm_conv_convolve_3d_u` (and `_f32` for real single precision).

**Inputs:** `shape` and `k_shape` have three positive dimensions in row-major order. Signal and kernel lengths must equal the products of their dimensions. Modes apply separately on each axis.

**Result:** The written sample count; values and standard uncertainties use the output buffers.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_convolve_3d_u(const double *x, size_t nx, const size_t *shape, const double *k, size_t nk, const size_t *k_shape, const double *std_dev, size_t nstd_dev, const double *std_dev_k, size_t nstd_dev_k, int32_t mode, double *out_std, size_t nout_std, double *work, size_t nwork, double *out, size_t nout, size_t *written, RmConvErrorDetail *detail);
```


### `output_len_3d`

**In plain words:** Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.

**Call:** `rm_conv_output_len_3d` (and `_f32` for real single precision).

**Inputs:** `shape` and `k_shape` have three positive dimensions in row-major order. Signal and kernel lengths must equal the products of their dimensions. Modes apply separately on each axis.

**Result:** The required element count, with no physical unit.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_output_len_3d(const size_t *shape, const size_t *k_shape, int32_t mode, size_t *out, RmConvErrorDetail *detail);
```


### `u3_work_len`

**In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

**Call:** `rm_conv_u3_work_len` (and `_f32` for real single precision).

**Inputs:** `shape` and `k_shape` have three positive dimensions in row-major order. Signal and kernel lengths must equal the products of their dimensions. Modes apply separately on each axis.

**Result:** The required element count, with no physical unit.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_u3_work_len(const size_t *shape, const size_t *k_shape, int32_t mode, size_t *out, RmConvErrorDetail *detail);
```


### `tikhonov_lcurve`

**In plain words:** Estimates a record before a known filter blurred it, and picks the smoothing strength itself. Use it when you have no good value for the strength.

**Call:** `rm_conv_tikhonov_lcurve` (and `_f32` for real single precision).

**Inputs:** `y` holds observations in unit U; `k` holds dimensionless weights. The observation count must be a nonzero power of two. Use the Wiener scratch length helper. `work` holds at least four times the observation count for uncertainty calls.

**Result:** The selected strength in `lambda`; the recovered values and optional standard uncertainties use the supplied buffers, in U.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_tikhonov_lcurve(const double *y, size_t ny, const double *k, size_t nk, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, double *lambda, RmConvErrorDetail *detail);
```


### `tikhonov_lcurve_u`

**In plain words:** Does the same as `tikhonov_lcurve` and also tells you how uncertain each estimated sample is. Use it when each observation has a known uncertainty.

**Call:** `rm_conv_tikhonov_lcurve_u` (and `_f32` for real single precision).

**Inputs:** `y` holds observations in unit U; `k` holds dimensionless weights. The observation count must be a nonzero power of two. Use the Wiener scratch length helper. `work` holds at least four times the observation count for uncertainty calls.

**Result:** The selected strength in `lambda`; the recovered values and optional standard uncertainties use the supplied buffers, in U.

**Errors:** Invalid lengths or values name the input. Invalid sample uncertainties name `std_dev` or `std_dev_k`. A length overflow gives no value.

**Example:** The measured-sample example below prints a value and its standard uncertainty. The executable tests also cover volume modes and wide integer results.

**Method:** Calls the Rust function through the C boundary. The value part of an uncertainty call has the same bits as the corresponding call without uncertainties.

```c
int32_t rm_conv_tikhonov_lcurve_u(const double *y, size_t ny, const double *k, size_t nk, const double *std_dev, size_t nstd_dev, double *out_std, size_t nout_std, double *work, size_t nwork, RmConvComplex *scratch, size_t nscratch, double *out, size_t nout, double *lambda, RmConvErrorDetail *detail);
```


### Measured-sample example

```c
double x[] = {2.0}, k[] = {3.0}, sx[] = {0.5}, sk[] = {0.0};
double out[1], uncertainty[1], work[5];
size_t written = 0;
int32_t code = rm_conv_convolve_u(x, 1, k, 1, sx, 1, sk, 1, 0,
    uncertainty, 1, work, 5, out, 1, &written, NULL);
if (code != 0) { return 1; }
printf("%.1f +/- %.1f\n", out[0], uncertainty[0]);
```

```text
6.0 +/- 1.5
```

## Baseline and peaks

These functions work on one curve with `x` and `y` samples. The plain call comes first; options are in the arguments after it. A choice of baseline changes the peak area. Every function has a `float` twin with the suffix `_f32`.

### `baseline_two_ranges`
- **In plain words:** Draws the best straight line through two stretches of the curve that hold no peak, and subtracts it.

- **Call:**
  ```c
  int32_t rm_conv_baseline_two_ranges(const double *x, size_t nx, const double *y, size_t ny, const double *left, const double *right, double *baseline, size_t nbaseline, double *corrected, size_t ncorrected, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** `x` and `y` samples of the same length; `left` and `right` each hold `low` and `high` of a range in the unit of `x`, ends included. At least two points with two different `x` must lie inside the ranges.
- **Result:** `int32_t` code, `0` on success. `baseline` and `corrected` (`y` minus `baseline`) hold `nx` values in the unit of `y`; `written` is `nx`.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) names the wrong argument; a null pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[6] = {0, 1, 2, 3, 4, 5};
const double y[6] = {1, 2, 3, 9, 5, 6};
const double left[2] = {0, 2}, right[2] = {4, 5};
double base[6], corr[6];
size_t n = 0;
int32_t code = rm_conv_baseline_two_ranges(x, 6, y, 6, left, right, base, 6, corr, 6, &n, NULL);
printf("code %d, %zu samples, corrected %g %g\n", code, n, corr[3], corr[0]);
```
```text
code 0, 6 samples, corrected 5 0
```
- **Method:** Least-squares line through the points inside the two ranges.

### `find_peaks`
- **In plain words:** Finds the peaks of a curve and measures position, height, prominence, bases and width.

- **Call:**
  ```c
  int32_t rm_conv_find_peaks(const double *x, size_t nx, const double *y, size_t ny, const double *limits, RmConvPeak *peaks, size_t npeaks, size_t *work, size_t nwork, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** `limits` holds five values: `min_height`, `min_prominence`, `min_distance`, `min_width` and `width_fraction` (0 to 1, `0.5` is the half height); a value that is not finite means no limit. `peaks` has room for at most 512 peaks. `work` needs `rm_conv_find_peaks_work_len` values.
- **Result:** `int32_t` code, `0` on success. `written` is the peak count; each `RmConvPeak` holds `index`, `position`, `height`, `fit_height`, `prominence`, `left_base`, `right_base`, `width`, `left_x` and `right_x`.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) names `width_fraction` when it is not in (0, 1], or another wrong argument.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[9] = {0, 1, 2, 3, 4, 5, 6, 7, 8};
const double y[9] = {0, 1, 2, 3, 4, 3, 2, 1, 0};
const double limits[5] = {0, 0, 0, 0, 0.5};
RmConvPeak peaks[4];
size_t work[128], n = 0;
int32_t code = rm_conv_find_peaks(x, 9, y, 9, limits, peaks, 4, work, 128, &n, NULL);
printf("code %d, %zu peak, index %zu, height %g, width %g\n", code, n, peaks[0].index, peaks[0].height, peaks[0].width);
```
```text
code 0, 1 peak, index 4, height 4, width 4
```
- **Method:** Parabola through three samples for the position; width by linear interpolation at the chosen fraction of the prominence.

### `peak_area`
- **In plain words:** Gives the area under the curve between two axis values.

- **Call:**
  ```c
  int32_t rm_conv_peak_area(const double *x, size_t nx, const double *y, size_t ny, double lo, double hi, double *value, RmConvErrorDetail *detail);
  ```
- **Inputs:** `x` and `y` samples; `lo` and `hi` the limits in the unit of `x`.
- **Result:** `int32_t` code, `0` on success. `value` is the area in the unit of `x` times the unit of `y`.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) names the wrong argument.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[9] = {0, 1, 2, 3, 4, 5, 6, 7, 8};
const double y[9] = {0, 1, 2, 3, 4, 3, 2, 1, 0};
double area = 0;
int32_t code = rm_conv_peak_area(x, 9, y, 9, 0.0, 8.0, &area, NULL);
printf("code %d, area %g\n", code, area);
```
```text
code 0, area 16
```
- **Method:** Trapezoid rule on the piecewise-linear curve, cut at `lo` and `hi`.

### `baseline_asls_work_len`
- **In plain words:** Tells you how many `f64` work values `baseline_asls` needs.

- **Call:**
  ```c
  int32_t rm_conv_baseline_asls_work_len(size_t n, size_t *out, RmConvErrorDetail *detail);
  ```
- **Inputs:** `n` is the number of samples.
- **Result:** `int32_t` code, `0` on success. `out` is the number of `double` values for `work`.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) when `n` is less than 3; a null pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t len = 0;
int32_t code = rm_conv_baseline_asls_work_len(100, &len, NULL);
printf("code %d, work length %zu\n", code, len);
```
```text
code 0, work length 600
```
- **Method:** Six values for each sample.

### `baseline_polynomial`
- **In plain words:** Fits a low-degree polynomial under the curve, ignoring points that stick up into peaks, and subtracts it.

- **Call:**
  ```c
  int32_t rm_conv_baseline_polynomial(const double *x, size_t nx, const double *y, size_t ny, size_t degree, size_t clips, double *baseline, size_t nbaseline, double *corrected, size_t ncorrected, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** `x` and `y` samples of the same length; `degree` is 0 to 8; `clips` is the number of clipping rounds. Without clipping, use `0`.
- **Result:** `int32_t` code, `0` on success. `baseline` and `corrected` (`y` minus `baseline`) hold `nx` values in the unit of `y`; `written` is `nx`.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) names the wrong argument; a null pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[6] = {0, 1, 2, 3, 4, 5};
const double y[6] = {1, 3, 5, 7, 9, 11};
double base[6], corr[6];
size_t n = 0;
int32_t code = rm_conv_baseline_polynomial(x, 6, y, 6, 1, 0, base, 6, corr, 6, &n, NULL);
printf("code %d, %zu samples, base %.3f %.3f, corrected %.3f\n", code, n, base[0], base[5], corr[3]);
```
```text
code 0, 6 samples, base 1.000 11.000, corrected 0.000
```
- **Method:** Least-squares polynomial; each clipping round limits the curve to the fit and fits again.

### `baseline_asls`
- **In plain words:** Finds a smooth baseline that stays under the peaks, and subtracts it.

- **Call:**
  ```c
  int32_t rm_conv_baseline_asls(const double *y, size_t ny, double lambda, double p, size_t max_iter, double tol, double *baseline, size_t nbaseline, double *corrected, size_t ncorrected, double *work, size_t nwork, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** `y` samples; `lambda` the smoothness (more is smoother); `p` the weight of points above the baseline, in (0, 1); `max_iter` the most rounds; `tol` the stop limit. `work` needs `rm_conv_baseline_asls_work_len` values.
- **Result:** `int32_t` code, `0` on success. `baseline` and `corrected` hold `ny` values in the unit of `y`; `written` is the number of solves.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) names the wrong argument; `RM_CONV_NO_VALUE` (2) when it does not converge.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
double y[9] = {1, 1, 1, 1, 6, 1, 1, 1, 1};
double base[9], corr[9], work[54];
size_t n = 0;
int32_t code = rm_conv_baseline_asls(y, 9, 100.0, 0.01, 50, 1e-6, base, 9, corr, 9, work, 54, &n, NULL);
printf("code %d, peak above baseline: %s\n", code, corr[4] > 3.0 ? "yes" : "no");
```
```text
code 0, peak above baseline: yes
```
- **Method:** Asymmetric least squares with a banded solve.

### `baseline_blank`
- **In plain words:** Subtracts a curve measured without the sample, times a scale factor.

- **Call:**
  ```c
  int32_t rm_conv_baseline_blank(const double *y, size_t ny, const double *blank, size_t nblank, double scale, double *baseline, size_t nbaseline, double *corrected, size_t ncorrected, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** `y` and `blank` samples of the same length; `scale` multiplies the blank.
- **Result:** `int32_t` code, `0` on success. `baseline` is `scale` times `blank`; `corrected` is `y` minus `baseline`; `written` is `ny`.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) names the wrong argument; a null pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double y[4] = {3, 4, 5, 6};
const double blank[4] = {1, 1, 2, 2};
double base[4], corr[4];
size_t n = 0;
int32_t code = rm_conv_baseline_blank(y, 4, blank, 4, 2.0, base, 4, corr, 4, &n, NULL);
printf("code %d, corrected %g %g %g %g\n", code, corr[0], corr[1], corr[2], corr[3]);
```
```text
code 0, corrected 1 2 1 2
```
- **Method:** Baseline is `scale` times the blank.

### `baseline_blank_u`
- **In plain words:** Does the same as `baseline_blank` and also gives the uncertainty of each corrected value.

- **Call:**
  ```c
  int32_t rm_conv_baseline_blank_u(const double *y, size_t ny, const double *blank, size_t nblank, double scale, const double *std_y, size_t nstd_y, const double *std_blank, size_t nstd_blank, double *baseline, size_t nbaseline, double *corrected, size_t ncorrected, double *out_std, size_t nout_std, size_t *written, RmConvErrorDetail *detail);
  ```
- **Inputs:** As `baseline_blank`, with `std_y` and `std_blank`, the standard uncertainties of `y` and `blank`, each of the same length.
- **Result:** `int32_t` code, `0` on success. As `baseline_blank`; `out_std` holds the standard uncertainty of each `corrected` value.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) names the wrong argument; a null pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double y[2] = {3, 4}, blank[2] = {1, 1}, sy[2] = {0.3, 0.3}, sb[2] = {0.1, 0.1};
double base[2], corr[2], sd[2];
size_t n = 0;
int32_t code = rm_conv_baseline_blank_u(y, 2, blank, 2, 2.0, sy, 2, sb, 2, base, 2, corr, 2, sd, 2, &n, NULL);
printf("code %d, corrected %g, std %.4f\n", code, corr[0], sd[0]);
```
```text
code 0, corrected 1, std 0.3606
```
- **Method:** Independent uncertainties add in quadrature: `sqrt(std_y^2 + (scale * std_blank)^2)`.

### `find_peaks_work_len`
- **In plain words:** Tells you how many `usize` work values `find_peaks` needs.

- **Call:**
  ```c
  int32_t rm_conv_find_peaks_work_len(size_t n, size_t *out, RmConvErrorDetail *detail);
  ```
- **Inputs:** `n` is the number of samples.
- **Result:** `int32_t` code, `0` on success. `out` is the number of `size_t` values for `work`.
- **It fails when:** A null pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
size_t len = 0;
int32_t code = rm_conv_find_peaks_work_len(100, &len, NULL);
printf("code %d, work length %zu\n", code, len);
```
```text
code 0, work length 200
```
- **Method:** Linear in the number of samples.

### `peak_area_baseline`
- **In plain words:** Gives the area of a peak above the straight line between its two limits.

- **Call:**
  ```c
  int32_t rm_conv_peak_area_baseline(const double *x, size_t nx, const double *y, size_t ny, double lo, double hi, double *value, RmConvErrorDetail *detail);
  ```
- **Inputs:** `x` and `y` samples; `lo` and `hi` the limits in the unit of `x`.
- **Result:** `int32_t` code, `0` on success. `value` is the area in the unit of `x` times the unit of `y`.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) names the wrong argument.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[9] = {0, 1, 2, 3, 4, 5, 6, 7, 8};
const double y[9] = {1, 2, 3, 4, 5, 4, 3, 2, 1};
double area = 0;
int32_t code = rm_conv_peak_area_baseline(x, 9, y, 9, 0.0, 8.0, &area, NULL);
printf("code %d, area %g\n", code, area);
```
```text
code 0, area 16
```
- **Method:** Trapezoid area minus the area under the chord.

### `peak_area_u`
- **In plain words:** Does the same as `peak_area` and also gives the uncertainty of the area.

- **Call:**
  ```c
  int32_t rm_conv_peak_area_u(const double *x, size_t nx, const double *y, size_t ny, const double *std_y, size_t nstd_y, double lo, double hi, double *value, double *out_std, RmConvErrorDetail *detail);
  ```
- **Inputs:** As `peak_area`, with `std_y`, the standard uncertainty of each `y` value.
- **Result:** `int32_t` code, `0` on success. `value` is the area; `out_std` is its standard uncertainty.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) names the wrong argument.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[3] = {0, 1, 2}, y[3] = {1, 1, 1}, sy[3] = {0.1, 0.1, 0.1};
double area = 0, sd = 0;
int32_t code = rm_conv_peak_area_u(x, 3, y, 3, sy, 3, 0.0, 2.0, &area, &sd, NULL);
printf("code %d, area %g, std %.4f\n", code, area, sd);
```
```text
code 0, area 2, std 0.1225
```
- **Method:** Trapezoid rule; independent uncertainties add in quadrature.

### `peak_area_baseline_u`
- **In plain words:** Does the same as `peak_area_baseline` and also gives the uncertainty of the area.

- **Call:**
  ```c
  int32_t rm_conv_peak_area_baseline_u(const double *x, size_t nx, const double *y, size_t ny, const double *std_y, size_t nstd_y, double lo, double hi, double *value, double *out_std, RmConvErrorDetail *detail);
  ```
- **Inputs:** As `peak_area_baseline`, with `std_y`, the standard uncertainty of each `y` value.
- **Result:** `int32_t` code, `0` on success. `value` is the area; `out_std` is its standard uncertainty.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) names the wrong argument.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[3] = {0, 1, 2}, y[3] = {0, 2, 0}, sy[3] = {0.1, 0.1, 0.1};
double area = 0, sd = 0;
int32_t code = rm_conv_peak_area_baseline_u(x, 3, y, 3, sy, 3, 0.0, 2.0, &area, &sd, NULL);
printf("code %d, area %g, std positive: %s\n", code, area, sd > 0 ? "yes" : "no");
```
```text
code 0, area 2, std positive: yes
```
- **Method:** Trapezoid area minus the chord; independent uncertainties add in quadrature.

### `peak_resolution`
- **In plain words:** Tells how well two neighbour peaks are separated.

- **Call:**
  ```c
  int32_t rm_conv_peak_resolution(const RmConvPeak *a, const RmConvPeak *b, double *value, RmConvErrorDetail *detail);
  ```
- **Inputs:** `a` and `b` are peaks from `find_peaks`.
- **Result:** `int32_t` code, `0` on success. `value` has no unit.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) when a width is not positive; a null pointer gives `RM_CONV_NULL_POINTER` (3).
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[17] = {0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16};
const double y[17] = {0,1,2,3,4,3,2,1,0,1,2,3,4,3,2,1,0};
const double limits[5] = {0, 0, 0, 0, 0.5};
RmConvPeak peaks[4];
size_t work[128], n = 0;
int32_t code = rm_conv_find_peaks(x, 17, y, 17, limits, peaks, 4, work, 128, &n, NULL);
double r = 0;
code = rm_conv_peak_resolution(&peaks[0], &peaks[1], &r, NULL);
printf("code %d, %zu peaks, resolution %g\n", code, n, r);
```
```text
code 0, 2 peaks, resolution 2
```
- **Method:** Rs = 2 * distance / (width_a + width_b).

### `peak_resolution_u`
- **In plain words:** Does the same as `peak_resolution` and also gives the uncertainty of `R`.

- **Call:**
  ```c
  int32_t rm_conv_peak_resolution_u(const RmConvPeak *a, const RmConvPeak *b, const double *std_position, const double *std_width, double *value, double *out_std, RmConvErrorDetail *detail);
  ```
- **Inputs:** As `peak_resolution`; `std_position` and `std_width` hold two values each, for `a` then `b`.
- **Result:** `int32_t` code, `0` on success. `value` is the resolution; `out_std` its standard uncertainty.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) names the wrong argument.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[17] = {0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16};
const double y[17] = {0,1,2,3,4,3,2,1,0,1,2,3,4,3,2,1,0};
const double limits[5] = {0, 0, 0, 0, 0.5};
RmConvPeak peaks[4];
size_t work[128], n = 0;
int32_t code = rm_conv_find_peaks(x, 17, y, 17, limits, peaks, 4, work, 128, &n, NULL);
const double sp[2] = {0.1, 0.1}, sw[2] = {0.2, 0.2};
double r = 0, sd = 0;
code = rm_conv_peak_resolution_u(&peaks[0], &peaks[1], sp, sw, &r, &sd, NULL);
printf("code %d, resolution %g, std positive: %s\n", code, r, sd > 0 ? "yes" : "no");
```
```text
code 0, resolution 2, std positive: yes
```
- **Method:** First-order propagation of independent uncertainties.

### `noise_std`
- **In plain words:** Measures the noise of a stretch of the curve that holds no peak.

- **Call:**
  ```c
  int32_t rm_conv_noise_std(const double *y, size_t ny, double *value, RmConvErrorDetail *detail);
  ```
- **Inputs:** `y` samples.
- **Result:** `int32_t` code, `0` on success. `value` is in the unit of `y`.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) when `y` is too short.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double y[6] = {1, 2, 1, 2, 1, 2};
double s = 0;
int32_t code = rm_conv_noise_std(y, 6, &s, NULL);
printf("code %d, noise positive: %s\n", code, s > 0 ? "yes" : "no");
```
```text
code 0, noise positive: yes
```
- **Method:** See `docs/expansion/peak-finding-rs.md`.

### `peak_snr`
- **In plain words:** Gives the signal-to-noise ratio of a peak.

- **Call:**
  ```c
  int32_t rm_conv_peak_snr(const RmConvPeak *peak, double noise, double *value, RmConvErrorDetail *detail);
  ```
- **Inputs:** `peak` from `find_peaks`; `noise` in the unit of `y`, more than 0.
- **Result:** `int32_t` code, `0` on success. `value` has no unit.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) when `noise` is not more than 0.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[17] = {0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16};
const double y[17] = {0,1,2,3,4,3,2,1,0,1,2,3,4,3,2,1,0};
const double limits[5] = {0, 0, 0, 0, 0.5};
RmConvPeak peaks[4];
size_t work[128], n = 0;
int32_t code = rm_conv_find_peaks(x, 17, y, 17, limits, peaks, 4, work, 128, &n, NULL);
double snr = 0;
code = rm_conv_peak_snr(&peaks[0], 0.5, &snr, NULL);
printf("code %d, snr %g\n", code, snr);
```
```text
code 0, snr 8
```
- **Method:** Prominence divided by noise.

### `peak_snr_u`
- **In plain words:** Does the same as `peak_snr` and also gives the uncertainty of the ratio.

- **Call:**
  ```c
  int32_t rm_conv_peak_snr_u(const RmConvPeak *peak, double noise, double std_prominence, double std_noise, double *value, double *out_std, RmConvErrorDetail *detail);
  ```
- **Inputs:** As `peak_snr`, with `std_prominence` and `std_noise`.
- **Result:** `int32_t` code, `0` on success. `value` is the ratio; `out_std` its standard uncertainty.
- **It fails when:** `RM_CONV_INVALID_INPUT` (1) names the wrong argument.
- **Example:** (the lines run inside `main` after `#include <stdio.h>` and `#include "ricemath_conv.h"`)

```c
const double x[17] = {0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16};
const double y[17] = {0,1,2,3,4,3,2,1,0,1,2,3,4,3,2,1,0};
const double limits[5] = {0, 0, 0, 0, 0.5};
RmConvPeak peaks[4];
size_t work[128], n = 0;
int32_t code = rm_conv_find_peaks(x, 17, y, 17, limits, peaks, 4, work, 128, &n, NULL);
double snr = 0, sd = 0;
code = rm_conv_peak_snr_u(&peaks[0], 0.5, 0.1, 0.05, &snr, &sd, NULL);
printf("code %d, snr %g, std positive: %s\n", code, snr, sd > 0 ? "yes" : "no");
```
```text
code 0, snr 8, std positive: yes
```
- **Method:** First-order propagation of independent uncertainties.

The plain form uses `double`. The `_f32` form takes and returns `float`
for real values; counts still use `size_t`. The `_ratio` form takes
`rm_ratio { int64_t num; int64_t den; }`. A zero denominator is an error.
The `_i64` form takes `int64_t`; an `int32_t` fits without loss.
These explicit integer forms are necessary because C silently converts
`int64_t` to `double`, including integers above 2^53.

For example, `rm_conv_gaussian_kernel_len(2.0, 4.0, &out, NULL)` sets
`out` to `17`. `rm_conv_gaussian_kernel_len_f32(2.0f, 4.0f, &out, NULL)`
also gives `17`. With `rm_ratio sigma = {2, 1}, truncate = {4, 1}`,
`rm_conv_gaussian_kernel_len_ratio(sigma, truncate, &out, NULL)` gives `17`.
`rm_conv_gaussian_kernel_len_i64(2, 4, &out, NULL)` gives `17`.
All four calls return `RM_CONV_OK`.

```c
size_t single = 0, ratio = 0, integer = 0;
rm_ratio sigma = {2, 1}, truncate = {4, 1};
int32_t code = rm_conv_gaussian_kernel_len_f32(2.0f, 4.0f, &single, NULL);
code |= rm_conv_gaussian_kernel_len_ratio(sigma, truncate, &ratio, NULL);
code |= rm_conv_gaussian_kernel_len_i64(2, 4, &integer, NULL);
printf("%d %zu %zu %zu\n", (int)code, single, ratio, integer);
```

```text
0 17 17 17
```

Rounded ratio forms round a nonintegral ratio once to `double`.
Integral inputs, including reduced integral ratios, must be exactly
representable in `double`: 9007199254740993 is an error. Invalid inputs
leave the result unchanged. Values above the finite range of `float`
reach a float parameter as infinity and follow that function's nonfinite
input rule. There are no exact scalar ratio results in the current index;
the supported scalar form returns an integer count.

The following indexed forms are unavailable in this C ABI:

- `rm_conv_find_peaks_ratio`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_find_peaks_i64`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_peak_area_ratio`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_peak_area_i64`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_peak_area_baseline_ratio`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_peak_area_baseline_i64`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_noise_std_ratio`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_noise_std_i64`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_peak_snr_ratio`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_peak_snr_i64`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.

Forms marked `-` in `docs/number-forms.tsv` are not added. Existing names stay available.


## Technical notes

`capi/include/ricemath_conv.h` is generated by `python3 -I tools/gen_capi.py`. Do not edit it by hand. The gate runs `python3 -I tools/gen_capi.py --check` and compares the declared names with the symbols that the shared library exports.

`capi/examples/example.c` makes typical calls of different modules and one failed call. The gate builds it against the static and the shared library and compares its output with the block below. The page examples above run in the gate through `capi/tests/page_examples.mjs`.

<!-- expected output of capi/examples/example.c -->
```text
version 0.1.2
convolve code 0
convolve: 0.5 1.25 2 2.75 1
fftconvolve code 0
fftconvolve: 0.5 1.25 2 2.75 1
circular_correlate code 0
circular_correlate: 1 1.75 2.5 2.25
convolve_f32 code 0: 0.75 1.4375 2.0625 0.4375
output_len code 769
kind 1 (invalid_input), position 2
field 'mode', reason 'must be 0, 1 or 2'
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
