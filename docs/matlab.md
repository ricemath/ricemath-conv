# MATLAB and Octave functions

## Status

The `ricemath.conv` functions are not published. They call the Rust core through
one MEX gateway linked to the C static library. Nothing is uploaded to File Exchange.
The Octave package is a local binary package for the platform and Octave ABI used to build it.

## Build with Octave

Run from the repository root with Rust, Python 3, Octave >= 8.0.0 and `mkoctfile` installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-conv-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_conv_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_conv_mex.mex
```

In Octave, use the checkout directly:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
eval(fileread('matlab/examples/example.m'));
```

Or build and install a package. The output folder must be outside the checkout:

```octave
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd(), 'target/matlab/ricemath_conv_mex.mex'));
pkg('install', '-local', archive);
rmpath('matlab/src', 'matlab/generated', 'target/matlab');
pkg('load', 'ricemath-conv');
```

`build_pkg` copies the source, wrappers, prebuilt MEX, DESCRIPTION, both licence
files and a generated INDEX into a temporary staging folder under its output folder.
It removes staging on success or failure and returns `ricemath-conv-0.1.0.tar.gz`.
The package installs without compiling; rebuild the MEX and archive for another platform.
The test uses a temporary `pkg prefix` and `pkg local_list`, loads the installed functions,
uninstalls, and removes its temporary folders with `onCleanup`.

## Build with MATLAB

Build the C static library as above, then run this in MATLAB from the repository root
(on a Unix platform with the corresponding system libraries):

```matlab-build
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_conv_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_conv_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

The gate does not run MATLAB: no MATLAB licence is available to it. MATLAB `checkcode`
is an owner step (D54). The Octave package installer is only for Octave; MATLAB uses `addpath`.

## API

Every table call returns `result`; every call also accepts `[result, err] = ...`.
Sample functions accept full real row or column vectors and return a column vector.
Complex, sparse and integer-class arrays are rejected. Scalar helpers broadcast compatible
real arrays and return the broadcast shape. Integer-valued parameters use floating arrays
containing finite integers in range. `mode`: 0 full, 1 same, 2 valid; `method`: 0 direct,
1 FFT, 2 overlap-add; `complex` and `finite` are flags 0 or 1.
`same` has the signal length; `valid` rejects a kernel longer than the signal.

With all `double` inputs the gateway calls the C export shown; if any input is `single`,
it calls the same export with `_f32` and returns `single`. `version` returns text.
Buffers and sample counts from C are managed by the gateway, so successful results have
no struct fields. Each row describes `result`; the shared error fields follow the table.

| C export (double; append `_f32` for single) | MATLAB call and arguments | Result |
|---|---|---|
| `rm_conv_choose_method` | `ricemath.conv.choose_method(nx, nk, complex, finite)` | Method code array, broadcast shape |
| `rm_conv_circular_convolve` | `ricemath.conv.circular_convolve(x, k)` | Sample column vector |
| `rm_conv_circular_convolve_2d` | `ricemath.conv.circular_convolve_2d(x, rows, k, k_rows)` | Sample column vector |
| `rm_conv_circular_correlate` | `ricemath.conv.circular_correlate(x, k)` | Sample column vector |
| `rm_conv_circular_correlate_2d` | `ricemath.conv.circular_correlate_2d(x, rows, k, k_rows)` | Sample column vector |
| `rm_conv_convolve` | `ricemath.conv.convolve(x, k, mode)` | Sample column vector |
| `rm_conv_convolve_auto` | `ricemath.conv.convolve_auto(x, k, mode)` | Sample column vector |
| `rm_conv_convolve_axis` | `ricemath.conv.convolve_axis(x, shape, axis, k, mode)` | Sample column vector |
| `rm_conv_convolve_batch` | `ricemath.conv.convolve_batch(x, lens, k, mode)` | Sample column vector |
| `rm_conv_correlate` | `ricemath.conv.correlate(x, k, mode)` | Sample column vector |
| `rm_conv_correlate_auto` | `ricemath.conv.correlate_auto(x, k, mode)` | Sample column vector |
| `rm_conv_correlate_axis` | `ricemath.conv.correlate_axis(x, shape, axis, k, mode)` | Sample column vector |
| `rm_conv_correlate_batch` | `ricemath.conv.correlate_batch(x, lens, k, mode)` | Sample column vector |
| `rm_conv_direct_fir` | `ricemath.conv.direct_fir(x, k)` | Sample column vector |
| `rm_conv_fft_len` | `ricemath.conv.fft_len(nx, nk)` | Length array, broadcast shape |
| `rm_conv_fft_scratch_len` | `ricemath.conv.fft_scratch_len(nx, nk)` | Length array, broadcast shape |
| `rm_conv_fftconvolve` | `ricemath.conv.fftconvolve(x, k, mode)` | Sample column vector |
| `rm_conv_fftcorrelate` | `ricemath.conv.fftcorrelate(x, k, mode)` | Sample column vector |
| `rm_conv_method_cost` | `ricemath.conv.method_cost(method, nx, nk, complex)` | Cost array, broadcast shape |
| `rm_conv_oa_block_len` | `ricemath.conv.oa_block_len(nx, nk)` | Length array, broadcast shape |
| `rm_conv_oa_scratch_len` | `ricemath.conv.oa_scratch_len(nx, nk)` | Length array, broadcast shape |
| `rm_conv_oaconvolve` | `ricemath.conv.oaconvolve(x, k, mode)` | Sample column vector |
| `rm_conv_oacorrelate` | `ricemath.conv.oacorrelate(x, k, mode)` | Sample column vector |
| `rm_conv_output_len` | `ricemath.conv.output_len(nx, nk, mode)` | Length array, broadcast shape |
| `rm_conv_overlap_save` | `ricemath.conv.overlap_save(x, k, block)` | Sample column vector |
| `rm_conv_richardson_lucy` | `ricemath.conv.richardson_lucy(y, k, iterations)` | Sample column vector |
| `rm_conv_stream_scratch_len` | `ricemath.conv.stream_scratch_len(nk, block)` | Length array, broadcast shape |
| `rm_conv_tikhonov_gcv` | `ricemath.conv.tikhonov_gcv(y, k, lambda)` | Selected regularization scalar |
| `rm_conv_version` | `ricemath.conv.version()` | Version text (no precision suffix) |
| `rm_conv_wiener_deconvolve` | `ricemath.conv.wiener_deconvolve(y, k, snr)` | Sample column vector |
| `rm_conv_wiener_deconvolve_nsr` | `ricemath.conv.wiener_deconvolve_nsr(y, k, nsr)` | Sample column vector |
| `rm_conv_wiener_scratch_len` | `ricemath.conv.wiener_scratch_len(ny)` | Length array, broadcast shape |

`x` is the signal and `k` the kernel; `y` is observed data for deconvolution.
`nx`, `nk`, `ny` are lengths; `block` is a stream block size. Streaming calls start with
zero history on each invocation; no stream state persists between calls.
`lens` gives the packed batch lengths. `shape` has two entries and `axis` is zero-based;
axis and 2-D calls take flattened row-major samples, with `rows` and `k_rows` giving
signal and kernel row counts. Reshape and transpose MATLAB matrices as needed for that layout.
`snr` is the scalar signal-to-noise ratio; `nsr` is the spectral noise-to-signal vector;
`lambda` is the candidate regularization vector for GCV, and `iterations` is the
Richardson-Lucy iteration count. Work buffers and FIR history are private.

One-output calls raise `ricemath:conv:<kind_name>` for C failures. Two-output calls return
`result = []` and an error struct for C failures, or `err = []` on success.
Shape, type, argument-count and integer-range validation errors still raise in both forms.
Identifiers include `ricemath:conv:invalid_input` and `ricemath:conv:no_value`; C kinds
also include `null_pointer`, `panic`, and `unknown_error`.

| Error field | Meaning |
|---|---|
| `status` | Full C status code, including argument position |
| `kind_name` | C kind name; the suffix of the exception identifier |
| `position` | Zero-based C argument position, or -1 when absent |
| `field`, `reason` | C detail text |
| `message` | Core display text: `invalid input <field>: <reason>` or `<kind>: <reason>` |
| `expected`, `found`, `index` | Optional uint64 values, only when set by C |
| `expected_value`, `found_value` | Optional double values, only when set by C |

The C helpers `rm_conv_error_kind` and `rm_conv_error_kind_name` are used internally
for error handling; they have no standalone MATLAB wrapper. See [c-api.md](c-api.md).

## Bits

The gateway passes samples to the same C functions as the other bindings. Native fixture
replay compares exact output bits in both precisions, including NaN cases, and checks
error codes and detail fields. Direct non-finite values stay local; FFT methods spread NaN
across the result, and automatic selection uses direct sums for non-finite inputs.
The wrapper accepts real samples only. Integer helper results are returned as floating values;
large integers may round when represented as double or single.

## Lint and tests

`nice -n 10 tools/gate.sh` checks generated wrappers with
`python3 -I tools/matlab/gen_mex.py --check`, runs `mh_style matlab/`, `mh_lint matlab/`
and `mh_metric --ci matlab/`, and lints the MEX C gateway with the available C tools.
Generated files must never be hand edited. MATLAB lint exceptions use only
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

The gate builds the MEX and native reference output, then runs every `test_*.m` through:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-conv-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_CONV_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

The `%!test` blocks in `test_docs.m` compare the example script and its output with this
page, detect an altered output line with a line-specific failure, and check every name
from the generator's `--list`. `test_pkg.m` builds, installs and exercises the package
in a child process with temporary package settings and verifies installed paths.

## Example

Run `matlab/examples/example.m` after adding the checkout paths above.
Its fixed `%.12g` output uses test numbers, not measured data.

```matlab
% Typical real-valued calls through the MEX gateway.
% Copyright (c) 2026 Kevin J. Rice

fprintf('version %s\n', ricemath.conv.version());
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.convolve(x, k, 0);
fprintf('convolve:');
fprintf(' %.12g', y);
fprintf('\n');
y = ricemath.conv.fftconvolve(x, k, 1);
fprintf('fftconvolve same:');
fprintf(' %.12g', y);
fprintf('\n');
y = ricemath.conv.circular_correlate(x, k);
fprintf('circular_correlate:');
fprintf(' %.12g', y);
fprintf('\n');
y = ricemath.conv.direct_fir(single(x), single(k));
fprintf('direct_fir single:');
fprintf(' %.12g', y);
fprintf('\n');
[result, err] = ricemath.conv.output_len(2, 1, 9);
assert(isempty(result));
fprintf('output_len status %.12g: %s\n', err.status, err.message);
```

<!-- expected output of matlab/examples/example.m -->
```text
version 0.1.0
convolve: 0.5 1.25 2 2.75 1
fftconvolve same: 0.5 1.25 2 2.75
circular_correlate: 1 1.75 2.5 2.25
direct_fir single: 0.5 1.25 2 2.75 1
output_len status 769: invalid input mode: must be 0, 1 or 2
```
