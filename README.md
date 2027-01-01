# ricemath-conv

**Languages:** [Rust](https://github.com/ricemath/ricemath-conv/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conv/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conv/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conv/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conv/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conv/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conv/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conv/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conv/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conv/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conv/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conv/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conv/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conv/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conv/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conv/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conv/blob/main/vb/README.md)

This library helps a program work with a list of measurements.
It can smooth sudden changes in the list.
It can find where a known pattern best matches the measurements.
It can also estimate the original measurements after a known effect has spread them out.
For example, a program can smooth a room temperature record to make a daily trend easier to see.
People who write measurement, sound, and control programs can use it.

This crate calculates discrete convolution, correlation, FFT filtering, smoothing, resampling, baseline correction, peak finding and deconvolution.
It is for Rust users who process scientific and engineering signals.
It uses direct sums, the Cooley–Tukey radix-2 FFT, overlap-add or streaming overlap-save.
A deterministic cost model can choose the method for you.

- `no_std`: set `default-features = false` to use it without the standard library.
- No allocation: you supply the output, scratch and history buffers.
- No unsafe code (`#![forbid(unsafe_code)]`) unless you turn on the optional feature `simd`.
- `simd` is optional and gives the same digits: AVX2 (x86-64) and NEON (ARM64) kernels make `convolve` and `correlate` faster for `f64` and `f32`, and the FFT stages of the FFT methods too (1.4 to 1.6 times as fast on AVX2). Other functions and complex samples are not changed.
- Samples are `f32`, `f64`, `Complex<f32>` or `Complex<f64>`.
- Same bits on every platform for numbers, zeros and infinities: all floating-point math beyond plain arithmetic uses `libm`. Whether a result is NaN is the same on every platform too. The sign and payload bits of a NaN are not part of this claim and can differ.
- Linear modes `full`, `same` and `valid`, and circular convolution and correlation.
- Scope is signals in one dimension, with helpers for batches and for grids.

## Install

For Perl, install `Math::RiceMath::Conv` with `cpanm Math::RiceMath::Conv`. See the [Perl install guide](docs/perl.md).

Run this command in your project:

```sh
cargo add ricemath-conv
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-conv = "0.1"
```

For `no_std`, use `ricemath-conv = { version = "0.1", default-features = false }`.

- Supported Rust version: 1.85 or newer (Rust edition 2024).
- Supported platforms: every platform that Rust supports, with or without the standard library.

The package is `ricemath-conv`. Rust code imports it as `ricemath_conv`:

```rust
use ricemath_conv::{Mode, convolve};
```

### Go

For Go, run `go get ricemath.com/conv@latest`. The reference is at https://pkg.go.dev/ricemath.com/conv.

### Ada

The Ada crate is not in the Alire index yet. Build it from a copy of this repository: see the steps in [docs/ada.md](docs/ada.md).

## Quick start

The first program filters a signal with a smoothing kernel. These are test numbers, not physical measurements.
Each example in this page also works as the body of a function that returns `Result<(), ricemath_conv::Error>`.

```rust
use ricemath_conv::{Mode, convolve, output_len};

fn main() -> Result<(), ricemath_conv::Error> {
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25, 0.5, 0.25];
    let mut out = [0.0; 6];
    let n = output_len(x.len(), k.len(), Mode::Same)?;
    let written = convolve(&x, &k, Mode::Same, &mut out)?;
    assert_eq!(written, n);
    println!("{n} {out:?}");
    Ok(())
}
```

The program prints:

```text
6 [1.5, 2.75, 4.0, 5.75, 6.25, 4.75]
```

The second program gives an error, because the signal is empty:

```rust
use ricemath_conv::{Mode, convolve};

fn main() {
    let x: [f64; 0] = [];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0; 6];
    match convolve(&x, &k, Mode::Same, &mut out) {
        Ok(n) => println!("wrote {n} samples"),
        Err(error) => println!("error: {error}"),
    }
}
```

The program prints:

```text
error: invalid input x: must not be empty
```

More help for each task is in these guides:

- [Convolve and correlate signals](https://github.com/ricemath/ricemath-conv/blob/main/docs/guide/convolve-and-correlate-signals.md): direct sums, FFT, overlap-add, automatic method choice; `full`, `same`, `valid` modes.
- [Convolve and correlate periodic signals](https://github.com/ricemath/ricemath-conv/blob/main/docs/guide/convolve-and-correlate-periodic-signals.md): circular sums with a zero-padded kernel.
- [Stream convolution with overlap-save](https://github.com/ricemath/ricemath-conv/blob/main/docs/guide/stream-convolution-with-overlap-save.md): caller-owned history and scratch.
- [Recover a signal with Wiener deconvolution](https://github.com/ricemath/ricemath-conv/blob/main/docs/guide/recover-signal-with-wiener-deconvolution.md): circular blur with a constant signal-to-noise ratio.
- [Choose a convolution method and size buffers](https://github.com/ricemath/ricemath-conv/blob/main/docs/guide/choose-convolution-method-and-size-buffers.md): deterministic costs and checked length helpers.
- [Numbers with an uncertainty](https://github.com/ricemath/ricemath-conv/blob/main/docs/guide/numbers-with-an-uncertainty.md): the `_u` calls, `std_dev`, and a plain and an uncertain call side by side.

See the [guide index](https://github.com/ricemath/ricemath-conv/blob/main/docs/guide/index.md) for a "Which function do I need?" map.

Worked examples from daily work, with units and results: [Worked examples](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/examples.md).

## Functions

All functions are in [the crate](https://github.com/ricemath/ricemath-conv/blob/main/src/lib.rs). Most are also at the crate root.
The functions of the `auto`, `circular`, `stream` and `wiener` modules are called with the module name, as the examples show.
Signal operations write `out[..n]` and return `n` in samples.
Let `U` be the signal sample unit and `V` the kernel coefficient unit: convolution and correlation outputs have unit `U·V`.
There is no sample-spacing factor; multiply by the spacing yourself when approximating a continuous convolution integral.
Lengths count samples, scratch lengths count `Complex` elements (not bytes), and operation costs are dimensionless counts.
Every function works with `f32` and `f64` (and with `Complex<f32>` and `Complex<f64>` where a sample type is a parameter `S`).

**Number types.** Each function `name` takes `f64` numbers. `name_f32` takes `f32` numbers and rounds its result one time to `f32`. `name_u` takes measured numbers, each with its uncertainty, and returns the uncertainty with the result. `name_ratio` takes integers and exact ratios, and rounds each ratio one time to `f64` before it gives the result of the plain form. The ratio result is exact when every input is an integer that `f64` holds and the plain result is a value that `f64` holds. An integer that `f64` cannot hold, such as `9007199254740993_i64`, is an error in `name_ratio`; it is not rounded. A denominator of 0 is also an error. The file `docs/number-forms.tsv` has the list of the forms of each function.

One example of each form, with its output: `noise_std(&[1.0, 3.0])` gives `1.4142135623730951`; `noise_std(&[1.0_f32, 3.0])` gives `1.4142135`; `noise_std_ratio(&[1_i64, 3], work)` gives `1.4142135623730951`, where `work` is a list of `f64` with a place for each input.

For repeated blocks, use the type `OverlapSave`: `new` borrows scratch and history,
`process` writes one output per input sample, and `flush` writes the `nk - 1` tail samples and resets history.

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
| [`OverlapSave::new`](#overlapsavenew) | Starts a filter that keeps earlier samples between calls. |
| [`OverlapSave::process`](#overlapsaveprocess) | Filters the next group of measurements. |
| [`OverlapSave::flush`](#overlapsaveflush) | Returns the filter results that remain after the last input. |
| [`DirectFir::new`](#directfirnew) | Starts a filter that can return each new result at once. |
| [`DirectFir::process`](#directfirprocess) | Filters the next group of measurements. |
| [`DirectFir::flush`](#directfirflush) | Returns the filter results that remain after the last input. |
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
| [`Complex::new`](#complexnew) | Makes a number with two parts. |
| [`Complex::conj`](#complexconj) | Changes the direction of the imaginary part. |
| [`Complex::scale`](#complexscale) | Changes the size of a complex sample by a real factor. |
| [`Complex::norm_sqr`](#complexnorm_sqr) | Tells you the squared size of a complex number. |
| [`Complex::abs`](#complexabs) | Tells you the size of a complex number without its direction. |
| [`Complex::is_finite`](#complexis_finite) | Checks whether both parts can describe finite measurements. |
| [`Float::from_f64`](#floatfrom_f64) | Converts a value to the real number type you need. |
| [`Float::to_f64`](#floatto_f64) | Converts a real sample to the wider real type. |
| [`Float::abs`](#floatabs) | Tells you the size of a real value without its sign. |
| [`Float::sqrt`](#floatsqrt) | Tells you which nonnegative size has a given square. |
| [`Float::hypot`](#floathypot) | Tells you the distance from two perpendicular changes. |
| [`Float::is_finite`](#floatis_finite) | Checks whether a real value can describe a finite measurement. |
| [`Sample::conj`](#sampleconj) | Gets the conjugate of a sample without choosing a real or complex path. |
| [`Sample::to_complex`](#sampleto_complex) | Gives any sample a complex form. |
| [`Sample::from_complex`](#samplefrom_complex) | Gets a sample from a complex value. |
| [`Sample::scale`](#samplescale) | Changes the size of a real or complex sample. |
| [`Sample::modulus`](#samplemodulus) | Tells you the size of a sample of either kind. |
| [`Sample::is_finite`](#sampleis_finite) | Checks all parts of a sample for finite values. |

### `convolve`

- **In plain words:** Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.

- **Call:**

```rust
pub fn convolve<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: at least one weight; sample values are not restricted.
  - `mode`: type `Mode`; unit none. `Full`, `Same`, or `Valid`. Limits: `Valid` needs `k.len() <= x.len()`.
  - `out`: type `&mut [S]`; unit `U·V`. Output space in `U·V`. Limits: at least `output_len(x.len(), k.len(), mode)` samples.

- **Result:** `Result<usize, Error>`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Types used:** `Mode` selects the part of the result. `Mode::Full` keeps all outputs, `Mode::Same` keeps as many outputs as the signal has, and `Mode::Valid` keeps only the outputs where the kernel fits fully inside the signal. `Error` is the error type of the crate: `Error::InvalidInput { name, reason }` holds the name of the bad input and the reason, and `Error::NoValue { reason }` holds the reason why a length cannot be made. `Sample` is a sealed trait: only `f32`, `f64`, `Complex<f32>` and `Complex<f64>` implement it, and `S::Real` is `f32` or `f64` for the matching sample type.

- **Example:**

```rust
use ricemath_conv::{Mode, convolve};
let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
let k = [0.25_f64, 0.5, 0.25];
let mut out = [0.0_f64; 6];
let n = convolve(&x, &k, Mode::Same, &mut out)?;
println!("{n} {out:?}");
```

The program prints:

```text
6 [1.5, 2.75, 4.0, 5.75, 6.25, 4.75]
```

- **Method:** It sums weighted input samples in increasing kernel order.

### `correlate`

- **In plain words:** Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.

- **Call:**

```rust
pub fn correlate<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: at least one weight; sample values are not restricted.
  - `mode`: type `Mode`; unit none. `Full`, `Same`, or `Valid`. Limits: `Valid` needs `k.len() <= x.len()`.
  - `out`: type `&mut [S]`; unit `U·V`. Output space in `U·V`. Limits: at least `output_len(x.len(), k.len(), mode)` samples.

- **Result:** `Result<usize, Error>`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. A required length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::{Mode, correlate};
let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
let k = [0.25_f64, 0.5, 0.25];
let mut out = [0.0_f64; 6];
let n = correlate(&x, &k, Mode::Same, &mut out)?;
println!("{n} {out:?}");
```

The program prints:

```text
6 [1.5, 2.75, 4.0, 5.75, 6.25, 4.75]
```

- **Method:** It uses direct sums with the reversed conjugate kernel.

### `fftconvolve`

- **In plain words:** Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many sums.

- **Call:**

```rust
pub fn fftconvolve<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: at least one weight; sample values are not restricted.
  - `mode`: type `Mode`; unit none. `Full`, `Same`, or `Valid`. Limits: `Valid` needs `k.len() <= x.len()`.
  - `out`: type `&mut [S]`; unit `U·V`. Output space in `U·V`. Limits: at least `output_len(x.len(), k.len(), mode)` samples.
  - `scratch`: type `&mut [Complex<S::Real>]`; unit none. Temporary complex elements. Limits: at least `fft_scratch_len(x.len(), k.len())`.

- **Result:** `Result<usize, Error>`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Types used:** `Complex<T>` has two public fields: `re` (the real part) and `im` (the imaginary part), both of type `T` (`f32` or `f64`). `Complex::ZERO` is the value 0. A scratch buffer is a slice of `Complex<S::Real>`.

- **Example:**

```rust
use ricemath_conv::{Complex, Mode, fft_scratch_len, fftconvolve};
let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
let k = [0.25_f64, 0.5, 0.25];
let mut out = [0.0_f64; 6];
let mut scratch =
    vec![Complex::ZERO; fft_scratch_len(x.len(), k.len())?];
let n = fftconvolve(&x, &k, Mode::Same, &mut out, &mut scratch)?;
let shown: Vec<f64> =
    out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
println!("{n} {shown:?}");
```

The program prints:

```text
6 [1.5, 2.75, 4.0, 5.75, 6.25, 4.75]
```

- **Method:** It pads both inputs with zeros and uses FFT multiplication.

### `fftcorrelate`

- **In plain words:** Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.

- **Call:**

```rust
pub fn fftcorrelate<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: at least one weight; sample values are not restricted.
  - `mode`: type `Mode`; unit none. `Full`, `Same`, or `Valid`. Limits: `Valid` needs `k.len() <= x.len()`.
  - `out`: type `&mut [S]`; unit `U·V`. Output space in `U·V`. Limits: at least `output_len(x.len(), k.len(), mode)` samples.
  - `scratch`: type `&mut [Complex<S::Real>]`; unit none. Temporary complex elements. Limits: at least `fft_scratch_len(x.len(), k.len())`.

- **Result:** `Result<usize, Error>`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::{Complex, Mode, fft_scratch_len, fftcorrelate};
let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
let k = [0.25_f64, 0.5, 0.25];
let mut out = [0.0_f64; 6];
let mut scratch =
    vec![Complex::ZERO; fft_scratch_len(x.len(), k.len())?];
let n = fftcorrelate(&x, &k, Mode::Same, &mut out, &mut scratch)?;
let shown: Vec<f64> =
    out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
println!("{n} {shown:?}");
```

The program prints:

```text
6 [1.5, 2.75, 4.0, 5.75, 6.25, 4.75]
```

- **Method:** It uses FFT multiplication with the reversed conjugate kernel.

### `oaconvolve`

- **In plain words:** Filters a long record in smaller pieces. Use it when the filter is short compared with the record.

- **Call:**

```rust
pub fn oaconvolve<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: at least one weight; sample values are not restricted.
  - `mode`: type `Mode`; unit none. `Full`, `Same`, or `Valid`. Limits: `Valid` needs `k.len() <= x.len()`.
  - `out`: type `&mut [S]`; unit `U·V`. Output space in `U·V`. Limits: at least `output_len(x.len(), k.len(), mode)` samples.
  - `scratch`: type `&mut [Complex<S::Real>]`; unit none. Temporary complex elements. Limits: at least `oa_scratch_len(x.len(), k.len())`.

- **Result:** `Result<usize, Error>`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::{Complex, Mode, oa_scratch_len, oaconvolve};
let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
let k = [0.25_f64, 0.5, 0.25];
let mut out = [0.0_f64; 6];
let mut scratch =
    vec![Complex::ZERO; oa_scratch_len(x.len(), k.len())?];
let n = oaconvolve(&x, &k, Mode::Same, &mut out, &mut scratch)?;
let shown: Vec<f64> =
    out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
println!("{n} {shown:?}");
```

The program prints:

```text
6 [1.5, 2.75, 4.0, 5.75, 6.25, 4.75]
```

- **Method:** It transforms blocks and adds their shared output parts.

### `oacorrelate`

- **In plain words:** Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.

- **Call:**

```rust
pub fn oacorrelate<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: at least one weight; sample values are not restricted.
  - `mode`: type `Mode`; unit none. `Full`, `Same`, or `Valid`. Limits: `Valid` needs `k.len() <= x.len()`.
  - `out`: type `&mut [S]`; unit `U·V`. Output space in `U·V`. Limits: at least `output_len(x.len(), k.len(), mode)` samples.
  - `scratch`: type `&mut [Complex<S::Real>]`; unit none. Temporary complex elements. Limits: at least `oa_scratch_len(x.len(), k.len())`.

- **Result:** `Result<usize, Error>`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::{Complex, Mode, oa_scratch_len, oacorrelate};
let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
let k = [0.25_f64, 0.5, 0.25];
let mut out = [0.0_f64; 6];
let mut scratch =
    vec![Complex::ZERO; oa_scratch_len(x.len(), k.len())?];
let n = oacorrelate(&x, &k, Mode::Same, &mut out, &mut scratch)?;
let shown: Vec<f64> =
    out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
println!("{n} {shown:?}");
```

The program prints:

```text
6 [1.5, 2.75, 4.0, 5.75, 6.25, 4.75]
```

- **Method:** It uses overlap-add with the reversed conjugate kernel.

### `convolve_auto`

- **In plain words:** Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the input sizes.

- **Call:**

```rust
pub fn convolve_auto<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: at least one weight; sample values are not restricted.
  - `mode`: type `Mode`; unit none. `Full`, `Same`, or `Valid`. Limits: `Valid` needs `k.len() <= x.len()`.
  - `out`: type `&mut [S]`; unit `U·V`. Output space in `U·V`. Limits: at least `output_len(x.len(), k.len(), mode)` samples.
  - `scratch`: type `&mut [Complex<S::Real>]`; unit none. Temporary complex elements. Limits: at least `fft_scratch_len(x.len(), k.len())`; required even for a direct choice.

- **Result:** `Result<usize, Error>`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::{Complex, Mode, convolve_auto, fft_scratch_len};
let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
let k = [0.25_f64, 0.5, 0.25];
let mut out = [0.0_f64; 6];
let mut scratch =
    vec![Complex::ZERO; fft_scratch_len(x.len(), k.len())?];
let n = convolve_auto(&x, &k, Mode::Same, &mut out, &mut scratch)?;
let shown: Vec<f64> =
    out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
println!("{n} {shown:?}");
```

The program prints:

```text
6 [1.5, 2.75, 4.0, 5.75, 6.25, 4.75]
```

- **Method:** It chooses direct sums, FFT, or overlap-add from estimated operation counts.

### `correlate_auto`

- **In plain words:** Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.

- **Call:**

```rust
pub fn correlate_auto<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: at least one weight; sample values are not restricted.
  - `mode`: type `Mode`; unit none. `Full`, `Same`, or `Valid`. Limits: `Valid` needs `k.len() <= x.len()`.
  - `out`: type `&mut [S]`; unit `U·V`. Output space in `U·V`. Limits: at least `output_len(x.len(), k.len(), mode)` samples.
  - `scratch`: type `&mut [Complex<S::Real>]`; unit none. Temporary complex elements. Limits: at least `fft_scratch_len(x.len(), k.len())`; required even for a direct choice.

- **Result:** `Result<usize, Error>`. Returns the number of samples written to `out`, for the chosen mode.

- **Errors:** An input is empty, the kernel is too long for `Valid`, or output space is too short. Scratch space can also be too short. A required length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::{Complex, Mode, correlate_auto, fft_scratch_len};
let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
let k = [0.25_f64, 0.5, 0.25];
let mut out = [0.0_f64; 6];
let mut scratch =
    vec![Complex::ZERO; fft_scratch_len(x.len(), k.len())?];
let n = correlate_auto(&x, &k, Mode::Same, &mut out, &mut scratch)?;
let shown: Vec<f64> =
    out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
println!("{n} {shown:?}");
```

The program prints:

```text
6 [1.5, 2.75, 4.0, 5.75, 6.25, 4.75]
```

- **Method:** It chooses direct, FFT, or overlap-add correlation from estimated operation counts.

### `circular_convolve`

- **In plain words:** Filters a repeating record. Use it when the end of the record must join its start.

- **Call:**

```rust
pub fn circular_convolve<S: Sample>(
    x: &[S],
    k: &[S],
    out: &mut [S],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: nonempty and no longer than `x`.
  - `out`: type `&mut [S]`; unit `U·V`. Output space in `U·V`. Limits: at least `x.len()` samples.

- **Result:** `Result<usize, Error>`. Writes and returns `x.len()` samples in `U·V`.

- **Errors:** An input is empty, the kernel is longer than the signal, or output space is too short. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::circular_convolve;
let x = [1.0_f64, 2.0, 3.0, 4.0];
let k = [1.0_f64, 1.0];
let mut out = [0.0_f64; 4];
let n = circular_convolve(&x, &k, &mut out)?;
println!("{n} {out:?}");
```

The program prints:

```text
4 [5.0, 3.0, 5.0, 7.0]
```

- **Method:** It sums wrapped input positions in kernel order.

### `circular_correlate`

- **In plain words:** Finds pattern matches in a repeating record. It also compares positions that cross the end of the record.

- **Call:**

```rust
pub fn circular_correlate<S: Sample>(
    x: &[S],
    k: &[S],
    out: &mut [S],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: nonempty and no longer than `x`.
  - `out`: type `&mut [S]`; unit `U·V`. Output space in `U·V`. Limits: at least `x.len()` samples.

- **Result:** `Result<usize, Error>`. Writes and returns `x.len()` samples in `U·V`.

- **Errors:** An input is empty, the kernel is longer than the signal, or output space is too short. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::circular_correlate;
let x = [1.0_f64, 2.0, 3.0, 4.0];
let k = [1.0_f64, 1.0];
let mut out = [0.0_f64; 4];
let n = circular_correlate(&x, &k, &mut out)?;
println!("{n} {out:?}");
```

The program prints:

```text
4 [3.0, 5.0, 7.0, 5.0]
```

- **Method:** It sums wrapped input positions in kernel order with conjugated weights.

### `circular_convolve_2d`

- **In plain words:** Filters a grid whose opposite edges join. Use it for a repeating surface or image.

- **Call:**

```rust
pub fn circular_convolve_2d<S: Sample>(
    x: &[S],
    rows: usize,
    k: &[S],
    k_rows: usize,
    out: &mut [S],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Nonempty row-major grid in `U`. Limits: sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Nonempty row-major weights in `V`. Limits: each grid dimension must fit inside the corresponding signal dimension.
  - `out`: type `&mut [S]`; unit `U·V`. Output space in `U·V`. Limits: at least `x.len()` samples.
  - `rows`: type `usize`; unit samples. Signal row count. Limits: positive and divides `x.len()` exactly.
  - `k_rows`: type `usize`; unit samples. Kernel row count. Limits: positive and divides `k.len()` exactly.

- **Result:** `Result<usize, Error>`. Writes and returns `x.len()` samples in `U·V`.

- **Errors:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::circular::circular_convolve_2d;
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
let k = [1.0_f64, 1.0];
let mut out = [0.0_f64; 6];
let n = circular_convolve_2d(&x, 2, &k, 1, &mut out)?;
println!("{n} {out:?}");
```

The program prints:

```text
6 [4.0, 3.0, 5.0, 10.0, 9.0, 11.0]
```

- **Method:** It sums wrapped input positions in kernel order.

### `circular_correlate_2d`

- **In plain words:** Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges.

- **Call:**

```rust
pub fn circular_correlate_2d<S: Sample>(
    x: &[S],
    rows: usize,
    k: &[S],
    k_rows: usize,
    out: &mut [S],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Nonempty row-major grid in `U`. Limits: sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Nonempty row-major weights in `V`. Limits: each grid dimension must fit inside the corresponding signal dimension.
  - `out`: type `&mut [S]`; unit `U·V`. Output space in `U·V`. Limits: at least `x.len()` samples.
  - `rows`: type `usize`; unit samples. Signal row count. Limits: positive and divides `x.len()` exactly.
  - `k_rows`: type `usize`; unit samples. Kernel row count. Limits: positive and divides `k.len()` exactly.

- **Result:** `Result<usize, Error>`. Writes and returns `x.len()` samples in `U·V`.

- **Errors:** An input is empty, a row count is zero or does not divide its input length, the kernel exceeds either signal dimension, or output space is too short. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::circular::circular_correlate_2d;
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
let k = [1.0_f64, 1.0];
let mut out = [0.0_f64; 6];
let n = circular_correlate_2d(&x, 2, &k, 1, &mut out)?;
println!("{n} {out:?}");
```

The program prints:

```text
6 [3.0, 5.0, 4.0, 9.0, 11.0, 10.0]
```

- **Method:** It sums wrapped input positions in kernel order with conjugated weights.

### `convolve_batch`

- **In plain words:** Filters several separate records with one set of weights. Use it when the records have different lengths.

- **Call:**

```rust
pub fn convolve_batch<S: Sample>(
    x: &[S],
    lens: &[usize],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: at least one weight; sample values are not restricted.
  - `mode`: type `Mode`; unit none. `Full`, `Same`, or `Valid`. Limits: `Valid` needs the kernel to fit every record.
  - `out`: type `&mut [S]`; unit `U·V`. Samples in `U·V`. Limits: space for the sum of `output_len` over all records.
  - `lens`: type `&[usize]`; unit `x`. Sample counts for consecutive records within `x`. Limits: nonempty, all positive, with a checked sum equal to `x.len()`.
  - `scratch`: type `&mut [Complex<S::Real>]`; unit none. Complex work elements. Limits: at least `fft_scratch_len(max(lens), k.len())`.

- **Result:** `Result<usize, Error>`. Writes each record result in record order and returns their total sample count.

- **Errors:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.len()` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::auto::convolve_batch;
use ricemath_conv::{Complex, Mode, fft_scratch_len};
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
let k = [0.5_f64, 0.5];
let mut out = [0.0_f64; 8];
let mut scratch = vec![Complex::ZERO; fft_scratch_len(3, k.len())?];
let n = convolve_batch(
    &x,
    &[3, 3],
    &k,
    Mode::Full,
    &mut out,
    &mut scratch,
)?;
println!("{n} {out:?}");
```

The program prints:

```text
8 [0.5, 1.5, 2.5, 1.5, 2.0, 4.5, 5.5, 3.0]
```

- **Method:** It applies automatic convolution separately to each record or lane.

### `correlate_batch`

- **In plain words:** Finds pattern matches in several separate records with one set of weights. Use it when the records have different lengths.

- **Call:**

```rust
pub fn correlate_batch<S: Sample>(
    x: &[S],
    lens: &[usize],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: at least one weight; sample values are not restricted.
  - `mode`: type `Mode`; unit none. `Full`, `Same`, or `Valid`. Limits: `Valid` needs the kernel to fit every record.
  - `out`: type `&mut [S]`; unit `U·V`. Samples in `U·V`. Limits: space for the sum of `output_len` over all records.
  - `lens`: type `&[usize]`; unit `x`. Sample counts for consecutive records within `x`. Limits: nonempty, all positive, with a checked sum equal to `x.len()`.
  - `scratch`: type `&mut [Complex<S::Real>]`; unit none. Complex work elements. Limits: at least `fft_scratch_len(max(lens), k.len())`.

- **Result:** `Result<usize, Error>`. Writes each record result in record order and returns their total sample count.

- **Errors:** `x`, `lens`, or `k` is empty; a record length is zero; the checked length sum differs from `x.len()` or overflows; the kernel is too long for any record in `Valid`; or a buffer is too short. A required output or scratch length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::auto::correlate_batch;
use ricemath_conv::{Complex, Mode, fft_scratch_len};
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
let k = [0.5_f64, 0.5];
let mut out = [0.0_f64; 8];
let mut scratch = vec![Complex::ZERO; fft_scratch_len(3, k.len())?];
let n = correlate_batch(
    &x,
    &[3, 3],
    &k,
    Mode::Full,
    &mut out,
    &mut scratch,
)?;
println!("{n} {out:?}");
```

The program prints:

```text
8 [0.5, 1.5, 2.5, 1.5, 2.0, 4.5, 5.5, 3.0]
```

- **Method:** It applies automatic correlation separately to each record or lane.

### `convolve_axis`

- **In plain words:** Filters each row or column of a grid separately. Use it when you want to work in only one direction.

- **Call:**

```rust
pub fn convolve_axis<S: Sample>(
    x: &[S],
    shape: [usize; 2],
    axis: usize,
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
    lane: &mut [S],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: at least one weight; sample values are not restricted.
  - `mode`: type `Mode`; unit none. `Full`, `Same`, or `Valid`. Limits: `Valid` needs the kernel to fit the selected axis.
  - `out`: type `&mut [S]`; unit `U·V`. Samples in `U·V`. Limits: at least the product of the unchanged dimension and `output_len(shape[axis], k.len(), mode)`.
  - `shape`: type `[usize; 2]`; unit samples. `[rows, cols]`, in samples. Limits: both positive; their checked product equals `x.len()`.
  - `axis`: type `usize`; unit none. `0` for columns or `1` for rows. Limits: none.
  - `scratch`: type `&mut [Complex<S::Real>]`; unit none. Complex work elements. Limits: at least `fft_scratch_len(shape[axis], k.len())`.
  - `lane`: type `&mut [S]`; unit none. Temporary samples. Limits: for axis 0, at least `shape[0] + m`, where `m = output_len(shape[0], k.len(), mode)`; axis 1 accepts an empty buffer.

- **Result:** `Result<usize, Error>`. Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.

- **Errors:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `x.len()` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::auto::convolve_axis;
use ricemath_conv::{Complex, Mode, fft_scratch_len};
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
let k = [0.5_f64, 0.5];
let mut out = [0.0_f64; 8];
let mut scratch = vec![Complex::ZERO; fft_scratch_len(3, k.len())?];
let n = convolve_axis(
    &x,
    [2, 3],
    1,
    &k,
    Mode::Full,
    &mut out,
    &mut scratch,
    &mut [],
)?;
let shown: Vec<f64> =
    out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
println!("{n} {shown:?}");
```

The program prints:

```text
8 [0.5, 1.5, 2.5, 1.5, 2.0, 4.5, 5.5, 3.0]
```

- **Method:** It applies automatic convolution separately to each record or lane.

### `correlate_axis`

- **In plain words:** Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one direction.

- **Call:**

```rust
pub fn correlate_axis<S: Sample>(
    x: &[S],
    shape: [usize; 2],
    axis: usize,
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
    lane: &mut [S],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: at least one weight; sample values are not restricted.
  - `mode`: type `Mode`; unit none. `Full`, `Same`, or `Valid`. Limits: `Valid` needs the kernel to fit the selected axis.
  - `out`: type `&mut [S]`; unit `U·V`. Samples in `U·V`. Limits: at least the product of the unchanged dimension and `output_len(shape[axis], k.len(), mode)`.
  - `shape`: type `[usize; 2]`; unit samples. `[rows, cols]`, in samples. Limits: both positive; their checked product equals `x.len()`.
  - `axis`: type `usize`; unit none. `0` for columns or `1` for rows. Limits: none.
  - `scratch`: type `&mut [Complex<S::Real>]`; unit none. Complex work elements. Limits: at least `fft_scratch_len(shape[axis], k.len())`.
  - `lane`: type `&mut [S]`; unit none. Temporary samples. Limits: for axis 0, at least `shape[0] + m`, where `m = output_len(shape[0], k.len(), mode)`; axis 1 accepts an empty buffer.

- **Result:** `Result<usize, Error>`. Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count.

- **Errors:** `x` or `k` is empty; a shape dimension is zero; the checked shape product differs from `x.len()` or overflows; axis is outside 0 to 1; the kernel is too long for `Valid`; or a required buffer is too short. A required buffer length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::auto::correlate_axis;
use ricemath_conv::{Complex, Mode, fft_scratch_len};
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
let k = [0.5_f64, 0.5];
let mut out = [0.0_f64; 8];
let mut scratch = vec![Complex::ZERO; fft_scratch_len(3, k.len())?];
let n = correlate_axis(
    &x,
    [2, 3],
    1,
    &k,
    Mode::Full,
    &mut out,
    &mut scratch,
    &mut [],
)?;
let shown: Vec<f64> =
    out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
println!("{n} {shown:?}");
```

The program prints:

```text
8 [0.5, 1.5, 2.5, 1.5, 2.0, 4.5, 5.5, 3.0]
```

- **Method:** It applies automatic correlation separately to each record or lane.

### `OverlapSave::new`

- **In plain words:** Starts a filter that keeps earlier samples between calls. Use it for measurements that arrive in groups.

- **Call:**

```rust
pub fn new(
    k: &[S],
    block: usize,
    scratch: &'a mut [Complex<S::Real>],
    history: &'a mut [S],
) -> Result<Self, Error>
```

- **Inputs:**

  - `k`: type `&[S]`; unit `V`. Nonempty weights in `V`. Limits: sample values are not restricted.
  - `history`: type `&'a mut [S]`; unit `U`. Mutable samples in `U`. Limits: exactly `k.len() - 1` elements; cleared at construction.
  - `block`: type `usize`; unit samples. Maximum input group length in samples. Limits: at least 1.
  - `scratch`: type `&'a mut [Complex<S::Real>]`; unit none. Complex work elements. Limits: at least `stream_scratch_len(k.len(), block)`; borrowed for the object lifetime.

- **Result:** `Result<Self, Error>`. Returns a filter object that borrows the supplied buffers.

- **Errors:** The kernel is empty or history has the wrong length. The block size can be zero, scratch can be too short, or a work length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Types used:** `OverlapSave<'a, S>` is the stream filter object. It has no public fields. It holds the kernel transform, a borrow of your scratch buffer and a borrow of your history buffer.

- **Example:**

```rust
use ricemath_conv::{Complex, OverlapSave, stream_scratch_len};
let k = [0.5_f64, 0.5];
let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), 4)?];
let mut history = [0.0_f64; 1];
let _os = OverlapSave::new(&k, 4, &mut scratch, &mut history)?;
println!("filter ready, history length {}", history.len());
```

The program prints:

```text
filter ready, history length 1
```

- **Method:** It clears history and transforms the kernel once.

### `OverlapSave::process`

- **In plain words:** Filters the next group of measurements. Earlier groups still affect the result until the filter no longer needs them.

- **Call:**

```rust
pub fn process(
    &mut self,
    input: &[S],
    output: &mut [S],
) -> Result<usize, Error>
```

- **Inputs:**

  - `self`: type `&mut self (OverlapSave<S>)`; unit none. The filter object and its retained history. Limits: no unit.
  - `input`: type `&[S]`; unit `U`. New samples in `U`. Limits: 1 to the configured `block` length.
  - `output`: type `&mut [S]`; unit `U·V`. Space in `U·V`. Limits: at least `input.len()` samples.

- **Result:** `Result<usize, Error>`. Writes one output per input, returns `input.len()`, and retains the recent inputs.

- **Errors:** Input is empty or longer than `block`, or output space is too short. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::{Complex, OverlapSave, stream_scratch_len};
let k = [0.5_f64, 0.5];
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), 4)?];
let mut history = [0.0_f64; 1];
let mut os = OverlapSave::new(&k, 4, &mut scratch, &mut history)?;
let mut y = [0.0_f64; 9];
let n = os.process(&x[..4], &mut y)?;
let shown: Vec<f64> =
    y.iter().map(|v| (v * 1e6).round() / 1e6).collect();
println!("{n} {shown:?}");
```

The program prints:

```text
4 [0.5, 1.5, 2.5, 3.5, 2.0, 0.0, 0.0, 0.0, 0.0]
```

- **Method:** It uses overlap-save and updates history.

### `OverlapSave::flush`

- **In plain words:** Returns the filter results that remain after the last input. Use it to finish a record before starting a new one.

- **Call:**

```rust
pub fn flush(&mut self, output: &mut [S]) -> Result<usize, Error>
```

- **Inputs:**

  - `self`: type `&mut self (OverlapSave<S>)`; unit none. The filter object. Limits: no unit.
  - `output`: type `&mut [S]`; unit `U·V`. Space in `U·V`. Limits: at least `k.len() - 1` samples.

- **Result:** `Result<usize, Error>`. Writes and returns `k.len() - 1` tail samples and resets history for a new record.

- **Errors:** Output space is too short. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::{Complex, OverlapSave, stream_scratch_len};
let k = [0.5_f64, 0.5];
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), 4)?];
let mut history = [0.0_f64; 1];
let mut os = OverlapSave::new(&k, 4, &mut scratch, &mut history)?;
let mut y = [0.0_f64; 9];
let mut n = os.process(&x[..4], &mut y)?;
n += os.flush(&mut y[n..])?;
let shown: Vec<f64> =
    y.iter().map(|v| (v * 1e6).round() / 1e6).collect();
println!("{n} {shown:?}");
```

The program prints:

```text
5 [0.5, 1.5, 2.5, 3.5, 2.0, 0.0, 0.0, 0.0, 0.0]
```

- **Method:** It feeds zeros through the overlap-save filter and clears history.

### `DirectFir::new`

- **In plain words:** Starts a filter that can return each new result at once. Use it when a transform would delay the next result.

- **Call:**

```rust
pub fn new(k: &'a [S], history: &'a mut [S]) -> Result<Self, Error>
```

- **Inputs:**

  - `k`: type `&'a [S]`; unit `V`. Nonempty weights in `V`. Limits: sample values are not restricted.
  - `history`: type `&'a mut [S]`; unit `U`. Mutable samples in `U`. Limits: exactly `k.len() - 1` elements; cleared at construction.

- **Result:** `Result<Self, Error>`. Returns a filter object that borrows the supplied buffers and kernel.

- **Errors:** The kernel is empty or history has the wrong length. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Types used:** `DirectFir<'a, S>` is the stream filter object that uses direct sums. It has no public fields. It holds a borrow of your kernel and a borrow of your history buffer.

- **Example:**

```rust
use ricemath_conv::stream::DirectFir;
let k = [0.5_f64, 0.5];
let mut history = [0.0_f64; 1];
let _fir = DirectFir::new(&k, &mut history)?;
println!("filter ready, history length {}", history.len());
```

The program prints:

```text
filter ready, history length 1
```

- **Method:** It clears history and keeps a reference to the weights.

### `DirectFir::process`

- **In plain words:** Filters the next group of measurements. Earlier groups still affect the result until the filter no longer needs them.

- **Call:**

```rust
pub fn process(
    &mut self,
    input: &[S],
    output: &mut [S],
) -> Result<usize, Error>
```

- **Inputs:**

  - `self`: type `&mut self (DirectFir<S>)`; unit none. The filter object and its retained history. Limits: no unit.
  - `input`: type `&[S]`; unit `U`. New samples in `U`. Limits: at least one sample; no upper block limit.
  - `output`: type `&mut [S]`; unit `U·V`. Space in `U·V`. Limits: at least `input.len()` samples.

- **Result:** `Result<usize, Error>`. Writes one output per input, returns `input.len()`, and retains the recent inputs.

- **Errors:** Input is empty, or output space is too short. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::stream::DirectFir;
let k = [0.5_f64, 0.5];
let x = [1.0_f64, 2.0, 3.0, 4.0];
let mut history = [0.0_f64; 1];
let mut fir = DirectFir::new(&k, &mut history)?;
let mut y = [0.0_f64; 5];
let n = fir.process(&x, &mut y)?;
println!("{n} {y:?}");
```

The program prints:

```text
4 [0.5, 1.5, 2.5, 3.5, 0.0]
```

- **Method:** It sums current and retained samples with the weights.

### `DirectFir::flush`

- **In plain words:** Returns the filter results that remain after the last input. Use it to finish a record before starting a new one.

- **Call:**

```rust
pub fn flush(&mut self, output: &mut [S]) -> Result<usize, Error>
```

- **Inputs:**

  - `self`: type `&mut self (DirectFir<S>)`; unit none. The filter object. Limits: no unit.
  - `output`: type `&mut [S]`; unit `U·V`. Space in `U·V`. Limits: at least `k.len() - 1` samples.

- **Result:** `Result<usize, Error>`. Writes and returns `k.len() - 1` tail samples and resets history for a new record.

- **Errors:** Output space is too short. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::stream::DirectFir;
let k = [0.5_f64, 0.5];
let x = [1.0_f64, 2.0, 3.0, 4.0];
let mut history = [0.0_f64; 1];
let mut fir = DirectFir::new(&k, &mut history)?;
let mut y = [0.0_f64; 5];
let mut n = fir.process(&x, &mut y)?;
n += fir.flush(&mut y[n..])?;
println!("{n} {y:?}");
```

The program prints:

```text
5 [0.5, 1.5, 2.5, 3.5, 2.0]
```

- **Method:** It sums the remaining weighted history and clears it.

### `overlap_save`

- **In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

- **Call:**

```rust
pub fn overlap_save<S: Sample>(
    x: &[S],
    k: &[S],
    block: usize,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
    history: &mut [S],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: at least one weight; sample values are not restricted.
  - `out`: type `&mut [S]`; unit `U·V`. Output space in `U·V`. Limits: at least `x.len() + k.len() - 1` samples.
  - `history`: type `&mut [S]`; unit `U`. Temporary samples in `U`. Limits: exactly `k.len() - 1` elements.
  - `block`: type `usize`; unit samples. Input group length in samples. Limits: at least 1.
  - `scratch`: type `&mut [Complex<S::Real>]`; unit none. Complex work elements. Limits: at least `stream_scratch_len(k.len(), block)`.

- **Result:** `Result<usize, Error>`. Writes and returns `x.len() + k.len() - 1` samples and resets history.

- **Errors:** An input is empty, history has the wrong length, or output space is too short. Block can be zero or scratch can be too short. A required length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::{Complex, overlap_save, stream_scratch_len};
let k = [0.5_f64, 0.5];
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), 4)?];
let mut history = [0.0_f64; 1];
let mut y = [0.0_f64; 9];
let n = overlap_save(&x, &k, 4, &mut y, &mut scratch, &mut history)?;
let shown: Vec<f64> =
    y.iter().map(|v| (v * 1e6).round() / 1e6).collect();
println!("{n} {shown:?}");
```

The program prints:

```text
9 [0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 4.0]
```

- **Method:** It constructs a transform stream filter, processes the input, and flushes the tail.

### `direct_fir`

- **In plain words:** Filters a complete record with the stream filter. Use it when you need the full result in one call.

- **Call:**

```rust
pub fn direct_fir<S: Sample>(
    x: &[S],
    k: &[S],
    out: &mut [S],
    history: &mut [S],
) -> Result<usize, Error>
```

- **Inputs:**

  - `x`: type `&[S]`; unit `U`. Signal samples in `U`. Limits: at least one sample; sample values are not restricted.
  - `k`: type `&[S]`; unit `V`. Weights in `V`. Limits: at least one weight; sample values are not restricted.
  - `out`: type `&mut [S]`; unit `U·V`. Output space in `U·V`. Limits: at least `x.len() + k.len() - 1` samples.
  - `history`: type `&mut [S]`; unit `U`. Temporary samples in `U`. Limits: exactly `k.len() - 1` elements.

- **Result:** `Result<usize, Error>`. Writes and returns `x.len() + k.len() - 1` samples and resets history.

- **Errors:** An input is empty, history has the wrong length, or output space is too short. A required length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::stream::direct_fir;
let k = [0.5_f64, 0.5];
let x = [1.0_f64, 2.0, 3.0, 4.0];
let mut history = [0.0_f64; 1];
let mut y = [0.0_f64; 5];
let n = direct_fir(&x, &k, &mut y, &mut history)?;
println!("{n} {y:?}");
```

The program prints:

```text
5 [0.5, 1.5, 2.5, 3.5, 2.0]
```

- **Method:** It constructs a direct stream filter, processes the input, and flushes the tail.

### `wiener_deconvolve`

- **In plain words:** Estimates a record before a known filter changed it. Use it when you know one noise level for the whole repeating record.

- **Call:**

```rust
pub fn wiener_deconvolve<S: Sample>(
    y: &[S],
    k: &[S],
    snr: S::Real,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error>
```

- **Inputs:**

  - `y`: type `&[S]`; unit `U`. Observations in `U`. Limits: length is a nonzero power of two; sample values are not restricted.
  - `k`: type `&[S]`; unit none. Weights with no unit. Limits: between 1 and `y.len()` elements; sample values are not restricted.
  - `snr`: type `S::Real`; unit none. Signal-to-noise power ratio. Limits: no unit; finite and greater than zero.
  - `out`: type `&mut [S]`; unit `U`. Space in `U`. Limits: at least `y.len()` samples.
  - `scratch`: type `&mut [Complex<S::Real>]`; unit none. Complex work elements. Limits: at least `wiener_scratch_len(y.len())`.

- **Result:** `Result<usize, Error>`. Writes and returns `y.len()` estimated samples in `U`; the model joins the end to the start.

- **Errors:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::{Complex, wiener_deconvolve, wiener_scratch_len};
let y = [2.75_f64, 1.75, 2.75, 3.75, 4.75, 5.75, 6.75, 7.75];
let k = [0.75_f64, 0.25];
let mut out = [0.0_f64; 8];
let mut scratch = vec![Complex::ZERO; wiener_scratch_len(y.len())?];
let n = wiener_deconvolve(&y, &k, 1.0e6, &mut out, &mut scratch)?;
let shown: Vec<f64> =
    out.iter().map(|v| (v * 1e3).round() / 1e3).collect();
println!("{n} {shown:?}");
```

The program prints:

```text
8 [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]
```

- **Method:** It applies a Wiener filter in frequency space with the reciprocal of `snr` as noise strength.

### `wiener_deconvolve_nsr`

- **In plain words:** Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency ranges are noisier than others.

- **Call:**

```rust
pub fn wiener_deconvolve_nsr<S: Sample>(
    y: &[S],
    k: &[S],
    nsr: &[S::Real],
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error>
```

- **Inputs:**

  - `y`: type `&[S]`; unit `U`. Observations in `U`. Limits: length is a nonzero power of two; sample values are not restricted.
  - `k`: type `&[S]`; unit none. Weights with no unit. Limits: between 1 and `y.len()` elements; sample values are not restricted.
  - `nsr`: type `&[S::Real]`; unit none. Noise-to-signal power ratios. Limits: no unit; exactly `y.len()` finite positive values in FFT bin order.
  - `out`: type `&mut [S]`; unit `U`. Space in `U`. Limits: at least `y.len()` samples.
  - `scratch`: type `&mut [Complex<S::Real>]`; unit none. Complex work elements. Limits: at least `wiener_scratch_len(y.len())`.

- **Result:** `Result<usize, Error>`. Writes and returns `y.len()` estimated samples in `U`; the model joins the end to the start.

- **Errors:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range and array length. Scratch length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::wiener::wiener_deconvolve_nsr;
use ricemath_conv::{Complex, wiener_scratch_len};
let y = [2.75_f64, 1.75, 2.75, 3.75, 4.75, 5.75, 6.75, 7.75];
let k = [0.75_f64, 0.25];
let mut out = [0.0_f64; 8];
let nsr = [1.0e-6_f64; 8];
let mut scratch = vec![Complex::ZERO; wiener_scratch_len(y.len())?];
let n = wiener_deconvolve_nsr(&y, &k, &nsr, &mut out, &mut scratch)?;
let shown: Vec<f64> =
    out.iter().map(|v| (v * 1e3).round() / 1e3).collect();
println!("{n} {shown:?}");
```

The program prints:

```text
8 [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]
```

- **Method:** It applies a Wiener filter with one noise strength per frequency bin.

### `tikhonov_gcv`

- **In plain words:** Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength.

- **Call:**

```rust
pub fn tikhonov_gcv<S: Sample>(
    y: &[S],
    k: &[S],
    lambda: S::Real,
    scratch: &mut [Complex<S::Real>],
) -> Result<S::Real, Error>
```

- **Inputs:**

  - `y`: type `&[S]`; unit `U`. Observations in `U`. Limits: length is a nonzero power of two; sample values are not restricted.
  - `k`: type `&[S]`; unit none. Weights with no unit. Limits: between 1 and `y.len()` elements; sample values are not restricted.
  - `lambda`: type `S::Real`; unit none. Smoothing strength. Limits: no unit; finite and greater than zero.
  - `scratch`: type `&mut [Complex<S::Real>]`; unit none. Complex work elements. Limits: at least `wiener_scratch_len(y.len())`.

- **Result:** `Result<S::Real, Error>`. Returns one GCV score in squared observation units (`U²`); smaller scores indicate a better setting by this rule.

- **Errors:** The observation length is not a nonzero power of two, the kernel is empty or longer than the observations, or a required buffer is too short. The supplied strength or ratio must meet the stated range. Scratch length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::wiener::tikhonov_gcv;
use ricemath_conv::{Complex, wiener_scratch_len};
let y = [2.75_f64, 1.75, 2.75, 3.75, 4.75, 5.75, 6.75, 7.75];
let k = [0.75_f64, 0.25];
let mut scratch = vec![Complex::ZERO; wiener_scratch_len(y.len())?];
let score = tikhonov_gcv(&y, &k, 0.01, &mut scratch)?;
println!("{:.4}", score);
```

The program prints:

```text
7.2485
```

- **Method:** It transforms the inputs and sums residual weights in frequency order to compute a GCV score.

### `richardson_lucy`

- **In plain words:** Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no meaning and you want repeated corrections.

- **Call:**

```rust
pub fn richardson_lucy<S: Sample<Real = S>>(
    y: &[S],
    k: &[S],
    iterations: usize,
    out: &mut [S],
    scratch: &mut [S],
) -> Result<usize, Error>
```

- **Inputs:**

  - `y`: type `&[S]`; unit `U`. Real `f32` or `f64` samples in `U`. Limits: nonempty, finite, and nonnegative.
  - `k`: type `&[S]`; unit none. Real weights with no unit. Limits: nonempty, finite, nonnegative, no longer than `y`, and with sum greater than zero.
  - `iterations`: type `usize`; unit samples. Correction count. Limits: at least 1; no unit.
  - `out`: type `&mut [S]`; unit `U`. Space in `U`. Limits: at least `y.len()` samples.
  - `scratch`: type `&mut [S]`; unit none. Real work elements. Limits: at least `2 * y.len()` samples.

- **Result:** `Result<usize, Error>`. Writes and returns `y.len()` estimated samples in `U` for a circular filter model.

- **Errors:** A sample or length violates the stated range, the kernel sum is not positive, the iteration count is zero, or a buffer is too short. Work length can exceed `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::wiener::richardson_lucy;
let y = [2.75_f64, 1.75, 2.75, 3.75, 4.75, 5.75, 6.75, 7.75];
let k = [0.75_f64, 0.25];
let mut out = [0.0_f64; 8];
let mut scratch = [0.0_f64; 16];
let n = richardson_lucy(&y, &k, 20, &mut out, &mut scratch)?;
let shown: Vec<f64> =
    out.iter().map(|v| (v * 1e3).round() / 1e3).collect();
println!("{n} {shown:?}");
```

The program prints:

```text
8 [1.042, 1.982, 3.008, 3.996, 5.004, 5.993, 7.016, 7.959]
```

- **Method:** It starts with the observations and repeats direct circular filtering with corrections made by multiplication.

### `method_cost`

- **In plain words:** Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work space.

- **Call:**

```rust
pub fn method_cost(
    method: Method,
    nx: usize,
    nk: usize,
    complex: bool,
) -> Result<usize, Error>
```

- **Inputs:**

  - `method`: type `Method`; unit none. `Direct`, `Fft`, or `OverlapAdd`. Limits: no unit.
  - `nx`: type `usize`; unit samples. Signal length in samples. Limits: 1 to `usize::MAX`.
  - `nk`: type `usize`; unit samples. Kernel length in samples. Limits: 1 to `usize::MAX`.
  - `complex`: type `bool`; unit none. True for complex samples, false for real samples. Limits: no unit.

- **Result:** `Result<usize, Error>`. Returns an estimated real-operation count, capped at `usize::MAX`; it is not a time in seconds.

- **Errors:** Either input length is zero, or the selected transform method needs a transform length that exceeds `usize`. Direct counts saturate without failure. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Types used:** `Method` has three variants: `Direct` (direct sums), `Fft` (one transform of the whole signal) and `OverlapAdd` (transforms of blocks, then added).

- **Example:**

```rust
use ricemath_conv::{Method, method_cost};
let direct = method_cost(Method::Direct, 1000, 50, false)?;
let fft = method_cost(Method::Fft, 1000, 50, false)?;
println!("direct {direct}, fft {fft}");
```

The program prints:

```text
direct 100000, fft 350208
```

- **Method:** It counts operations with a fixed cost model.

### `choose_method`

- **In plain words:** Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without timing runs.

- **Call:**

```rust
pub fn choose_method(
    nx: usize,
    nk: usize,
    complex: bool,
    finite: bool,
) -> Result<Method, Error>
```

- **Inputs:**

  - `nx`: type `usize`; unit samples. Signal length in samples. Limits: 1 to `usize::MAX`.
  - `nk`: type `usize`; unit samples. Kernel length in samples. Limits: 1 to `usize::MAX`.
  - `complex`: type `bool`; unit none. True for complex samples, false for real samples. Limits: no unit.
  - `finite`: type `bool`; unit none. True only when all input samples are finite. Limits: no unit.

- **Result:** `Result<Method, Error>`. Returns `Direct`, `Fft`, or `OverlapAdd`; ties prefer them in that order. A false `finite` selects `Direct`.

- **Errors:** Either input length is zero; unavailable transform sizes are skipped. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::choose_method;
let small = choose_method(6, 3, false, true)?;
let large = choose_method(100_000, 5_000, false, true)?;
println!("{small:?} {large:?}");
```

The program prints:

```text
Direct OverlapAdd
```

- **Method:** It compares fixed operation estimates and chooses the least cost.

### `output_len`

- **In plain words:** Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.

- **Call:**

```rust
pub fn output_len(
    nx: usize,
    nk: usize,
    mode: Mode,
) -> Result<usize, Error>
```

- **Inputs:**

  - `nx`: type `usize`; unit samples. Signal length in samples. Limits: 1 to `usize::MAX`.
  - `nk`: type `usize`; unit samples. Kernel length in samples. Limits: 1 to `usize::MAX`.
  - `mode`: type `Mode`; unit none. `Full`, `Same`, or `Valid`. Limits: `Valid` requires `nk <= nx`.

- **Result:** `Result<usize, Error>`. Returns a sample count: `nx + nk - 1` for Full, `nx` for Same, or `nx - nk + 1` for Valid.

- **Errors:** Either length is zero, Valid has `nk > nx`, or the Full length exceeds `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::{Mode, output_len};
let full = output_len(10, 4, Mode::Full)?;
let same = output_len(10, 4, Mode::Same)?;
let valid = output_len(10, 4, Mode::Valid)?;
println!("{full} {same} {valid}");
```

The program prints:

```text
13 10 7
```

- **Method:** It selects the requested output window with checked integer arithmetic.

### `fft_len`

- **In plain words:** Tells you how long a transform must be to filter the whole record. Use it to understand the transform size before processing.

- **Call:**

```rust
pub fn fft_len(nx: usize, nk: usize) -> Result<usize, Error>
```

- **Inputs:**

  - `nx`: type `usize`; unit samples. Signal length in samples. Limits: 1 to `usize::MAX`.
  - `nk`: type `usize`; unit samples. Kernel length in samples. Limits: 1 to `usize::MAX`.

- **Result:** `Result<usize, Error>`. Returns the smallest power of two at least `nx + nk - 1`, in samples.

- **Errors:** Either length is zero or the full length or its next power of two exceeds `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::fft_len;
let n = fft_len(10, 4)?;
println!("{n}");
```

The program prints:

```text
16
```

- **Method:** It rounds the full output length up to a power of two.

### `fft_scratch_len`

- **In plain words:** Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering.

- **Call:**

```rust
pub fn fft_scratch_len(nx: usize, nk: usize) -> Result<usize, Error>
```

- **Inputs:**

  - `nx`: type `usize`; unit samples. Signal length in samples. Limits: 1 to `usize::MAX`.
  - `nk`: type `usize`; unit samples. Kernel length in samples. Limits: 1 to `usize::MAX`.

- **Result:** `Result<usize, Error>`. Returns `2 * L + L / 2` complex elements, where `L = fft_len(nx, nk)`.

- **Errors:** Either length is zero or the transform or work length exceeds `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::fft_scratch_len;
let n = fft_scratch_len(10, 4)?;
println!("{n}");
```

The program prints:

```text
40
```

- **Method:** It counts two transform buffers and their shared rotation factors.

### `oa_block_len`

- **In plain words:** Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.

- **Call:**

```rust
pub fn oa_block_len(nx: usize, nk: usize) -> Result<usize, Error>
```

- **Inputs:**

  - `nx`: type `usize`; unit samples. Signal length in samples. Limits: 1 to `usize::MAX`.
  - `nk`: type `usize`; unit samples. Kernel length in samples. Limits: 1 to `usize::MAX`.

- **Result:** `Result<usize, Error>`. Returns an FFT length `N` in samples. It is the smaller of `fft_len(nx, nk)` and the next power of two at least `8 * nk`; if the latter cannot fit, it uses the full FFT length. Each block holds `N - nk + 1` input samples.

- **Errors:** Either length is zero or the full transform length exceeds `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::oa_block_len;
let n = oa_block_len(10, 4)?;
println!("{n}");
```

The program prints:

```text
16
```

- **Method:** It chooses a power-of-two transform length from the kernel size and full length.

### `oa_scratch_len`

- **In plain words:** Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering.

- **Call:**

```rust
pub fn oa_scratch_len(nx: usize, nk: usize) -> Result<usize, Error>
```

- **Inputs:**

  - `nx`: type `usize`; unit samples. Signal length in samples. Limits: 1 to `usize::MAX`.
  - `nk`: type `usize`; unit samples. Kernel length in samples. Limits: 1 to `usize::MAX`.

- **Result:** `Result<usize, Error>`. Returns `2 * N + N / 2` complex elements, where `N = oa_block_len(nx, nk)`.

- **Errors:** Either length is zero or a required transform or work length exceeds `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::oa_scratch_len;
let n = oa_scratch_len(10, 4)?;
println!("{n}");
```

The program prints:

```text
40
```

- **Method:** It counts the overlap-add transform buffers and rotation factors.

### `stream_scratch_len`

- **In plain words:** Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will send.

- **Call:**

```rust
pub fn stream_scratch_len(
    nk: usize,
    block: usize,
) -> Result<usize, Error>
```

- **Inputs:**

  - `nk`: type `usize`; unit samples. Kernel length in samples. Limits: at least 1.
  - `block`: type `usize`; unit samples. Maximum group length in samples. Limits: at least 1.

- **Result:** `Result<usize, Error>`. Returns `2 * N + N / 2` complex elements, where `N` is the smallest power of two at least `block + nk - 1`.

- **Errors:** Either input is zero or a required length exceeds `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::stream_scratch_len;
let n = stream_scratch_len(4, 8)?;
println!("{n}");
```

The program prints:

```text
40
```

- **Method:** It rounds the combined group and history length up and counts transform work space.

### `wiener_scratch_len`

- **In plain words:** Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery buffer.

- **Call:**

```rust
pub fn wiener_scratch_len(ny: usize) -> Result<usize, Error>
```

- **Inputs:**

  - `ny`: type `usize`; unit samples. Observed signal length in samples. Limits: a nonzero power of two.

- **Result:** `Result<usize, Error>`. Returns `2 * ny + ny / 2` complex elements.

- **Errors:** The length is zero, is not a power of two, or the work length exceeds `usize`. It returns `Error::InvalidInput { name, reason }` when an input breaks a rule: correct the input that `name` gives. It returns `Error::NoValue { reason }` when a length is too large for `usize`: use shorter inputs.

- **Example:**

```rust
use ricemath_conv::wiener_scratch_len;
let n = wiener_scratch_len(8)?;
println!("{n}");
```

The program prints:

```text
20
```

- **Method:** It counts two transform buffers and rotation factors.

### `Complex::new`

- **In plain words:** Makes a number with two parts. Use it to supply a complex sample.

- **Call:**

```rust
pub const fn new(re: T, im: T) -> Self
```

- **Inputs:**

  - `re`: type `T`; unit none. Real part. Limits: `f32` or `f64`; any value.
  - `im`: type `T`; unit none. Imaginary part of the same type and unit. Limits: any value.

- **Result:** `Self`. Returns a complex number with the supplied parts. The fields are `re` (real part) and `im` (imaginary part).

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::Complex;
let z = Complex::new(3.0_f64, -4.0);
println!("{} {}", z.re, z.im);
```

The program prints:

```text
3 -4
```

- **Method:** It stores the two parts.

### `Complex::conj`

- **In plain words:** Changes the direction of the imaginary part. Use it when a complex pattern needs its conjugate.

- **Call:**

```rust
pub fn conj(self) -> Self
```

- **Inputs:**

  - `self`: type `self (Complex<T>)`; unit none. Complex number. Limits: any parts in the same unit.

- **Result:** `Self`. Returns the conjugate, in the input unit.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::Complex;
let z = Complex::new(3.0_f64, -4.0);
let c = z.conj();
println!("{} {}", c.re, c.im);
```

The program prints:

```text
3 4
```

- **Method:** It negates the imaginary part.

### `Complex::scale`

- **In plain words:** Changes the size of a complex sample by a real factor. Use it to change the sample gain.

- **Call:**

```rust
pub fn scale(self, s: T) -> Self
```

- **Inputs:**

  - `self`: type `self (Complex<T>)`; unit `U`. Complex sample in `U`. Limits: any parts.
  - `s`: type `T`; unit `V`. Real factor in `V`. Limits: any value.

- **Result:** `Self`. Returns a complex product in `U·V`.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::Complex;
let z = Complex::new(3.0_f64, -4.0);
let s = z.scale(2.0);
println!("{} {}", s.re, s.im);
```

The program prints:

```text
6 -8
```

- **Method:** It multiplies each part by the factor.

### `Complex::norm_sqr`

- **In plain words:** Tells you the squared size of a complex number. Use it when you need a power-like value.

- **Call:**

```rust
pub fn norm_sqr(self) -> T
```

- **Inputs:**

  - `self`: type `self (Complex<T>)`; unit `U`. Complex number in `U`. Limits: any parts.

- **Result:** `T`. Returns the squared magnitude in `U²`; intermediate squares can overflow.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::Complex;
let z = Complex::new(3.0_f64, -4.0);
println!("{}", z.norm_sqr());
```

The program prints:

```text
25
```

- **Method:** It sums the squares of both parts.

### `Complex::abs`

- **In plain words:** Tells you the size of a complex number without its direction. Use it to compare sample sizes.

- **Call:**

```rust
pub fn abs(self) -> T
```

- **Inputs:**

  - `self`: type `self (Complex<T>)`; unit `U`. Complex number in `U`. Limits: any parts.

- **Result:** `T`. Returns its magnitude in `U`.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::Complex;
let z = Complex::new(3.0_f64, -4.0);
println!("{}", z.abs());
```

The program prints:

```text
5
```

- **Method:** It uses `libm` through the real type hypot operation.

### `Complex::is_finite`

- **In plain words:** Checks whether both parts can describe finite measurements. Use it before a calculation that must exclude invalid numbers.

- **Call:**

```rust
pub fn is_finite(self) -> bool
```

- **Inputs:**

  - `self`: type `self (Complex<T>)`; unit none. Complex number. Limits: any parts and unit.

- **Result:** `bool`. Returns true only when both parts are finite; no unit.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::Complex;
let z = Complex::new(3.0_f64, -4.0);
println!(
    "{} {}",
    z.is_finite(),
    Complex::new(f64::NAN, 0.0).is_finite()
);
```

The program prints:

```text
true false
```

- **Method:** It checks the finite flag of each part.

### `Float::from_f64`

- **In plain words:** Converts a value to the real number type you need. Use it when a constant starts as an f64.

- **Call:**

```rust
pub fn from_f64(v: f64) -> Self
```

- **Inputs:**

  - `v`: type `f64`; unit `U`. Any `f64` value in `U`. Limits: target type is `f32` or `f64`.

- **Result:** `Self`. Returns the nearest target value in `U`, with a halfway case rounded to the value whose last binary digit is even; conversion to `f32` can give infinity.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::Float;
let v = <f32 as Float>::from_f64(0.1);
println!("{v}");
```

The program prints:

```text
0.1
```

- **Method:** It converts the floating-point representation.

### `Float::to_f64`

- **In plain words:** Converts a real sample to the wider real type. Use it when later work needs f64.

- **Call:**

```rust
pub fn to_f64(self) -> f64
```

- **Inputs:**

  - `self`: type `self (Float)`; unit `U`. Any `f32` or `f64` value in `U`. Limits: none.

- **Result:** `f64`. Returns the value as `f64` in `U`; finite values convert exactly.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::Float;
let v = Float::to_f64(0.5_f32);
println!("{v}");
```

The program prints:

```text
0.5
```

- **Method:** It widens the floating-point representation.

### `Float::abs`

- **In plain words:** Tells you the size of a real value without its sign. Use it to compare positive and negative changes.

- **Call:**

```rust
pub fn abs(self) -> Self
```

- **Inputs:**

  - `self`: type `self (Float)`; unit `U`. Any real value in `U`. Limits: none.

- **Result:** `Self`. Returns the absolute value in `U`.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::Float;
let v = Float::abs(-2.5_f64);
println!("{v}");
```

The program prints:

```text
2.5
```

- **Method:** It clears the sign bit.

### `Float::sqrt`

- **In plain words:** Tells you which nonnegative size has a given square. Use it to turn a squared size into a size.

- **Call:**

```rust
pub fn sqrt(self) -> Self
```

- **Inputs:**

  - `self`: type `self (Float)`; unit `U²`. Any real value in `U²`. Limits: a negative value gives NaN.

- **Result:** `Self`. Returns the square root in `U`.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::Float;
let v = Float::sqrt(2.25_f64);
println!("{v}");
```

The program prints:

```text
1.5
```

- **Method:** It calls the matching `libm` square-root function.

### `Float::hypot`

- **In plain words:** Tells you the distance from two perpendicular changes. Use it when squaring the changes separately could lose range.

- **Call:**

```rust
pub fn hypot(self, other: Self) -> Self
```

- **Inputs:**

  - `self`: type `self (Float)`; unit `U`. Any real value in `U`. Limits: none.
  - `other`: type `Self`; unit none. Any real value in the same unit. Limits: none.

- **Result:** `Self`. Returns the combined magnitude in `U` without overflow or underflow of intermediate squares.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::Float;
let v = Float::hypot(3.0_f64, 4.0);
println!("{v}");
```

The program prints:

```text
5
```

- **Method:** It calls the matching `libm` hypot function.

### `Float::is_finite`

- **In plain words:** Checks whether a real value can describe a finite measurement. Use it to reject NaN and infinity.

- **Call:**

```rust
pub fn is_finite(self) -> bool
```

- **Inputs:**

  - `self`: type `self (Float)`; unit none. Any real value and unit. Limits: none.

- **Result:** `bool`. Returns true for finite values; no unit.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::Float;
println!(
    "{} {}",
    Float::is_finite(1.0_f64),
    Float::is_finite(f64::INFINITY)
);
```

The program prints:

```text
true false
```

- **Method:** It tests the floating-point exponent bits.

### `Sample::conj`

- **In plain words:** Gets the conjugate of a sample without choosing a real or complex path. Use it in code that accepts either sample type.

- **Call:**

```rust
pub fn conj(self) -> Self
```

- **Inputs:**

  - `self`: type `self (Sample)`; unit `U`. Any supported sample in `U`. Limits: none.

- **Result:** `Self`. Returns the conjugate in `U`; a real value is unchanged.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::{Complex, Sample};
let r = Sample::conj(2.0_f64);
let c = Sample::conj(Complex::new(1.0_f64, 2.0));
println!("{r} {} {}", c.re, c.im);
```

The program prints:

```text
2 1 -2
```

- **Method:** It negates the imaginary part for complex samples.

### `Sample::to_complex`

- **In plain words:** Gives any sample a complex form. Use it before work that needs two number parts.

- **Call:**

```rust
pub fn to_complex(self) -> Complex<Self::Real>
```

- **Inputs:**

  - `self`: type `self (Sample)`; unit `U`. Any supported sample in `U`. Limits: none.

- **Result:** `Complex<Self::Real>`. Returns a complex sample in `U`; a real input gets a zero imaginary part.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::Sample;
let c = Sample::to_complex(2.0_f64);
println!("{} {}", c.re, c.im);
```

The program prints:

```text
2 0
```

- **Method:** It copies existing parts or adds a zero part.

### `Sample::from_complex`

- **In plain words:** Gets a sample from a complex value. Use it when transform work must return to the original sample type.

- **Call:**

```rust
pub fn from_complex(c: Complex<Self::Real>) -> Self
```

- **Inputs:**

  - `c`: type `Complex<Self::Real>`; unit `U`. Any complex value in `U`. Limits: target is a supported sample type.

- **Result:** `Self`. Returns the complex value or just its real part, in `U`, according to the target type.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::{Complex, Sample};
let r = <f64 as Sample>::from_complex(Complex::new(1.0, 2.0));
println!("{r}");
```

The program prints:

```text
1
```

- **Method:** It copies both parts for a complex target and keeps only the real part for a real target.

### `Sample::scale`

- **In plain words:** Changes the size of a real or complex sample. Use it in a filter that accepts either type.

- **Call:**

```rust
pub fn scale(self, s: Self::Real) -> Self
```

- **Inputs:**

  - `self`: type `self (Sample)`; unit `U`. Any supported sample in `U`. Limits: none.
  - `s`: type `Self::Real`; unit `V`. Any real factor in `V`, of the sample real type. Limits: none.

- **Result:** `Self`. Returns the product in `U·V`.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::{Complex, Sample};
let c = Sample::scale(Complex::new(1.0_f64, 2.0), 3.0);
println!("{} {}", c.re, c.im);
```

The program prints:

```text
3 6
```

- **Method:** It multiplies the sample parts by the real factor.

### `Sample::modulus`

- **In plain words:** Tells you the size of a sample of either kind. Use it when the sign or complex direction does not matter.

- **Call:**

```rust
pub fn modulus(self) -> Self::Real
```

- **Inputs:**

  - `self`: type `self (Sample)`; unit `U`. Any supported sample in `U`. Limits: none.

- **Result:** `Self::Real`. Returns a real magnitude in `U`.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::{Complex, Sample};
let m = Sample::modulus(Complex::new(3.0_f64, 4.0));
println!("{m}");
```

The program prints:

```text
5
```

- **Method:** It uses absolute value for real samples and `libm` hypot for complex samples.

### `Sample::is_finite`

- **In plain words:** Checks all parts of a sample for finite values. Use it in code that accepts real or complex measurements.

- **Call:**

```rust
pub fn is_finite(self) -> bool
```

- **Inputs:**

  - `self`: type `self (Sample)`; unit none. Any supported sample and unit. Limits: none.

- **Result:** `bool`. Returns true only when every part is finite; no unit.

- **Errors:** This function returns no error. floating-point rules apply to NaN, infinity, and overflow.

- **Example:**

```rust
use ricemath_conv::{Complex, Sample};
println!(
    "{} {}",
    Sample::is_finite(1.0_f64),
    Sample::is_finite(Complex::new(f64::NAN, 0.0))
);
```

The program prints:

```text
true false
```

- **Method:** It checks the finite flag of each part.

## Uncertainty of the output

The `_u` functions take `std_dev` (one standard uncertainty for each sample of the signal, or one value for all) and `std_dev_k` (the same for the kernel), each in the unit of the sample, finite and not negative. A zero is allowed. The errors of two samples are independent. They write the same values as the function without `_u` and, in `out_std`, the standard uncertainty of each output, from the exact variance `conv(sx^2, k^2) + conv(x^2, sk^2) + conv(sx^2, sk^2)`; a small negative round-off value becomes zero. Only real samples (`f32`, `f64`) are supported; complex samples are not written yet. `richardson_lucy` has no `_u` form: it is not linear and has no simple rule. Run it again on copies of `y` with noise of size `std_dev` and a fixed seed, and take the standard deviation of the outputs.

### convolve_u

- **In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

- **Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

- **It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

- **Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### correlate_u

- **In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

- **Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

- **It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

- **Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### fftconvolve_u

- **In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

- **Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

- **It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

- **Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### fftcorrelate_u

- **In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

- **Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

- **It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

- **Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### oaconvolve_u

- **In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

- **Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

- **It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

- **Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### oacorrelate_u

- **In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

- **Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

- **It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

- **Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### circular_convolve_u

- **In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

- **Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

- **It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

- **Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### circular_correlate_u

- **In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Inputs:**

- `x`, `k`: signal and kernel as for the function without `_u`.
- `std_dev`, `std_dev_k`: standard uncertainty of `x` and `k`; one value or one for each sample.
- `out_std`, `work`: output uncertainty and work space; at least `nout` and `u_work_len(x.len(), k.len(), mode)` (circular: `3 x.len() + 2 k.len()`).

- **Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

- **It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

- **Method:** It computes the variance of the output from the squares of the signal, the kernel and their uncertainties, with the same method as the value.

### u_work_len

- **In plain words:** Gives the size of the work space that the `_u` functions need.

- **Inputs:**

- `nx`, `nk`: signal and kernel lengths.
- `mode`: `Full`, `Same`, or `Valid`.

- **Result:** Returns `2 nx + 2 nk + nout` work samples.

- **It fails when:** The mode rules of `output_len` fail.

- **Method:** It adds the lengths of the four squared inputs and the output.

### wiener_deconvolve_u

- **In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Inputs:**

- `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.len()` and `2 y.len()`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

- **Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

- **It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

- **Method:** With a fixed filter the output is linear in the signal: the variance is the circular convolution of the squared `std_dev` with the squared filter response. The kernel and the regularisation have no uncertainty here, and the bias of the regularisation is not in the number.

### wiener_deconvolve_nsr_u

- **In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Inputs:**

- `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.len()` and `2 y.len()`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

- **Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

- **It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

- **Method:** With a fixed filter the output is linear in the signal: the variance is the circular convolution of the squared `std_dev` with the squared filter response. The kernel and the regularisation have no uncertainty here, and the bias of the regularisation is not in the number.

### tikhonov_gcv_u

- **In plain words:** Does the same as the function without `_u` and also gives the uncertainty of each output.

- **Inputs:**

- `y`, `k`: measured signal and kernel as for the function without `_u`.
- `std_dev`: standard uncertainty of `y`, one value or one for each sample.
- `out_std` (not for the score) and `work`: output and work space; at least `y.len()` and `2 y.len()`.
- `scratch`: complex work elements; at least `wiener_scratch_len(y.len())`.

- **Result:** Returns the output length (the score and its uncertainty for `tikhonov_gcv_u`).

- **It fails when:** An input of the plain function is not valid, or `std_dev` or `std_dev_k` is negative, not finite or of the wrong length (the error names it).

- **Method:** The score is not linear: it uses the first derivative, so the number is approximate.

### Additional native bindings

The [Fortran binding](docs/fortran.md) and [COBOL binding](docs/cobol.md)
cover the complete C header, including exact integer, volume and uncertainty
operations. [Perl](docs/perl.md) and [R](r/README.md) accept optional sample
standard uncertainties and return their propagated output uncertainties.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Errors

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

## Number types

Use `f32`, `f64`, `Complex<f32>` or `Complex<f64>` consistently for signal, kernel and output;
scratch uses `Complex` of the corresponding real type. The library allocates nothing: callers supply buffers.
For `no_std`, set `default-features = false` on the dependency. Floating-point math beyond plain arithmetic uses `libm`.
`Complex`, `Float`, `Sample`, `Mode`, `Method`, `Error` and `VERSION` are available at the crate root.
`f32` has 32 bits and about 7 decimal digits. `f64` has 64 bits and about 15 decimal digits.

## Accuracy

[The validation report](https://github.com/ricemath/ricemath-conv/blob/main/docs/validation-report.json) has one entry for each function and number type that has reference rows: the test rows, the rows that expect an error, the comparisons with SciPy and NumPy results, and the largest error. A function that is checked only by a property, and a helper without reference rows, is not in the report; `tests/validation_report_coverage.rs` lists each of them with its reason.
Each result was compared with a reference calculation: direct sums at 50 digits (mpmath), or Wiener DFT sums at 60 digits, and a cross-check with exact rational sums or the Wiener normal equation.
The largest error of each function is in the report, in units of `eps * scale`, where `eps` is the rounding step of the number type. It is not a relative-error percentage. For a function that the test compares with an absolute tolerance, the unit is that tolerance, so 1 is the limit.
`exact` means that the result is an integer and equals the reference.
Direct sums use a bound for each output (`sum |k| |x|`); FFT methods use a norm bound (about `eps log2(L) ||x|| ||k||`).
Agreement covers these test cases. The cost model is not a speed measurement.

- `method_cost`: gives cost of a method in real operations; domain nx, nk >= 1; saturates at usize::MAX; method stated cost model; largest error f64 / f32 (units of eps * scale) exact; bound exact.
- `choose_method`: gives the method of least cost; domain nx, nk >= 1; direct if input not finite; method least cost, ties to the first; largest error f64 / f32 (units of eps * scale) exact; bound exact.
- `output_len`: gives output length of a mode; domain nx, nk >= 1; valid needs nk <= nx; method checked usize arithmetic; largest error f64 / f32 (units of eps * scale) exact; bound exact.
- `fft_len`: gives FFT length; domain nx, nk >= 1; method next power of two >= nx + nk - 1; largest error f64 / f32 (units of eps * scale) exact; bound exact.
- `fft_scratch_len`: gives scratch length of the FFT method; domain nx, nk >= 1; method 2 L + L / 2; largest error f64 / f32 (units of eps * scale) exact; bound exact.
- `oa_block_len`: gives FFT length of overlap-add; domain nx, nk >= 1; method checked usize arithmetic; largest error f64 / f32 (units of eps * scale) exact; bound exact.
- `oa_scratch_len`: gives scratch length of overlap-add; domain nx, nk >= 1; method checked usize arithmetic; largest error f64 / f32 (units of eps * scale) exact; bound exact.
- `stream_scratch_len`: gives scratch length of OverlapSave; domain nk, block >= 1; method checked usize arithmetic; largest error f64 / f32 (units of eps * scale) exact; bound exact.
- `wiener_scratch_len`: gives scratch length of Wiener; domain n a power of two; method checked usize arithmetic; largest error f64 / f32 (units of eps * scale) exact; bound exact.

## Sources

The methods are the textbook ones: direct sums, the radix-2 FFT of Cooley and Tukey, overlap-add, overlap-save, and the Wiener filter.
Rounding bounds follow Higham. The mode rules `full`, `same` and `valid` follow the documented behaviour of `scipy.signal`.
The authors recalled these methods and did not read the texts. No code of any convolution or FFT library was read or copied.
SciPy, NumPy and mpmath were run as packages to make reference values.
[PROVENANCE.md](https://github.com/ricemath/ricemath-conv/blob/main/PROVENANCE.md) lists each source, its licence and whether it was read. See also [NOTICE](https://github.com/ricemath/ricemath-conv/blob/main/NOTICE).
The licence is **MIT OR Apache-2.0**, as `Cargo.toml` declares: [LICENSE-MIT](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE).

The [bibliography](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/bibliography.md) names the source of each function.

Not in this language: convolve_exact, exact_scratch_len, circular_convolve_3d, convolve_3d, convolve_3d_u, output_len_3d, u3_work_len, tikhonov_lcurve, tikhonov_lcurve_u

Reason: this language page does not wrap the exact-integer, three-dimensional and L-curve functions yet; they exist in the Rust library only.

## Release notes

**0.1.2 — 2026-12-14**

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

**0.1.1 — 2026-12-08**

- Use the `ricemath-conv` crate from crates.io.
- This patch release keeps the convolution, correlation, streaming, and recovery API of 0.1.0.

**0.1.0 — 2026-12-07**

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

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-conv/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on [the issues page](https://github.com/ricemath/ricemath-conv/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conv/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
