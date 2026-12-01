//! Wiener deconvolution with a given constant signal-to-noise ratio.
//!
//! Status: implemented. Row `WIENER-DECONVOLUTION` writes this module and its test file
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

use crate::complex::Complex;
use crate::error::{Error, at_least, invalid};
use crate::fft::fft;
use crate::fftconv::{load, split_scratch};
use crate::float::{Float, index_f64};
use crate::mode::wiener_scratch_len;
use crate::sample::Sample;

/// Estimates the signal behind the circular convolution `y = x * k` with constant `snr`.
/// With DFTs of length `n = y.len()`, computes `X = Y conj(K) / (|K|² + 1/snr)`
/// and writes the inverse transform divided by `n` to `out[..n]`, returning `n`.
/// Real samples return the real part. Non-finite input samples are not checked.
///
/// `y` must have a nonzero power-of-two length and `k` must be nonempty with
/// `k.len() <= y.len()`. `snr` must be finite and positive. `out` needs at least `n`
/// samples; `scratch` needs at least `crate::mode::wiener_scratch_len(n)` complex
/// values. Its contents on return are not specified.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in this order: invalid `y` length; empty `k` or
/// `k` longer than `y`; non-finite or nonpositive `snr`; short `out`; short `scratch`.
/// [`Error::NoValue`] when the scratch length does not fit in `usize`.
///
/// # Examples
///
/// ```
/// use ricemath_conv::wiener::wiener_deconvolve;
/// use ricemath_conv::Complex;
/// let mut out = [0.0_f64; 1];
/// let mut scratch = [Complex::ZERO; 2];
/// assert_eq!(wiener_deconvolve(&[4.0], &[1.0], 1.0, &mut out, &mut scratch), Ok(1));
/// assert!((out[0] - 2.0).abs() < 1e-14);
/// ```
pub fn wiener_deconvolve<S: Sample>(
    y: &[S],
    k: &[S],
    snr: S::Real,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error> {
    let n = y.len();
    if !n.is_power_of_two() {
        return Err(invalid("y", "length must be a nonzero power of two"));
    }
    if k.is_empty() || k.len() > n {
        return Err(invalid("k", "must be nonempty and no longer than y"));
    }
    if !snr.is_finite() || snr <= S::Real::ZERO {
        return Err(invalid("snr", "must be finite and greater than zero"));
    }
    at_least("out", out.len(), n)?;
    at_least("scratch", scratch.len(), wiener_scratch_len(n)?)?;
    let (a, b, w) = split_scratch(scratch, n)?;
    load(a, y, false);
    load(b, k, false);
    fft(a, w, false)?;
    fft(b, w, false)?;
    let lambda = S::Real::ONE / snr;
    for (p, q) in a.iter_mut().zip(b.iter()) {
        let d = q.re * q.re + q.im * q.im + lambda;
        let h = Complex::new(q.re / d, -q.im / d);
        *p = *p * h;
    }
    fft(a, w, true)?;
    let inv = S::Real::from_f64(1.0 / index_f64(n));
    for (o, v) in out.iter_mut().take(n).zip(a.iter()) {
        *o = S::from_complex(v.scale(inv));
    }
    Ok(n)
}
