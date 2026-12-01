# ricemath-conv

One-dimensional convolution and correlation in Rust: direct sums, one FFT, overlap-add, a streaming
overlap-save object over caller buffers and an automatic method choice with a stated, deterministic
cost model; the output modes `full`, `same` and `valid` (scipy.signal rules); circular convolution; and
Wiener deconvolution with a given signal-to-noise ratio. The samples are `f32`, `f64`, `Complex<f32>`
or `Complex<f64>`. `no_std`, no allocation (every function writes into caller `out` and `scratch`
slices and has a length helper), no unsafe code, results bit-identical on every platform (all float
math through `libm`, every sum in a fixed order).

## Status: release 0.1 is ready for the owner's decision

All rows of release 0.1 are done: the modes and length helpers, the direct, FFT, overlap-add and
overlap-save methods, the automatic choice, circular convolution and Wiener deconvolution, with the
oracle fixtures and the validation report. The owner decides on release 0.1 and does the first
publish (`docs/release-checklist-0.1.md`). Nothing is on crates.io yet; the crate has `publish = false`.

The functions are checked against mpmath at 50 digits, exact rational sums and scipy.signal. The
direct sums meet an elementwise bound (`sum |k| |x|` of each output), so a small output next to large
ones keeps its accuracy; the FFT methods meet a stated norm bound (about `eps log2(L) ||x|| ||k||`).

```rust
use ricemath_conv::direct::convolve;
use ricemath_conv::fftconv::fftconvolve;
use ricemath_conv::mode::{Mode, fft_scratch_len};
use ricemath_conv::Complex;

// Test numbers: a 3-tap smoothing kernel on a short signal.
let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
let k = [0.25, 0.5, 0.25];
let mut y = [0.0; 6];
assert_eq!(convolve(&x, &k, Mode::Same, &mut y), Ok(6));
assert_eq!(y, [1.5, 2.75, 4.0, 5.75, 6.25, 4.75]);

let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len(), k.len()).unwrap()];
let mut z = [0.0; 6];
fftconvolve(&x, &k, Mode::Same, &mut z, &mut scratch).unwrap();
assert!(z.iter().zip(&y).all(|(a, b)| (a - b).abs() < 1e-14));
```

Streaming a signal through `OverlapSave` in blocks (test numbers: a 2-tap average, blocks of 4):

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

The method choice with `convolve_auto` (test numbers as above):

```rust
use ricemath_conv::{Complex, Mode, convolve_auto, fft_scratch_len};

let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
let k = [0.25, 0.5, 0.25];
let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len(), k.len()).unwrap()];
let mut y = [0.0; 6];
assert_eq!(convolve_auto(&x, &k, Mode::Same, &mut y, &mut scratch), Ok(6));
assert!(y.iter().zip(&[1.5, 2.75, 4.0, 5.75, 6.25, 4.75]).all(|(a, b)| (a - b).abs() < 1e-14));
```

Scope of release 0.1: 1-D only. N-d convolution, batches, the exact integer (NTT) path, Tikhonov and
Richardson-Lucy deconvolution are planned for 0.2 (`PLAN.md`, section "Later").

## Functions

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

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
