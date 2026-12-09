# ricemath-conv

This crate calculates one-dimensional discrete convolution, correlation and Wiener deconvolution.
It is for Rust users who process scientific and engineering signals.
It uses direct sums, the Cooley–Tukey radix-2 FFT, overlap-add or streaming overlap-save.
A deterministic cost model can choose the method for you.

- `no_std`: set `default-features = false` to use it without the standard library.
- No allocation: you supply the output, scratch and history buffers.
- No unsafe code (`#![forbid(unsafe_code)]`).
- Samples are `f32`, `f64`, `Complex<f32>` or `Complex<f64>`.
- Same bits on every platform: all floating-point math beyond plain arithmetic uses `libm`.
- Linear modes `full`, `same` and `valid`, and circular convolution and correlation.
- Scope is 1-D. See [PLAN.md](PLAN.md) for decisions and later work.

## Install

```sh
cargo add ricemath-conv
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-conv = "0.1"
```

For `no_std`, use `ricemath-conv = { version = "0.1", default-features = false }`.
The package is `ricemath-conv`. Rust code imports it as `ricemath_conv`.

## Example

Apply a smoothing kernel with direct sums. These are test numbers, not physical measurements.
Put the example body in a function that returns `Result<(), Box<dyn std::error::Error>>`.

```rust
use ricemath_conv::{Mode, convolve, output_len};
let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
let k = [0.25, 0.5, 0.25];
let mut out = [0.0; 6];
let n = output_len(x.len(), k.len(), Mode::Same)?;
let written = convolve(&x, &k, Mode::Same, &mut out)?;
assert_eq!(written, n);
let expected = [1.5_f64, 2.75, 4.0, 5.75, 6.25, 4.75];
assert_eq!(out.map(f64::to_bits), expected.map(f64::to_bits));
assert_eq!(n, x.len());
```

## What you can calculate

- [Convolve and correlate signals](docs/guide/convolve-and-correlate-signals.md): direct sums, FFT, overlap-add, automatic method choice; `full`, `same`, `valid` modes.
- [Convolve and correlate periodic signals](docs/guide/convolve-and-correlate-periodic-signals.md): circular sums with a zero-padded kernel.
- [Stream convolution with overlap-save](docs/guide/stream-convolution-with-overlap-save.md): caller-owned history and scratch.
- [Recover a signal with Wiener deconvolution](docs/guide/recover-signal-with-wiener-deconvolution.md): circular blur with a constant signal-to-noise ratio.
- [Choose a convolution method and size buffers](docs/guide/choose-convolution-method-and-size-buffers.md): deterministic costs and checked length helpers.

See the [guide index](docs/guide/index.md) for a "Which function do I need?" map.

### Stream a signal and let the crate choose the method

Stream a signal through `OverlapSave` in blocks (test numbers: a 2-tap average, blocks of 4):

```rust
use ricemath_conv::{Complex, OverlapSave, stream_scratch_len};

let k = [0.5_f64, 0.5];
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), 4).unwrap()];
let mut history = [0.0_f64; 1];
let mut os = OverlapSave::new(&k, 4, &mut scratch, &mut history).unwrap();
let mut y = [0.0_f64; 9];
let mut n = 0;
for block in x.chunks(4) {
    n += os.process(block, &mut y[n..]).unwrap();
}
n += os.flush(&mut y[n..]).unwrap();
assert_eq!(n, 9);
let want = [0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 4.0];
assert!(y.iter().zip(&want).all(|(a, b)| (a - b).abs() < 1e-14));
```

Let `convolve_auto` choose the method (test numbers as in the example):

```rust
use ricemath_conv::{Complex, Mode, convolve_auto, fft_scratch_len};

let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
let k = [0.25, 0.5, 0.25];
let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len(), k.len()).unwrap()];
let mut y = [0.0; 6];
assert_eq!(
    convolve_auto(&x, &k, Mode::Same, &mut y, &mut scratch),
    Ok(6)
);
assert!(
    y.iter()
        .zip(&[1.5, 2.75, 4.0, 5.75, 6.25, 4.75])
        .all(|(a, b)| (a - b).abs() < 1e-14)
);
```

Release 0.1 is 1-D only. Version 0.2 will add N-d convolution, batches and the exact integer (NTT) path.
It will also add Tikhonov and Richardson-Lucy deconvolution (`PLAN.md`, section "Later").

## Error of each function

| Function | Gives | Domain | Method | Largest route O error f64 / f32 (units of eps * scale) | Bound |
|---|---|---|---|---|---|
| `convolve` | linear convolution, modes full, same, valid | x, k not empty; valid needs k.len() <= x.len() | direct sums | 3.01e0 / 4.05e0 | elementwise |
| `correlate` | linear correlation, same modes | as convolve | direct sums | 1.01e0 / 1.20e0 | elementwise |
| `fftconvolve` | linear convolution by one FFT | as convolve; scratch >= fft_scratch_len | one radix-2 FFT, zero padded | 6.11e-1 / 6.20e-1 | norm |
| `fftcorrelate` | linear correlation by one FFT | as fftconvolve | one radix-2 FFT, zero padded | 2.39e-1 / 2.09e-1 | norm |
| `circular_convolve` | circular convolution of length x.len() | x not empty; 1 <= k.len() <= x.len() | direct sums, kernel zero padded | 9.42e-1 / 6.48e-1 | elementwise |
| `circular_correlate` | circular correlation of length x.len() | as circular_convolve | direct sums, kernel zero padded | 7.21e-1 / 7.83e-1 | elementwise |
| `oaconvolve` | linear convolution by overlap-add | as fftconvolve; scratch >= oa_scratch_len | FFT blocks, overlap-add | 2.12e-1 / 2.38e-1 | norm |
| `oacorrelate` | linear correlation by overlap-add | as oaconvolve | FFT blocks, overlap-add | 2.39e-1 / 2.17e-1 | norm |
| `overlap_save` | one-shot streaming convolution | k not empty; block >= 1; history.len() = k.len() - 1 | FFT blocks, overlap-save | 1.95e-1 / 3.48e-1 | norm |
| `convolve_auto` | convolution with the method of the cost model | as fftconvolve | least cost of direct, FFT, overlap-add | 3.01e0 / 4.05e0 | elementwise (norm on FFT rows) |
| `correlate_auto` | correlation with the method of the cost model | as fftconvolve | least cost of direct, FFT, overlap-add | 1.01e0 / 1.20e0 | elementwise (norm on FFT rows) |
| `method_cost` | cost of a method in real operations | nx, nk >= 1; saturates at usize::MAX | stated cost model (G8) | exact | exact |
| `choose_method` | the method of least cost | nx, nk >= 1; direct if input not finite | least cost, ties to the first | exact | exact |
| `wiener_deconvolve` | Wiener deconvolution at a given SNR | y.len() a power of two; k.len() <= y.len(); snr finite > 0 | DFT quotient Y conj(K) / (abs(K)^2 + 1/snr) | 1.11e-1 / 1.96e-1 | norm |
| `output_len` | output length of a mode | nx, nk >= 1; valid needs nk <= nx | checked usize arithmetic | exact | exact |
| `fft_len` | FFT length | nx, nk >= 1 | next power of two >= nx + nk - 1 | exact | exact |
| `fft_scratch_len` | scratch length of the FFT method | nx, nk >= 1 | 2 L + L / 2 | exact | exact |
| `oa_block_len` | FFT length of overlap-add | nx, nk >= 1 | checked usize arithmetic | exact | exact |
| `oa_scratch_len` | scratch length of overlap-add | nx, nk >= 1 | checked usize arithmetic | exact | exact |
| `stream_scratch_len` | scratch length of OverlapSave | nk, block >= 1 | checked usize arithmetic | exact | exact |
| `wiener_scratch_len` | scratch length of Wiener | n a power of two | checked usize arithmetic | exact | exact |
| `OverlapSave` | streaming overlap-save object (`new`, `process`, `flush`) | as `overlap_save` | FFT blocks, overlap-save | 1.95e-1 / 3.48e-1 | norm |

The errors are the largest route O error of `docs/validation-report.json` (mpmath at 50 digits), in
units of `eps * scale`; the fixture bound of each row is a small factor of that unit. `exact` means
the result is an integer and equals the oracle. The bound kind is elementwise (`sum |k| |x|` of each
output) or norm (about `eps log2(L) ||x|| ||k||`).

## Find a function

All functions below are re-exported by [the crate root](src/lib.rs).
Each returns `Result<…, Error>`. Signal operations write `out[..n]` and return `n` in samples.
Let `U` be the signal sample unit and `V` the kernel coefficient unit: convolution and correlation outputs have unit `U·V`.
There is no sample-spacing factor; multiply by the spacing yourself when approximating a continuous convolution integral.
Lengths count samples, scratch lengths count `Complex` elements (not bytes), and operation costs are dimensionless counts.

| Function | Returns / writes (units) | Main inputs (units) | Note |
|---|---|---|---|
| `convolve` | `n` samples; convolution (`U·V`) | `x` (`U`), `k` (`V`), mode, output | Direct sums; no scratch. |
| `correlate` | `n` samples; correlation (`U·V`) | `x` (`U`), `k` (`V`), mode, output | Reversed conjugate kernel. |
| `fftconvolve` | `n` samples; convolution (`U·V`) | `x` (`U`), `k` (`V`), mode, output, scratch | Zero-padded radix-2 FFT. |
| `fftcorrelate` | `n` samples; correlation (`U·V`) | `x` (`U`), `k` (`V`), mode, output, scratch | FFT with reversed conjugate kernel. |
| `oaconvolve` | `n` samples; convolution (`U·V`) | `x` (`U`), `k` (`V`), mode, output, scratch | FFT overlap-add. |
| `oacorrelate` | `n` samples; correlation (`U·V`) | `x` (`U`), `k` (`V`), mode, output, scratch | Overlap-add with reversed conjugate kernel. |
| `convolve_auto` | `n` samples; convolution (`U·V`) | `x` (`U`), `k` (`V`), mode, output, scratch | Chooses direct, FFT or overlap-add. |
| `correlate_auto` | `n` samples; correlation (`U·V`) | `x` (`U`), `k` (`V`), mode, output, scratch | Same deterministic cost model. |
| `circular_convolve` | `x.len()` samples; circular convolution (`U·V`) | `x` (`U`), `k` (`V`), output | Direct sums; kernel no longer than signal. |
| `circular_correlate` | `x.len()` samples; circular correlation (`U·V`) | `x` (`U`), `k` (`V`), output | Conjugated kernel, circular lags. |
| `overlap_save` | `nx + nk - 1` samples; convolution (`U·V`) | `x` (`U`), `k` (`V`), block (samples), output, scratch, history | One-shot full convolution. |
| `wiener_deconvolve` | `y.len()` samples; estimated signal (`U`) | `y` (`U`), dimensionless `k`, dimensionless `snr`, output, scratch | Regularized circular inverse; constant positive SNR. |
| `method_cost` | Estimated real-operation count | method, `nx`, `nk` (samples), complex flag | Saturates at `usize::MAX`; no measured timings. |
| `choose_method` | `Method` (dimensionless enum) | `nx`, `nk` (samples), complex and finite flags | Least modeled cost; non-finite selects direct. |
| `output_len` | Output length (samples) | `nx`, `nk` (samples), mode | Full, same or valid window. |
| `fft_len` | FFT length (samples) | `nx`, `nk` (samples) | Power of two covering full convolution. |
| `fft_scratch_len` | Scratch length (complex elements) | `nx`, `nk` (samples) | For FFT and auto, even if auto chooses direct. |
| `oa_block_len` | Overlap-add FFT length (samples) | `nx`, `nk` (samples) | Each block holds `N - nk + 1` signal samples. |
| `oa_scratch_len` | Scratch length (complex elements) | `nx`, `nk` (samples) | For overlap-add convolution and correlation. |
| `stream_scratch_len` | Scratch length (complex elements) | `nk`, block (samples) | For overlap-save object and one-shot call. |
| `wiener_scratch_len` | Scratch length (complex elements) | `ny` (samples) | Requires a nonzero power-of-two signal length. |

For repeated blocks, use the root type `OverlapSave`: `new` borrows scratch and history,
`process` writes one output per input sample, and `flush` writes the `nk - 1` tail samples and resets history.
`Complex`, `Float`, `Sample`, `Mode`, `Method`, `Error` and `VERSION` are also available at the root.

## Handle errors and choose sample types

`Error::InvalidInput { name, reason }` identifies an empty input, a short output or scratch slice,
or a parameter outside its domain. `Error::NoValue { reason }` reports lengths that cannot fit in `usize`.
Checks precede writes to output. A modeled operation count that overflows saturates instead of returning an error.

- Linear methods require nonempty `x` and `k`. `Mode::Full` writes `nx + nk - 1` samples; `Mode::Same` writes `nx`, starting at full index `(nk - 1) / 2`; `Mode::Valid` writes `nx - nk + 1` and rejects `nk > nx` as input `k`. Length helpers name the corresponding argument `nk`.
- Circular methods require `1 <= nk <= nx` and write `nx` samples.
- Overlap-save requires block size at least one, history length exactly `nk - 1` and sufficient scratch. Object `process` accepts between one and `block` samples; `flush` needs `nk - 1` output slots.
- Wiener deconvolution requires nonempty, power-of-two `y`, `1 <= nk <= ny`, finite `snr > 0`, and sufficient output and scratch. It assumes a circular blur.

Direct and circular sums keep non-finite effects local to terms that use them.
FFT and overlap-add methods write NaN to every output if any input sample is non-finite.
Auto selects direct for such inputs but still requires `fft_scratch_len` scratch.
Overlap-save and Wiener do not reject non-finite samples. Results are not checked for arithmetic overflow.

Use `f32`, `f64`, `Complex<f32>` or `Complex<f64>` consistently for signal, kernel and output;
scratch uses `Complex` of the corresponding real type. The library allocates nothing: callers supply buffers.
For `no_std`, set `default-features = false` on the dependency. Floating-point math beyond plain arithmetic uses `libm`.

## Accuracy and validation

[The validation report](docs/validation-report.json) records 3,395 fixture rows, including 261 expected-error rows and 1,436 route-X comparisons; 1,991 rows check exact lengths and cost/choice results.
Route O uses mpmath direct sums at 50 digits, or Wiener DFT sums at 60 digits; route S cross-checks with exact rational sums or the Wiener normal equation.
Route X compares retained results from SciPy signal operations or NumPy FFT operations; route P checks identities and other properties in the Rust tests and is not counted in this report.
Direct sums use per-output elementwise bounds; FFT methods use norm bounds. Report `worst` is error in units of `eps * scale + tiny`, before the row's tolerance factor, not a relative-error percentage.
Bounds and scales are specified in [PLAN.md](PLAN.md) and [the specs](spec/); agreement covers these test cases, and the cost model is not a speed measurement.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathconv`).
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over this crate (`capi/`, 65 functions, static and shared, with a header).
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly binding with an ES module wrapper (`wasm/`, 31 functions).
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).
Install for JavaScript: `npm install @ricemath/conv`. The package is on npm at https://www.npmjs.com/package/@ricemath/conv; see [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `conv`, standard library only).
Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Conv`, FFI::Platypus).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in for Excel over the WebAssembly binding.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

- [Excel add-in](docs/excel.md)

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows desktop.
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (one MEX gateway).
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

[The specs](spec/) record every citation as `read: none`, with `locator: missing`:

- Oppenheim and Schafer, *Discrete-Time Signal Processing*: discrete convolution and correlation.
- Cooley and Tukey (1965): radix-2 decimation-in-time FFT; textbook zero-padding convolution, overlap-add and overlap-save.
- Higham, *Accuracy and Stability of Numerical Algorithms*: sum-of-products and FFT rounding bounds.
- Gonzalez and Woods, *Digital Image Processing*: Wiener deconvolution with constant noise-to-signal ratio.
- SciPy `signal.convolve`: `full`, `same`, `valid` rules from observed package outputs; textbook operation counts supply the crate's stated cost model.
- Textbook linear and FFT-convolution lengths: derived from definitions, with no source text read.

[PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE) record oracle packages and licences; no convolution or FFT library source was read or copied.
Licence: **MIT OR Apache-2.0**, as declared in `Cargo.toml`; see [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
