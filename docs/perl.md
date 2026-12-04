# Perl

## Status

The dist `perl/` (module `Math::RiceMath::Conv`, version `0.1.0`) is not on CPAN and is not published.
Use it from this checkout.

## Why this route

The dist does not port the mathematics again. It calls the C library of `capi/` (see [c-api.md](c-api.md)) with
FFI::Platypus, its only runtime dependency. Every Perl result has the same bits, codes and detail fields as the Rust core.

## Setup

1. Build the C library: `cargo build --release -p ricemath-conv-capi`. This makes `target/release/libricemath_conv_capi.so`.
2. Install FFI::Platypus (2.00 or newer). The tests also need Test2::V0.
3. Run a script with `perl -Iperl/lib script.pl`.
4. To use another library file, set the variable `RICEMATH_CONV_LIB` to its path.
   A missing library throws `Math::RiceMath::Conv::Error::LibraryNotFound`.

## API

Import the names you need: `use Math::RiceMath::Conv qw(convolve);`.
Each function has an `_f32` twin with the same arguments that works on `float`.
List arguments (`x`, `y`, `k`, `nsr`, `out`, `scratch`, `history`, `lens`, `shape`, `lane`) are array references.
`out` is sized by the caller (its length is the capacity) and replaced by the result.
`scratch` counts complex cells, except for `richardson_lucy`, which counts real cells.
Modes: 0 full, 1 same, 2 valid. Methods: 0 direct, 1 FFT, 2 overlap-add.
A function that writes samples returns the written count; the other functions return one scalar.

| Function (and `_f32` twin) | Arguments | Result |
|---|---|---|
| `output_len`, `output_len_f32` | nx, nk, mode | length of the output |
| `fft_len`, `fft_len_f32` | nx, nk | FFT length |
| `fft_scratch_len`, `fft_scratch_len_f32` | nx, nk | scratch cells for the FFT method |
| `oa_block_len`, `oa_block_len_f32` | nx, nk | overlap-add block length |
| `oa_scratch_len`, `oa_scratch_len_f32` | nx, nk | scratch cells for overlap-add |
| `stream_scratch_len`, `stream_scratch_len_f32` | nk, block | scratch cells for streaming |
| `wiener_scratch_len`, `wiener_scratch_len_f32` | ny | scratch cells for Wiener |
| `circular_convolve`, `circular_convolve_f32` | x, k, out | written count |
| `circular_correlate`, `circular_correlate_f32` | x, k, out | written count |
| `circular_convolve_2d`, `circular_convolve_2d_f32` | x, rows, k, k_rows, out | written count |
| `circular_correlate_2d`, `circular_correlate_2d_f32` | x, rows, k, k_rows, out | written count |
| `convolve`, `convolve_f32` | x, k, mode, out | written count |
| `correlate`, `correlate_f32` | x, k, mode, out | written count |
| `fftconvolve`, `fftconvolve_f32` | x, k, mode, out, scratch | written count |
| `fftcorrelate`, `fftcorrelate_f32` | x, k, mode, out, scratch | written count |
| `method_cost`, `method_cost_f32` | method, nx, nk, complex | operation cost |
| `choose_method`, `choose_method_f32` | nx, nk, complex, finite | method code |
| `oaconvolve`, `oaconvolve_f32` | x, k, mode, out, scratch | written count |
| `oacorrelate`, `oacorrelate_f32` | x, k, mode, out, scratch | written count |
| `convolve_auto`, `convolve_auto_f32` | x, k, mode, out, scratch | written count |
| `correlate_auto`, `correlate_auto_f32` | x, k, mode, out, scratch | written count |
| `convolve_batch`, `convolve_batch_f32` | x, lens, k, mode, out, scratch | written count |
| `correlate_batch`, `correlate_batch_f32` | x, lens, k, mode, out, scratch | written count |
| `convolve_axis`, `convolve_axis_f32` | x, shape, axis, k, mode, out, scratch, lane | written count |
| `correlate_axis`, `correlate_axis_f32` | x, shape, axis, k, mode, out, scratch, lane | written count |
| `overlap_save`, `overlap_save_f32` | x, k, block, out, scratch, history | written count |
| `direct_fir`, `direct_fir_f32` | x, k, out, history | written count |
| `wiener_deconvolve`, `wiener_deconvolve_f32` | y, k, snr, out, scratch | written count |
| `wiener_deconvolve_nsr`, `wiener_deconvolve_nsr_f32` | y, k, nsr, out, scratch | written count |
| `tikhonov_gcv`, `tikhonov_gcv_f32` | y, k, lambda, scratch | the GCV value |
| `richardson_lucy`, `richardson_lucy_f32` | y, k, iterations, out, scratch | written count |

## Errors

A non-zero C code throws an object of a subclass of `Math::RiceMath::Conv::Error`:
`InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
Catch it with `eval` and test it with `->isa('Math::RiceMath::Conv::Error')`.
The object stringifies to its message and has the accessors `status`, `kind`, `kind_name`, `field`, `reason`,
`position`, `expected`, `found`, `index`, `expected_value` and `found_value`.
A number field that the C detail does not set is `undef`.
A call with a wrong number of arguments dies with a plain `croak` text.

## Lint and tests

The gate (`tools/gate.sh`) has these Perl steps:

- `perl -c` on every file and `podchecker` on every module;
- `perlcritic` with `perl/.perlcriticrc` (severity 3);
- `perltidy` with `perl/.perltidyrc` (no change allowed);
- `prove -I perl/lib -r perl/t`, which needs FFI::Platypus and Test2::V0 (the step prints `SKIPPED` when one is missing).

A lint exception is written only as `## no critic (Policy::Name) -- reason`. The gate rejects a line without a named policy and a reason.
The test `perl/t/20-docs.t` keeps this document equal to the example; `perl/t/21-dist.t` builds the dist in a temporary copy
with `perl Makefile.PL`, `make distcheck` and `make dist`.

## Example

The script `perl/examples/example.pl`:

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

Run it with `RICEMATH_CONV_LIB=target/release/libricemath_conv_capi.so perl -Iperl/lib perl/examples/example.pl`.

<!-- expected output of perl/examples/example.pl -->
```text
output_len: 5
convolve: 0 1 2.5 4 1.5
correlate valid: 3 5
circular_convolve: 5 3 5 7
convolve_f32: 0 1 2.5 4 1.5
caught Math::RiceMath::Conv::Error
```
