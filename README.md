# ricemath-conv

One-dimensional convolution and correlation in Rust: direct sums, one FFT, overlap-add, a streaming
overlap-save object over caller buffers and an automatic method choice with a stated, deterministic
cost model; the output modes `full`, `same` and `valid` (scipy.signal rules); circular convolution; and
Wiener deconvolution with a given signal-to-noise ratio. The samples are `f32`, `f64`, `Complex<f32>`
or `Complex<f64>`. `no_std`, no allocation (every function writes into caller `out` and `scratch`
slices and has a length helper), no unsafe code, results bit-identical on every platform (all float
math through `libm`, every sum in a fixed order).

## Status: started, nothing published

The repository is seeded: the modes and length helpers, the direct method, the FFT method (a private
radix-2 FFT), the oracle fixtures of every planned function and the gate. The SkyBuild factory writes
the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.
The interface may change before release 0.1.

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

Scope of release 0.1: 1-D only. N-d convolution, batches, the exact integer (NTT) path, Tikhonov and
Richardson-Lucy deconvolution are planned for 0.2 (`PLAN.md`, section "Later").

## Functions

The release row fills this table (function, domain, method, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
