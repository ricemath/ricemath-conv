# ricemath-conv

Compute one-dimensional discrete convolution, correlation and Wiener deconvolution in Rust for scientific and engineering signals, using direct sums, the Cooley–Tukey radix-2 FFT, overlap-add or streaming overlap-save.

## What you can compute

- [Convolve and correlate signals](docs/guide/convolve-and-correlate-signals.md): direct sums, FFT, overlap-add, automatic method choice; `full`, `same`, `valid` modes.
- [Convolve and correlate periodic signals](docs/guide/convolve-and-correlate-periodic-signals.md): circular sums with a zero-padded kernel.
- [Stream convolution with overlap-save](docs/guide/stream-convolution-with-overlap-save.md): caller-owned history and scratch.
- [Recover a signal with Wiener deconvolution](docs/guide/recover-signal-with-wiener-deconvolution.md): circular blur with a constant signal-to-noise ratio.
- [Choose a convolution method and size buffers](docs/guide/choose-convolution-method-and-size-buffers.md): deterministic costs and checked length helpers.

These guide paths are reserved for the following documentation rows; the pages are not present yet.
The function index below covers the implemented API. Scope is 1-D; see [PLAN.md](PLAN.md) for decisions and later work.

## Install and convolve a signal

The package is `ricemath-conv`; Rust imports use `ricemath_conv`.
This checkout is version `0.0.0`, unpublished, with `publish = false`.
After cloning it, add this local dependency to your application's `Cargo.toml`, adjusting the path:

```toml
[dependencies]
ricemath-conv = { path = "../ricemath-conv-rust" }
```

Apply a smoothing kernel with direct sums. These are test numbers, not physical measurements.
The example body belongs in a function returning `Result<(), Box<dyn std::error::Error>>`.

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
