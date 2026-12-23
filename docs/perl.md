# Math::RiceMath::Conv, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/under-construction.md#vb)

This library helps a program work with a list of measurements.
It can smooth sudden changes in the list.
It can find where a known pattern best matches the measurements.
It can also estimate the original measurements after a known effect has spread them out.
For example, a program can smooth a room temperature record to make a daily trend easier to see.
People who write measurement, sound, and control programs can use it.

## Install

Install `Math::RiceMath::Conv` from CPAN with `cpanm Math::RiceMath::Conv`. Read the [module reference](https://metacpan.org/pod/Math::RiceMath::Conv).

Download the prebuilt C library from [the releases page](https://github.com/ricemath/ricemath-conv/releases). Set `RICEMATH_CONV_LIB` to its path. You can also install the C library on your system and make it available to the dynamic linker.

You can build the module from a checkout of the repository.

- Perl version: 5.20 or newer.
- Platform: Linux, where Rust can build the C library `libricemath_conv_capi.so`.
- Step 1: build the C library with `cargo build --release -p ricemath-conv-capi`. This makes `target/release/libricemath_conv_capi.so`.
- Step 2: install `FFI::Platypus` (version 2.00 or newer). It is the only run-time dependency. The tests also need `Test2::V0`.
- Step 3: run a script with `perl -Iperl/lib script.pl`.
- To use another library file, set the variable `RICEMATH_CONV_LIB` to its path. A missing library throws `Math::RiceMath::Conv::Error::LibraryNotFound`.
- Import the names that you need, for example `use Math::RiceMath::Conv qw(convolve);`.

## Quick start

The first program is `perl/examples/example.pl`. It gets results from several functions and catches one error. Run it with `RICEMATH_CONV_LIB=target/release/libricemath_conv_capi.so perl -Iperl/lib perl/examples/example.pl`:

```perl
#!/usr/bin/env perl

use 5.020;
use strict;
use warnings;
use Math::RiceMath::Conv qw(
    output_len convolve correlate circular_convolve convolve_f32
);

my @x = ( 1, 2, 3 );
my @k = ( 0, 1, 0.5 );

say 'output_len: ', output_len( scalar @x, scalar @k, 0 );

my @full  = ( 0, 0, 0, 0, 0 );
my $count = convolve( \@x, \@k, 0, \@full );
say "convolve: @full[0 .. $count - 1]";

my @valid = ( 0, 0 );
$count = correlate( \@x, [ 1, 1 ], 2, \@valid );
say "correlate valid: @valid[0 .. $count - 1]";

my @ring = ( 0, 0, 0, 0 );
$count = circular_convolve( [ 1, 2, 3, 4 ], [ 1, 1, 0, 0 ], \@ring );
say "circular_convolve: @ring[0 .. $count - 1]";

my @single = ( 0, 0, 0, 0, 0 );
$count = convolve_f32( \@x, \@k, 0, \@single );
say "convolve_f32: @single[0 .. $count - 1]";

my @none;
my $ok    = eval { convolve( [], \@k, 0, \@none ); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Conv::Error') ) {
    say 'caught Math::RiceMath::Conv::Error';
}
```

<!-- expected output of perl/examples/example.pl -->
```text
output_len: 5
convolve: 0 1 2.5 4 1.5
correlate valid: 3 5
circular_convolve: 5 3 5 7
convolve_f32: 0 1 2.5 4 1.5
caught Math::RiceMath::Conv::Error
```

The second program shows an error. An empty signal is not allowed. It catches the error with `eval` and prints the class of the exception object:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Conv qw(convolve);

my @out;
my $ok    = eval { convolve( [], [1], 0, \@out ); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Conv::Error') ) {
    say 'class: ', ref $error;
}
```

Printed result:

```text
class: Math::RiceMath::Conv::Error::InvalidInput
```

The short examples in the function sections start with this code. It loads every function and defines a helper that prints a count and the samples:

```perl
use 5.020;
use strict;
use warnings;
BEGIN {
    require Math::RiceMath::Conv;
    Math::RiceMath::Conv->import(@Math::RiceMath::Conv::EXPORT_OK);
}

sub show {
    my ( $n, $out ) = @_;
    say "$n: ", join ' ', map { sprintf '%.6g', $_ + 0 } @{$out}[ 0 .. $n - 1 ];
    return;
}
```

## Functions

Each function has an `_f32` twin with the same arguments that works on `float`. List arguments are array references. The array `out` is sized by you: its length is its capacity. The function replaces its first elements with the result. `scratch` counts complex cells, except for `richardson_lucy`, which counts real cells. Modes are `0` full, `1` same and `2` valid. Methods are `0` direct, `1` FFT and `2` overlap-add. Let `U` be the unit of the signal and `V` the unit of the kernel. A result has the unit `U·V`. The library does not multiply by the time between samples.

| Function | What it does |
|---|---|
| [`convolve`](#convolve) | Combines nearby measurements with your chosen weights. |
| [`correlate`](#correlate) | Shows where a known pattern matches your measurements. |
| [`fftconvolve`](#fftconvolve) | Applies your filter to a whole signal with a fast transform. |
| [`fftcorrelate`](#fftcorrelate) | Compares a pattern with a whole signal with a fast transform. |
| [`oaconvolve`](#oaconvolve) | Filters a long record in smaller pieces. |
| [`oacorrelate`](#oacorrelate) | Searches a long record for a short pattern in smaller pieces. |
| [`convolve_auto`](#convolve_auto) | Applies your filter and chooses how to do the work. |
| [`correlate_auto`](#correlate_auto) | Finds pattern matches and chooses how to do the work. |
| [`circular_convolve`](#circular_convolve) | Filters a repeating record. |
| [`circular_correlate`](#circular_correlate) | Finds pattern matches in a repeating record. |
| [`circular_convolve_2d`](#circular_convolve_2d) | Filters a grid whose opposite edges join. |
| [`circular_correlate_2d`](#circular_correlate_2d) | Finds where a small pattern matches a repeating grid. |
| [`convolve_batch`](#convolve_batch) | Filters several separate records with one set of weights. |
| [`correlate_batch`](#correlate_batch) | Finds pattern matches in several separate records with one set of weights. |
| [`convolve_axis`](#convolve_axis) | Filters each row or column of a grid separately. |
| [`correlate_axis`](#correlate_axis) | Finds pattern matches in each row or column of a grid separately. |
| [`overlap_save`](#overlap_save) | Filters a complete record with the stream filter. |
| [`direct_fir`](#direct_fir) | Filters a complete record with the stream filter. |
| [`wiener_deconvolve`](#wiener_deconvolve) | Estimates a record before a known filter changed it. |
| [`wiener_deconvolve_nsr`](#wiener_deconvolve_nsr) | Estimates a record before filtering with a different noise level for each frequency. |
| [`tikhonov_gcv`](#tikhonov_gcv) | Scores a smoothing setting for a blurred record. |
| [`richardson_lucy`](#richardson_lucy) | Estimates a nonnegative record before a known filter spread it out. |
| [`method_cost`](#method_cost) | Estimates how much arithmetic a filter method will need. |
| [`choose_method`](#choose_method) | Suggests a filter method from the record and filter sizes. |
| [`output_len`](#output_len) | Tells you how much output space your chosen part of the result needs. |
| [`fft_len`](#fft_len) | Tells you how long a transform must be to filter the whole record. |
| [`fft_scratch_len`](#fft_scratch_len) | Tells you how much work space a whole-record transform needs. |
| [`oa_block_len`](#oa_block_len) | Tells you the transform size for filtering in smaller pieces. |
| [`oa_scratch_len`](#oa_scratch_len) | Tells you how much work space piece-by-piece filtering needs. |
| [`stream_scratch_len`](#stream_scratch_len) | Tells you how much work space a stream filter needs. |
| [`wiener_scratch_len`](#wiener_scratch_len) | Tells you how much work space transform-based signal recovery needs. |

Not in this language: OverlapSave::new, OverlapSave::process, OverlapSave::flush, DirectFir::new, DirectFir::process, DirectFir::flush, Complex::new, Complex::conj, Complex::scale, Complex::norm_sqr, Complex::abs, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::sqrt, Float::hypot, Float::is_finite, Sample::conj, Sample::to_complex, Sample::from_complex, Sample::scale, Sample::modulus, Sample::is_finite, convolve_u, correlate_u, fftconvolve_u, fftcorrelate_u, oaconvolve_u, oacorrelate_u, circular_convolve_u, circular_correlate_u, u_work_len, wiener_deconvolve_u, wiener_deconvolve_nsr_u, tikhonov_gcv_u

### `convolve`

- **In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

- **Call:** `convolve(\@x, \@k, $mode, \@out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | integer: 0, 1 or 2 | none | `0` (full), `1` (same), or `2` (valid) | `Valid` needs `scalar @k <= scalar @x` |
| `out` | array reference | `U·V` | output space in `U·V` | at least `output_len(scalar @x, scalar @k, mode)` samples |

- **Result:** Returns the number of samples written to `out`, for the chosen mode. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `convolve_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3);
my @k = (0, 1, 0.5);
my @out = (0) x 5;
my $n = convolve(\@x, \@k, 0, \@out);
show($n, \@out);
```

Printed result:

```text
5: 0 1 2.5 4 1.5
```

- **Method:** It sums weighted input samples in increasing kernel order.

### `correlate`

- **In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

- **Call:** `correlate(\@x, \@k, $mode, \@out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | integer: 0, 1 or 2 | none | `0` (full), `1` (same), or `2` (valid) | `Valid` needs `scalar @k <= scalar @x` |
| `out` | array reference | `U·V` | output space in `U·V` | at least `output_len(scalar @x, scalar @k, mode)` samples |

- **Result:** Returns the number of samples written to `out`, for the chosen mode. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `correlate_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3);
my @k = (0, 1, 0.5);
my @out = (0) x 5;
my $n = correlate(\@x, \@k, 0, \@out);
show($n, \@out);
```

Printed result:

```text
5: 0.5 2 3.5 3 0
```

- **Method:** It uses direct sums with the reversed conjugate kernel.

### `fftconvolve`

- **In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

- **Call:** `fftconvolve(\@x, \@k, $mode, \@out, \@scratch)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | integer: 0, 1 or 2 | none | `0` (full), `1` (same), or `2` (valid) | `Valid` needs `scalar @k <= scalar @x` |
| `out` | array reference | `U·V` | output space in `U·V` | at least `output_len(scalar @x, scalar @k, mode)` samples |
| `scratch` | array reference | none | temporary complex elements | at least `fft_scratch_len(scalar @x, scalar @k)` |

- **Result:** Returns the number of samples written to `out`, for the chosen mode. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `fftconvolve_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3);
my @k = (0, 1, 0.5);
my @out = (0) x 5;
my @scratch = (0) x fft_scratch_len(3, 3);
my $n = fftconvolve(\@x, \@k, 0, \@out, \@scratch);
show($n, \@out);
```

Printed result:

```text
5: 0 1 2.5 4 1.5
```

- **Method:** It pads both inputs with zeros and uses FFT multiplication.

### `fftcorrelate`

- **In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

- **Call:** `fftcorrelate(\@x, \@k, $mode, \@out, \@scratch)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | integer: 0, 1 or 2 | none | `0` (full), `1` (same), or `2` (valid) | `Valid` needs `scalar @k <= scalar @x` |
| `out` | array reference | `U·V` | output space in `U·V` | at least `output_len(scalar @x, scalar @k, mode)` samples |
| `scratch` | array reference | none | temporary complex elements | at least `fft_scratch_len(scalar @x, scalar @k)` |

- **Result:** Returns the number of samples written to `out`, for the chosen mode. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `fftcorrelate_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3);
my @k = (0, 1, 0.5);
my @out = (0) x 5;
my @scratch = (0) x fft_scratch_len(3, 3);
my $n = fftcorrelate(\@x, \@k, 0, \@out, \@scratch);
show($n, \@out);
```

Printed result:

```text
5: 0.5 2 3.5 3 0
```

- **Method:** It uses FFT multiplication with the reversed conjugate kernel.

### `oaconvolve`

- **In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

- **Call:** `oaconvolve(\@x, \@k, $mode, \@out, \@scratch)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | integer: 0, 1 or 2 | none | `0` (full), `1` (same), or `2` (valid) | `Valid` needs `scalar @k <= scalar @x` |
| `out` | array reference | `U·V` | output space in `U·V` | at least `output_len(scalar @x, scalar @k, mode)` samples |
| `scratch` | array reference | none | temporary complex elements | at least `oa_scratch_len(scalar @x, scalar @k)` |

- **Result:** Returns the number of samples written to `out`, for the chosen mode. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `oaconvolve_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3);
my @k = (0, 1, 0.5);
my @out = (0) x 5;
my @scratch = (0) x oa_scratch_len(3, 3);
my $n = oaconvolve(\@x, \@k, 0, \@out, \@scratch);
show($n, \@out);
```

Printed result:

```text
5: 0 1 2.5 4 1.5
```

- **Method:** It transforms blocks and adds their shared output parts.

### `oacorrelate`

- **In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

- **Call:** `oacorrelate(\@x, \@k, $mode, \@out, \@scratch)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | integer: 0, 1 or 2 | none | `0` (full), `1` (same), or `2` (valid) | `Valid` needs `scalar @k <= scalar @x` |
| `out` | array reference | `U·V` | output space in `U·V` | at least `output_len(scalar @x, scalar @k, mode)` samples |
| `scratch` | array reference | none | temporary complex elements | at least `oa_scratch_len(scalar @x, scalar @k)` |

- **Result:** Returns the number of samples written to `out`, for the chosen mode. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `oacorrelate_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3);
my @k = (0, 1, 0.5);
my @out = (0) x 5;
my @scratch = (0) x oa_scratch_len(3, 3);
my $n = oacorrelate(\@x, \@k, 0, \@out, \@scratch);
show($n, \@out);
```

Printed result:

```text
5: 0.5 2 3.5 3 0
```

- **Method:** It uses overlap-add with the reversed conjugate kernel.

### `convolve_auto`

- **In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

- **Call:** `convolve_auto(\@x, \@k, $mode, \@out, \@scratch)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | integer: 0, 1 or 2 | none | `0` (full), `1` (same), or `2` (valid) | `Valid` needs `scalar @k <= scalar @x` |
| `out` | array reference | `U·V` | output space in `U·V` | at least `output_len(scalar @x, scalar @k, mode)` samples |
| `scratch` | array reference | none | temporary complex elements | at least `fft_scratch_len(scalar @x, scalar @k)`; required even for a direct choice |

- **Result:** Returns the number of samples written to `out`, for the chosen mode. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `convolve_auto_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3);
my @k = (0, 1, 0.5);
my @out = (0) x 5;
my @scratch = (0) x fft_scratch_len(3, 3);
my $n = convolve_auto(\@x, \@k, 0, \@out, \@scratch);
show($n, \@out);
```

Printed result:

```text
5: 0 1 2.5 4 1.5
```

- **Method:** It chooses direct sums, FFT, or overlap-add from estimated operation counts.

### `correlate_auto`

- **In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

- **Call:** `correlate_auto(\@x, \@k, $mode, \@out, \@scratch)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | integer: 0, 1 or 2 | none | `0` (full), `1` (same), or `2` (valid) | `Valid` needs `scalar @k <= scalar @x` |
| `out` | array reference | `U·V` | output space in `U·V` | at least `output_len(scalar @x, scalar @k, mode)` samples |
| `scratch` | array reference | none | temporary complex elements | at least `fft_scratch_len(scalar @x, scalar @k)`; required even for a direct choice |

- **Result:** Returns the number of samples written to `out`, for the chosen mode. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `correlate_auto_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3);
my @k = (0, 1, 0.5);
my @out = (0) x 5;
my @scratch = (0) x fft_scratch_len(3, 3);
my $n = correlate_auto(\@x, \@k, 0, \@out, \@scratch);
show($n, \@out);
```

Printed result:

```text
5: 0.5 2 3.5 3 0
```

- **Method:** It chooses direct, FFT, or overlap-add correlation from estimated operation counts.

### `circular_convolve`

- **In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

- **Call:** `circular_convolve(\@x, \@k, \@out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | nonempty and no longer than `x` |
| `out` | array reference | `U·V` | output space in `U·V` | at least `scalar @x` samples |

- **Result:** Writes and returns `scalar @x` samples in `U·V`. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** An input is empty, the kernel is longer than the signal, or output space is too short. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `circular_convolve_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3, 4);
my @k = (1, 1, 0, 0);
my @out = (0) x 4;
my $n = circular_convolve(\@x, \@k, \@out);
show($n, \@out);
```

Printed result:

```text
4: 5 3 5 7
```

- **Method:** It sums wrapped input positions in kernel order.

### `circular_correlate`

- **In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

- **Call:** `circular_correlate(\@x, \@k, \@out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | nonempty and no longer than `x` |
| `out` | array reference | `U·V` | output space in `U·V` | at least `scalar @x` samples |

- **Result:** Writes and returns `scalar @x` samples in `U·V`. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** An input is empty, the kernel is longer than the signal, or output space is too short. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `circular_correlate_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3, 4);
my @k = (1, 1, 0, 0);
my @out = (0) x 4;
my $n = circular_correlate(\@x, \@k, \@out);
show($n, \@out);
```

Printed result:

```text
4: 3 5 7 5
```

- **Method:** It sums wrapped input positions in kernel order with conjugated weights.

### `circular_convolve_2d`

- **In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

- **Call:** `circular_convolve_2d(\@x, $rows, \@k, $k_rows, \@out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | nonempty row-major grid in `U` | sample values are not restricted |
| `k` | array reference | `V` | nonempty row-major weights in `V` | each grid dimension must fit inside the corresponding signal dimension |
| `out` | array reference | `U·V` | output space in `U·V` | at least `scalar @x` samples |
| `rows` | whole number | none | signal row count | positive and divides `scalar @x` exactly |
| `k_rows` | whole number | none | kernel row count | positive and divides `scalar @k` exactly |

- **Result:** Writes and returns `scalar @x` samples in `U·V`. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `circular_convolve_2d_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3, 4);
my @k = (1, 1, 0, 0);
my @out = (0) x 4;
my $n = circular_convolve_2d(\@x, 2, \@k, 2, \@out);
show($n, \@out);
```

Printed result:

```text
4: 3 3 7 7
```

- **Method:** It sums wrapped input positions in kernel order.

### `circular_correlate_2d`

- **In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

- **Call:** `circular_correlate_2d(\@x, $rows, \@k, $k_rows, \@out)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | nonempty row-major grid in `U` | sample values are not restricted |
| `k` | array reference | `V` | nonempty row-major weights in `V` | each grid dimension must fit inside the corresponding signal dimension |
| `out` | array reference | `U·V` | output space in `U·V` | at least `scalar @x` samples |
| `rows` | whole number | none | signal row count | positive and divides `scalar @x` exactly |
| `k_rows` | whole number | none | kernel row count | positive and divides `scalar @k` exactly |

- **Result:** Writes and returns `scalar @x` samples in `U·V`. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `circular_correlate_2d_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3, 4);
my @k = (1, 1, 0, 0);
my @out = (0) x 4;
my $n = circular_correlate_2d(\@x, 2, \@k, 2, \@out);
show($n, \@out);
```

Printed result:

```text
4: 3 3 7 7
```

- **Method:** It sums wrapped input positions in kernel order with conjugated weights.

### `convolve_batch`

- **In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

- **Call:** `convolve_batch(\@x, \@lens, \@k, $mode, \@out, \@scratch)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | integer: 0, 1 or 2 | none | `0` (full), `1` (same), or `2` (valid) | `Valid` needs the kernel to fit every record |
| `out` | array reference | `U·V` | samples in `U·V` | space for the sum of `output_len` over all records |
| `lens` | array reference | `x` | sample counts for consecutive records within `x` | nonempty, all positive, with a checked sum equal to `scalar @x` |
| `scratch` | array reference | none | complex work elements | at least `fft_scratch_len(max(lens), scalar @k)` |

- **Result:** Writes each record result in record order and returns their total sample count. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `scalar @x` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `convolve_batch_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3, 4, 5);
my @k = (0, 1, 0.5);
my @out = (0) x 9;
my @scratch = (0) x fft_scratch_len(3, 3);
my $n = convolve_batch(\@x, [3, 2], \@k, 0, \@out, \@scratch);
show($n, \@out);
```

Printed result:

```text
9: 0 1 2.5 4 1.5 0 4 7 2.5
```

- **Method:** It applies automatic convolution separately to each record or lane.

### `correlate_batch`

- **In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

- **Call:** `correlate_batch(\@x, \@lens, \@k, $mode, \@out, \@scratch)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | integer: 0, 1 or 2 | none | `0` (full), `1` (same), or `2` (valid) | `Valid` needs the kernel to fit every record |
| `out` | array reference | `U·V` | samples in `U·V` | space for the sum of `output_len` over all records |
| `lens` | array reference | `x` | sample counts for consecutive records within `x` | nonempty, all positive, with a checked sum equal to `scalar @x` |
| `scratch` | array reference | none | complex work elements | at least `fft_scratch_len(max(lens), scalar @k)` |

- **Result:** Writes each record result in record order and returns their total sample count. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `scalar @x` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `correlate_batch_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3, 4, 5);
my @k = (0, 1, 0.5);
my @out = (0) x 9;
my @scratch = (0) x fft_scratch_len(3, 3);
my $n = correlate_batch(\@x, [3, 2], \@k, 0, \@out, \@scratch);
show($n, \@out);
```

Printed result:

```text
9: 0.5 2 3.5 3 0 2 6.5 5 0
```

- **Method:** It applies automatic correlation separately to each record or lane.

### `convolve_axis`

- **In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

- **Call:** `convolve_axis(\@x, \@shape, $axis, \@k, $mode, \@out, \@scratch, \@lane)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | integer: 0, 1 or 2 | none | `0` (full), `1` (same), or `2` (valid) | `Valid` needs the kernel to fit the selected axis |
| `out` | array reference | `U·V` | samples in `U·V` | at least the product of the unchanged dimension and `output_len(shape[axis], scalar @k, mode)` |
| `shape` | array reference | none | `[rows, cols]`, in samples | both positive; their checked product equals `scalar @x` |
| `axis` | whole number | none | `0` for columns or `1` for rows | none |
| `scratch` | array reference | none | complex work elements | at least `fft_scratch_len(shape[axis], scalar @k)` |
| `lane` | array reference | none | temporary samples | for axis 0, at least `shape[0] + m`, where `m = output_len(shape[0], scalar @k, mode)`; axis 1 accepts an empty buffer |

- **Result:** Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `scalar @x` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `convolve_axis_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3, 4, 5, 6);
my @k = (1, 1);
my @out = (0) x 6;
my @scratch = (0) x fft_scratch_len(3, 2);
my @lane = (0) x 3;
my $n = convolve_axis(\@x, [2, 3], 1, \@k, 1, \@out, \@scratch, \@lane);
show($n, \@out);
```

Printed result:

```text
6: 1 3 5 4 9 11
```

- **Method:** It applies automatic convolution separately to each record or lane.

### `correlate_axis`

- **In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

- **Call:** `correlate_axis(\@x, \@shape, $axis, \@k, $mode, \@out, \@scratch, \@lane)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `mode` | integer: 0, 1 or 2 | none | `0` (full), `1` (same), or `2` (valid) | `Valid` needs the kernel to fit the selected axis |
| `out` | array reference | `U·V` | samples in `U·V` | at least the product of the unchanged dimension and `output_len(shape[axis], scalar @k, mode)` |
| `shape` | array reference | none | `[rows, cols]`, in samples | both positive; their checked product equals `scalar @x` |
| `axis` | whole number | none | `0` for columns or `1` for rows | none |
| `scratch` | array reference | none | complex work elements | at least `fft_scratch_len(shape[axis], scalar @k)` |
| `lane` | array reference | none | temporary samples | for axis 0, at least `shape[0] + m`, where `m = output_len(shape[0], scalar @k, mode)`; axis 1 accepts an empty buffer |

- **Result:** Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `scalar @x` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `correlate_axis_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3, 4, 5, 6);
my @k = (1, 1);
my @out = (0) x 6;
my @scratch = (0) x fft_scratch_len(3, 2);
my @lane = (0) x 3;
my $n = correlate_axis(\@x, [2, 3], 1, \@k, 1, \@out, \@scratch, \@lane);
show($n, \@out);
```

Printed result:

```text
6: 1 3 5 4 9 11
```

- **Method:** It applies automatic correlation separately to each record or lane.

### `overlap_save`

- **In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

- **Call:** `overlap_save(\@x, \@k, $block, \@out, \@scratch, \@history)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `out` | array reference | `U·V` | output space in `U·V` | at least `scalar @x + scalar @k - 1` samples |
| `history` | array reference | `U` | temporary samples in `U` | exactly `scalar @k - 1` elements |
| `block` | whole number | none | input group length in samples | at least 1 |
| `scratch` | array reference | none | complex work elements | at least `stream_scratch_len(scalar @k, block)` |

- **Result:** Writes and returns `scalar @x + scalar @k - 1` samples and resets history. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** An input is empty, history has the wrong length, or output space is too short. Block can be zero or scratch can be too short. A required length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `overlap_save_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3, 4, 5);
my @k = (0, 1, 0.5);
my @out = (0) x 7;
my @scratch = (0) x stream_scratch_len(3, 4);
my @history = (0, 0);
my $n = overlap_save(\@x, \@k, 4, \@out, \@scratch, \@history);
show($n, \@out);
```

Printed result:

```text
7: 0 1 2.5 4 5.5 7 2.5
```

- **Method:** It constructs a transform stream filter, processes the input, and flushes the tail.

### `direct_fir`

- **In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

- **Call:** `direct_fir(\@x, \@k, \@out, \@history)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array reference | `U` | signal samples in `U` | at least one sample; sample values are not restricted |
| `k` | array reference | `V` | weights in `V` | at least one weight; sample values are not restricted |
| `out` | array reference | `U·V` | output space in `U·V` | at least `scalar @x + scalar @k - 1` samples |
| `history` | array reference | `U` | temporary samples in `U` | exactly `scalar @k - 1` elements |

- **Result:** Writes and returns `scalar @x + scalar @k - 1` samples and resets history. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** An input is empty, history has the wrong length, or output space is too short. A required length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `direct_fir_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @x = (1, 2, 3, 4, 5);
my @k = (0, 1, 0.5);
my @out = (0) x 7;
my @history = (0, 0);
my $n = direct_fir(\@x, \@k, \@out, \@history);
show($n, \@out);
```

Printed result:

```text
7: 0 1 2.5 4 5.5 7 2.5
```

- **Method:** It constructs a direct stream filter, processes the input, and flushes the tail.

### `wiener_deconvolve`

- **In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

- **Call:** `wiener_deconvolve(\@y, \@k, $snr, \@out, \@scratch)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | array reference | `U` | observations in `U` | length is a nonzero power of two; sample values are not restricted |
| `k` | array reference | none | weights with no unit | between 1 and `scalar @y` elements; sample values are not restricted |
| `snr` | number | none | signal-to-noise power ratio | no unit; finite and greater than zero |
| `out` | array reference | `U` | space in `U` | at least `scalar @y` samples |
| `scratch` | array reference | none | complex work elements | at least `wiener_scratch_len(scalar @y)` |

- **Result:** Writes and returns `scalar @y` estimated samples in `U`; the model joins the end to the start. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `wiener_deconvolve_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @y = (1, 2, 3, 4);
my @k = (1, 0.5, 0, 0);
my @out = (0) x 4;
my @scratch = (0) x wiener_scratch_len(4);
my $n = wiener_deconvolve(\@y, \@k, 100, \@out, \@scratch);
show($n, \@out);
```

Printed result:

```text
4: -0.492723 2.22401 1.88823 3.01766
```

- **Method:** It applies a Wiener filter in frequency space with the reciprocal of `snr` as noise strength.

### `wiener_deconvolve_nsr`

- **In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

- **Call:** `wiener_deconvolve_nsr(\@y, \@k, \@nsr, \@out, \@scratch)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | array reference | `U` | observations in `U` | length is a nonzero power of two; sample values are not restricted |
| `k` | array reference | none | weights with no unit | between 1 and `scalar @y` elements; sample values are not restricted |
| `nsr` | array reference | none | noise-to-signal power ratios | no unit; exactly `scalar @y` finite positive values in FFT bin order |
| `out` | array reference | `U` | space in `U` | at least `scalar @y` samples |
| `scratch` | array reference | none | complex work elements | at least `wiener_scratch_len(scalar @y)` |

- **Result:** Writes and returns `scalar @y` estimated samples in `U`; the model joins the end to the start. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range and array length. Scratch length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `wiener_deconvolve_nsr_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @y = (1, 2, 3, 4);
my @k = (1, 0.5, 0, 0);
my @out = (0) x 4;
my @scratch = (0) x wiener_scratch_len(4);
my @nsr = (0.01, 0.01, 0.01, 0.01);
my $n = wiener_deconvolve_nsr(\@y, \@k, \@nsr, \@out, \@scratch);
show($n, \@out);
```

Printed result:

```text
4: -0.492723 2.22401 1.88823 3.01766
```

- **Method:** It applies a Wiener filter with one noise strength per frequency bin.

### `tikhonov_gcv`

- **In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

- **Call:** `tikhonov_gcv(\@y, \@k, $lambda, \@scratch)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | array reference | `U` | observations in `U` | length is a nonzero power of two; sample values are not restricted |
| `k` | array reference | none | weights with no unit | between 1 and `scalar @y` elements; sample values are not restricted |
| `lambda` | number | none | smoothing strength | no unit; finite and greater than zero |
| `scratch` | array reference | none | complex work elements | at least `wiener_scratch_len(scalar @y)` |

- **Result:** Returns one GCV score in squared observation units (`U²`); smaller scores indicate a better setting by this rule. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `tikhonov_gcv_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @y = (1, 2, 3, 4);
my @k = (1, 0.5, 0, 0);
my @scratch = (0) x wiener_scratch_len(4);
printf "%.6g\n", tikhonov_gcv(\@y, \@k, 0.1, \@scratch);
```

Printed result:

```text
2.62323
```

- **Method:** It transforms the inputs and sums residual weights in frequency order to compute a GCV score.

### `richardson_lucy`

- **In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

- **Call:** `richardson_lucy(\@y, \@k, $iterations, \@out, \@scratch)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | array reference | `U` | real `f32` or `f64` samples in `U` | nonempty, finite, and nonnegative |
| `k` | array reference | none | real weights with no unit | nonempty, finite, nonnegative, no longer than `y`, and with sum greater than zero |
| `iterations` | whole number | none | correction count | at least 1; no unit |
| `out` | array reference | `U` | space in `U` | at least `scalar @y` samples |
| `scratch` | array reference | none | real work elements | at least `2 * scalar @y` samples |

- **Result:** Writes and returns `scalar @y` estimated samples in `U` for a circular filter model. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** A sample or length violates the stated range, the kernel sum is not positive, the iteration count is zero, or a buffer is too short. Work length can exceed a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `richardson_lucy_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
my @y = (1, 2, 3, 2, 1);
my @k = (0.25, 0.5, 0.25);
my @out = (0) x 5;
my @scratch = (0) x 15;
my $n = richardson_lucy(\@y, \@k, 5, \@out, \@scratch);
show($n, \@out);
```

Printed result:

```text
5: 1.8468 3.65245 2.07193 0.689602 0.739225
```

- **Method:** It starts with the observations and repeats direct circular filtering with corrections made by multiplication.

### `method_cost`

- **In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

- **Call:** `method_cost($method, $nx, $nk, $complex)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `method` | integer: 0, 1 or 2 | none | `Direct`, `Fft`, or `OverlapAdd` | no unit |
| `nx` | whole number | none | signal length in samples | 1 to `a whole number::MAX` |
| `nk` | whole number | none | kernel length in samples | 1 to `a whole number::MAX` |
| `complex` | integer: 0 or 1 | none | true for complex samples, false for real samples | no unit |

- **Result:** Returns an estimated real-operation count, capped at `a whole number::MAX`; it is not a time in seconds. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** Either input length is zero, or the selected transform method needs a transform length that exceeds a whole number. Direct counts saturate without failure. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `method_cost_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
say method_cost(0, 3, 3, 0);
```

Printed result:

```text
18
```

- **Method:** It counts operations with a fixed cost model.

### `choose_method`

- **In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

- **Call:** `choose_method($nx, $nk, $complex, $finite)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | whole number | none | signal length in samples | 1 to `a whole number::MAX` |
| `nk` | whole number | none | kernel length in samples | 1 to `a whole number::MAX` |
| `complex` | integer: 0 or 1 | none | true for complex samples, false for real samples | no unit |
| `finite` | integer: 0 or 1 | none | true only when all input samples are finite | no unit |

- **Result:** Returns `Direct`, `Fft`, or `OverlapAdd`; ties prefer them in that order. A false `finite` selects `Direct`. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** Either input length is zero; unavailable transform sizes are skipped. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `choose_method_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
say choose_method(3, 3, 0, 1);
```

Printed result:

```text
0
```

- **Method:** It compares fixed operation estimates and chooses the least cost.

### `output_len`

- **In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

- **Call:** `output_len($nx, $nk, $mode)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | whole number | none | signal length in samples | 1 to `a whole number::MAX` |
| `nk` | whole number | none | kernel length in samples | 1 to `a whole number::MAX` |
| `mode` | integer: 0, 1 or 2 | none | `0` (full), `1` (same), or `2` (valid) | `Valid` requires `nk <= nx` |

- **Result:** Returns a sample count: `nx + nk - 1` for Full, `nx` for Same, or `nx - nk + 1` for Valid. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** Either length is zero, Valid has `nk > nx`, or the Full length exceeds a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `output_len_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
say output_len(3, 3, 0);
```

Printed result:

```text
5
```

- **Method:** It selects the requested output window with checked integer arithmetic.

### `fft_len`

- **In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

- **Call:** `fft_len($nx, $nk)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | whole number | none | signal length in samples | 1 to `a whole number::MAX` |
| `nk` | whole number | none | kernel length in samples | 1 to `a whole number::MAX` |

- **Result:** Returns the smallest power of two at least `nx + nk - 1`, in samples. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** Either length is zero or the full length or its next power of two exceeds a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `fft_len_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
say fft_len(3, 3);
```

Printed result:

```text
8
```

- **Method:** It rounds the full output length up to a power of two.

### `fft_scratch_len`

- **In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

- **Call:** `fft_scratch_len($nx, $nk)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | whole number | none | signal length in samples | 1 to `a whole number::MAX` |
| `nk` | whole number | none | kernel length in samples | 1 to `a whole number::MAX` |

- **Result:** Returns `2 * L + L / 2` complex elements, where `L = fft_len(nx, nk)`. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** Either length is zero or the transform or work length exceeds a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `fft_scratch_len_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
say fft_scratch_len(3, 3);
```

Printed result:

```text
20
```

- **Method:** It counts two transform buffers and their shared rotation factors.

### `oa_block_len`

- **In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

- **Call:** `oa_block_len($nx, $nk)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | whole number | none | signal length in samples | 1 to `a whole number::MAX` |
| `nk` | whole number | none | kernel length in samples | 1 to `a whole number::MAX` |

- **Result:** Returns an FFT length `N` in samples. It is the smaller of `fft_len(nx, nk)` and the next power of two at least `8 * nk`; if the latter cannot fit, it uses the full FFT length. Each block holds `N - nk + 1` input samples. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** Either length is zero or the full transform length exceeds a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `oa_block_len_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
say oa_block_len(3, 3);
```

Printed result:

```text
8
```

- **Method:** It chooses a power-of-two transform length from the kernel size and full length.

### `oa_scratch_len`

- **In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

- **Call:** `oa_scratch_len($nx, $nk)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nx` | whole number | none | signal length in samples | 1 to `a whole number::MAX` |
| `nk` | whole number | none | kernel length in samples | 1 to `a whole number::MAX` |

- **Result:** Returns `2 * N + N / 2` complex elements, where `N = oa_block_len(nx, nk)`. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** Either length is zero or a required transform or work length exceeds a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `oa_scratch_len_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
say oa_scratch_len(3, 3);
```

Printed result:

```text
20
```

- **Method:** It counts the overlap-add transform buffers and rotation factors.

### `stream_scratch_len`

- **In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

- **Call:** `stream_scratch_len($nk, $block)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nk` | whole number | none | kernel length in samples | at least 1 |
| `block` | whole number | none | maximum group length in samples | at least 1 |

- **Result:** Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** Either input is zero or a required length exceeds a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `stream_scratch_len_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
say stream_scratch_len(3, 4);
```

Printed result:

```text
20
```

- **Method:** It rounds the combined group and history length up and counts transform work space.

### `wiener_scratch_len`

- **In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

- **Call:** `wiener_scratch_len($ny)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ny` | whole number | none | observed signal length in samples | a nonzero power of two |

- **Result:** Returns `2 * ny + ny / 2` complex elements. A function that writes samples fills the array reference `out` and returns the written count.

- **Errors:** The length is zero, is not a power of two, or the work length exceeds a whole number. The call throws an exception object of class `Math::RiceMath::Conv::Error::InvalidInput` or `Math::RiceMath::Conv::Error::NoValue`. Catch it with `eval`. Its method `field` names the argument to correct, and `reason` tells why.

- **Single precision:** Call `wiener_scratch_len_f32` with the same arguments. It works on `float` values.

- **Example:**

```perl
say wiener_scratch_len(4);
```

Printed result:

```text
10
```

- **Method:** It counts two transform buffers and rotation factors.

## Errors

A non-zero code from the C library throws an object of a subclass of `Math::RiceMath::Conv::Error`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.

- Catch it with `eval`, and test it with `->isa('Math::RiceMath::Conv::Error')`.
- The object turns into its message when used as a string.
- It has the methods `status`, `kind`, `kind_name`, `field`, `reason`, `position`, `expected`, `found`, `index`, `expected_value` and `found_value`.
- A number field that the C library does not set is `undef`.
- A call with a wrong number of arguments dies with a plain `croak` text.

## Number types

- All numbers are Perl numbers. The functions pass them to the C library as `double`. The `_f32` twins pass them as `float`.
- Lengths, modes, methods, block sizes and iteration counts are whole numbers.
- Samples are real numbers. The Perl module has no complex sample type.
- Output, scratch and history arrays belong to you. Make them before the call.

## Words to know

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
- A **sealed trait** permits only the implementations supplied by this library.
- A **power of two** is a whole number made by starting at 1 and repeatedly doubling it.
- A **rotation factor** is a complex weight used within a transform.
- A **residual** is the part left after an estimate is removed.
- A **gain** is a factor that changes a sample's size.
- **Overflow** occurs when a result is too large for its number type.

## Accuracy

The library was checked against independent answers. For the length and choice functions, the answers must match exactly. For functions that return samples, a computer compared the results with values from high-precision arithmetic and from other trusted tools. The checks cover 3395 cases in total, including cases that must give an error.

The largest error that was seen is 4.050e+00. It is for `convolve_auto` with `f32` samples. The unit is `eps * scale + tiny`, where `eps` is the smallest relative step of the number type. This is not a percentage. Every case stayed inside its set tolerance. The tolerance is a fixed multiple of that unit. The full report is [validation-report.json](https://github.com/ricemath/ricemath-conv/blob/main/docs/validation-report.json). These numbers come from the Rust library.

The Perl module calls the C library, so every result has the same bits as the Rust library.

## Release notes

The Perl module (version 0.1.2) is in this repository and in no package registry. Build from a checkout as the Install section shows.

The Perl module has these features of the library, as first released in the Rust crate 0.1.0 (2026-12-07):

- The library filters a signal with direct sums, a fast Fourier transform (FFT), or overlap-add, which filters smaller blocks.
- It finds where a known pattern matches a signal with correlation.
- `Full` keeps all outputs, `Same` keeps the signal length, and `Valid` keeps only positions where the kernel fits.
- It filters or compares repeating signals with circular convolution and correlation.
- It estimates a signal before a known circular filter with a Wiener filter and a supplied signal-to-noise ratio.
- It has helper functions that tell you how much output and scratch space to supply.

The full list of releases for all languages is in [CHANGELOG.md](https://github.com/ricemath/ricemath-conv/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-conv/issues).

The exact, 3-D and L-curve C functions are available.

Reason: this language page does not wrap the exact-integer, three-dimensional and L-curve functions yet; they exist in the Rust library only.

## Added C functions and uncertainties

The bindings call the C library and preserve its arithmetic and input checks.
Samples have the caller's sample unit; kernels have the caller's kernel unit.
Convolution outputs have their product unit. Standard uncertainties have the
same unit as the associated value. Lengths, dimensions and modes are dimensionless.
Sample errors are independent. For convolution with uncertainty in both inputs,
the exact variance includes the product of the two variances. Deconvolution
propagates noise through the selected linear inverse filter; selection of a
regularization parameter is held fixed. No uncertainty in that selection is included.
The current C header exposes real f64 and f32 samples. It does not expose complex
uncertainty or amplitude/phase helpers.

`std_dev` and `std_dev_k` accept a scalar or one value per sample. Values must be
finite and nonnegative. Errors name `std_dev` (or `std_dev_k` for kernel errors).
The `_u` calls produce the same value bits as their ordinary counterparts.
Zero input uncertainties give zero output uncertainty.

Pass a final `{std_dev => 0.125, std_dev_k => 0}` options hash to a supported ordinary function. The result is a hash with `value`, `std_dev` and `result`. Explicit `_u` functions use the table below. Scratch and output buffers remain caller-owned.

- `u_work_len`: `nx`, `nk`, `mode`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `u_work_len_f32`: `nx`, `nk`, `mode`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `convolve_u`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `mode`, `out_std`, `nout_std`, `work`, `nwork`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `convolve_u_f32`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `mode`, `out_std`, `nout_std`, `work`, `nwork`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `correlate_u`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `mode`, `out_std`, `nout_std`, `work`, `nwork`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `correlate_u_f32`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `mode`, `out_std`, `nout_std`, `work`, `nwork`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `fftconvolve_u`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `mode`, `out_std`, `nout_std`, `work`, `nwork`, `scratch`, `nscratch`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `fftconvolve_u_f32`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `mode`, `out_std`, `nout_std`, `work`, `nwork`, `scratch`, `nscratch`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `fftcorrelate_u`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `mode`, `out_std`, `nout_std`, `work`, `nwork`, `scratch`, `nscratch`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `fftcorrelate_u_f32`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `mode`, `out_std`, `nout_std`, `work`, `nwork`, `scratch`, `nscratch`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `oaconvolve_u`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `mode`, `out_std`, `nout_std`, `work`, `nwork`, `scratch`, `nscratch`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `oaconvolve_u_f32`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `mode`, `out_std`, `nout_std`, `work`, `nwork`, `scratch`, `nscratch`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `oacorrelate_u`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `mode`, `out_std`, `nout_std`, `work`, `nwork`, `scratch`, `nscratch`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `oacorrelate_u_f32`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `mode`, `out_std`, `nout_std`, `work`, `nwork`, `scratch`, `nscratch`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `circular_convolve_u`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `out_std`, `nout_std`, `work`, `nwork`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `circular_convolve_u_f32`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `out_std`, `nout_std`, `work`, `nwork`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `circular_correlate_u`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `out_std`, `nout_std`, `work`, `nwork`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `circular_correlate_u_f32`: `x`, `nx`, `k`, `nk`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `out_std`, `nout_std`, `work`, `nwork`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `wiener_deconvolve_u`: `y`, `ny`, `k`, `nk`, `snr`, `std_dev`, `nstd_dev`, `out_std`, `nout_std`, `work`, `nwork`, `scratch`, `nscratch`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `wiener_deconvolve_u_f32`: `y`, `ny`, `k`, `nk`, `snr`, `std_dev`, `nstd_dev`, `out_std`, `nout_std`, `work`, `nwork`, `scratch`, `nscratch`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `wiener_deconvolve_nsr_u`: `y`, `ny`, `k`, `nk`, `nsr`, `nnsr`, `std_dev`, `nstd_dev`, `out_std`, `nout_std`, `work`, `nwork`, `scratch`, `nscratch`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `wiener_deconvolve_nsr_u_f32`: `y`, `ny`, `k`, `nk`, `nsr`, `nnsr`, `std_dev`, `nstd_dev`, `out_std`, `nout_std`, `work`, `nwork`, `scratch`, `nscratch`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `tikhonov_lcurve_u`: `y`, `ny`, `k`, `nk`, `std_dev`, `nstd_dev`, `out_std`, `nout_std`, `work`, `nwork`, `scratch`, `nscratch`, `out`, `nout`, `lambda`. Result: status is thrown on failure; written count or helper scalar on success.
- `tikhonov_lcurve_u_f32`: `y`, `ny`, `k`, `nk`, `std_dev`, `nstd_dev`, `out_std`, `nout_std`, `work`, `nwork`, `scratch`, `nscratch`, `out`, `nout`, `lambda`. Result: status is thrown on failure; written count or helper scalar on success.
- `tikhonov_lcurve`: `y`, `ny`, `k`, `nk`, `scratch`, `nscratch`, `out`, `nout`, `lambda`. Result: status is thrown on failure; written count or helper scalar on success.
- `tikhonov_lcurve_f32`: `y`, `ny`, `k`, `nk`, `scratch`, `nscratch`, `out`, `nout`, `lambda`. Result: status is thrown on failure; written count or helper scalar on success.
- `tikhonov_gcv_u`: `y`, `ny`, `k`, `nk`, `lambda`, `std_dev`, `nstd_dev`, `work`, `nwork`, `scratch`, `nscratch`, `score`, `score_std`. Result: status is thrown on failure; written count or helper scalar on success.
- `tikhonov_gcv_u_f32`: `y`, `ny`, `k`, `nk`, `lambda`, `std_dev`, `nstd_dev`, `work`, `nwork`, `scratch`, `nscratch`, `score`, `score_std`. Result: status is thrown on failure; written count or helper scalar on success.
- `output_len_3d`: `shape`, `k_shape`, `mode`, `out`. Result: status is thrown on failure; written count or helper scalar on success.
- `output_len_3d_f32`: `shape`, `k_shape`, `mode`, `out`. Result: status is thrown on failure; written count or helper scalar on success.
- `u3_work_len`: `shape`, `k_shape`, `mode`, `out`. Result: status is thrown on failure; written count or helper scalar on success.
- `u3_work_len_f32`: `shape`, `k_shape`, `mode`, `out`. Result: status is thrown on failure; written count or helper scalar on success.
- `circular_convolve_3d`: `x`, `nx`, `shape`, `k`, `nk`, `k_shape`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `circular_convolve_3d_f32`: `x`, `nx`, `shape`, `k`, `nk`, `k_shape`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `convolve_3d`: `x`, `nx`, `shape`, `k`, `nk`, `k_shape`, `mode`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `convolve_3d_f32`: `x`, `nx`, `shape`, `k`, `nk`, `k_shape`, `mode`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `convolve_3d_u`: `x`, `nx`, `shape`, `k`, `nk`, `k_shape`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `mode`, `out_std`, `nout_std`, `work`, `nwork`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `convolve_3d_u_f32`: `x`, `nx`, `shape`, `k`, `nk`, `k_shape`, `std_dev`, `nstd_dev`, `std_dev_k`, `nstd_dev_k`, `mode`, `out_std`, `nout_std`, `work`, `nwork`, `out`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `exact_scratch_len`: `nx`, `nk`, `out`. Result: status is thrown on failure; written count or helper scalar on success.
- `convolve_exact`: `x`, `nx`, `k`, `nk`, `scratch`, `nscratch`, `out_lo`, `out_hi`, `nout`, `written`. Result: status is thrown on failure; written count or helper scalar on success.
- `error_kind`: `code`. Result: status is thrown on failure; written count or helper scalar on success.
- `error_kind_name`: `code`. Result: status is thrown on failure; written count or helper scalar on success.
- `version`: . Result: status is thrown on failure; written count or helper scalar on success.

```perl
my @out = (0) x 4;
my $r = Math::RiceMath::Conv::convolve([1, 2, 3], [1, 2], 0, \@out,
    {std_dev => 0.125});
printf "%g +/- %g\n", $r->{value}[0], $r->{std_dev}[0];
```


### `tikhonov_lcurve`

**In plain words:** Estimates a record before a known filter blurred it, and picks the smoothing strength itself. Use it when you have no good value for the strength.

**Purpose:** Call the C tikhonov_lcurve operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `tikhonov_lcurve_u`

**In plain words:** Does the same as `tikhonov_lcurve` and also tells you how uncertain each estimated sample is. Use it when each observation has a known uncertainty.

**Purpose:** Call the C tikhonov_lcurve_u operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `convolve_exact`

**In plain words:** Filters whole numbers with no rounding at all. Use it when every digit of the result matters.

**Purpose:** Call the C convolve_exact operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `exact_scratch_len`

**In plain words:** Tells you how much work space `convolve_exact` needs. Call it before you make the work buffer.

**Purpose:** Call the C exact_scratch_len operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `circular_convolve_3d`

**In plain words:** Filters a block of values whose opposite faces join. Use it for a repeating volume.

**Purpose:** Call the C circular_convolve_3d operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `convolve_3d`

**In plain words:** Filters a block of values in three directions. Use it for a volume of measurements.

**Purpose:** Call the C convolve_3d operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `convolve_3d_u`

**In plain words:** Does the same as `convolve_3d` and also tells you how uncertain each output is. Use it when each sample has a known uncertainty.

**Purpose:** Call the C convolve_3d_u operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `output_len_3d`

**In plain words:** Tells you how many values `convolve_3d` writes. Call it before you make the output buffer.

**Purpose:** Call the C output_len_3d operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

### `u3_work_len`

**In plain words:** Tells you how much work space `convolve_3d_u` needs. Call it before you make the work buffer.

**Purpose:** Call the C u3_work_len operation.

**Inputs:** See the explicit C argument list above; samples and their standard uncertainties share their unit, shapes and lengths are dimensionless.

**Result:** Output buffers and written count, or the length helper result. Exact outputs are signed 128-bit integers in two words; L-curve also returns lambda. Invalid arguments report their field.

## Technical notes

This part is for people who work on the module.

### Why this route

The dist does not port the mathematics again. It calls the C library of `capi/` (see [the C page](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md)) with FFI::Platypus, its only run-time dependency. Every Perl result has the same bits, codes and detail fields as the Rust core.

### Lint and tests

The gate (`tools/gate.sh`) has these Perl steps:

- `perl -c` on every file and `podchecker` on every module;
- `perlcritic` with `perl/.perlcriticrc` (severity 3);
- `perltidy` with `perl/.perltidyrc` (no change allowed);
- `prove -I perl/lib -r perl/t`, which needs FFI::Platypus and Test2::V0 (the step prints `SKIPPED` when one is missing).

A lint exception is written only as `## no critic (Policy::Name) -- reason`. The gate rejects a line without a named policy and a reason.
The test `perl/t/20-docs.t` keeps this document equal to the example. The test `perl/t/22-pages.t` runs every example of this page and compares its output with the page. The test `perl/t/21-dist.t` builds the dist in a temporary copy with `perl Makefile.PL`, `make distcheck` and `make dist`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
