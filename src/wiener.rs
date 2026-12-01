//! Wiener deconvolution with a given constant signal-to-noise ratio.
//!
//! Status: planned. Row `WIENER-DECONVOLUTION` writes this module and its test file
//! `tests/wiener.rs`, and sets `status: implemented` in `spec/wiener.yaml`. Nothing else is
//! in this file yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn wiener_deconvolve<S: Sample>(y: &[S], k: &[S], snr: S::Real, out: &mut [S],
//!     scratch: &mut [Complex<S::Real>]) -> Result<usize, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/wiener.yaml` | `wiener_deconvolve` | `values.tsv wiener_deconvolve` |
//!
//! Model: `y` is the circular convolution of an unknown `x` with `k` (zero padded to
//! `n = y.len()`) plus noise; the estimate is, with DFTs of length `n` and `lambda = 1 / snr`:
//!
//! ```text
//! X(f) = Y(f) H(f),  H(f) = conj(K(f)) / (|K(f)|^2 + lambda),  out = IDFT(X) / n
//! ```
//!
//! It solves the normal equation `(K* K + lambda) x = K* y`. A real `S` returns the real part.
//!
//! Input rules (checked first, in this order): `y` not empty and `y.len()` a power of two
//! (name `y`); `k` not empty and `k.len() <= y.len()` (name `k`); `snr` finite and greater than
//! 0 (name `snr`); `out.len() >= y.len()` (name `out`); `scratch.len() >=
//! crate::mode::wiener_scratch_len(y.len())` (name `scratch`). Returns `n`. No check of
//! non-finite samples of `y` or `k` (they spread to every output).
//!
//! Method (the fixture bound was measured with a float mirror of exactly this method):
//!
//! ```text
//! (a, b, w) = crate::fftconv::split_scratch(scratch, n); load(a, y); load(b, k)
//! fft(a); fft(b); lambda = 1 / snr (in the type)
//! for each f: d = b.re * b.re + b.im * b.im + lambda; h = (b.re / d, -b.im / d); a[f] = a[f] * h
//! inverse fft(a); out[i] = from_complex(a[i] * (1 / n))
//! ```
//!
//! A zero kernel gives zero outputs. Accuracy: the norm bound of the fixtures (`norm:K`, scale
//! `max(1, log2 n) ||y||_2 Hmax (1 + Hmax ||k||_1)`, `Hmax = max |H|`).
