//! Wiener deconvolution with a given constant signal-to-noise ratio.
//!
//! Status: implemented. Row `WIENER-DECONVOLUTION` provides this module and its test file
//! `tests/wiener.rs`, with `status: implemented` in `spec/wiener.yaml`.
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

use crate::circular::{circular_convolve, circular_correlate};
use crate::complex::Complex;
use crate::error::{Error, at_least, invalid, not_empty, too_large};
use crate::fft::fft;
use crate::fftconv::{load, split_scratch};
use crate::float::{Float, index_f64};
use crate::mode::wiener_scratch_len;
use crate::sample::Sample;

/// Estimates a record before a known filter changed it. Use it when you know one noise level for
/// the whole repeating record.
///
/// **How it fits:** Reserve work space with [`wiener_scratch_len`]. Use [`wiener_deconvolve_nsr`] when
/// the noise ratio varies across frequencies. Read about [Wiener
/// deconvolution](https://en.wikipedia.org/wiki/Wiener_deconvolution) on English Wikipedia.
///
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
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/wiener.md#wiener_deconvolve`.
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

/// Estimates a record before filtering with a different noise level for each frequency. Use it
/// when some frequency ranges are noisier than others.
///
/// **How it fits:** Use [`wiener_deconvolve`] for a single signal-to-noise ratio. Both calls use
/// [`wiener_scratch_len`] to size scratch. Read about [Wiener
/// deconvolution](https://en.wikipedia.org/wiki/Wiener_deconvolution) on English Wikipedia.
///
/// Estimates a circularly blurred signal using positive noise-to-signal ratios at DFT indices.
/// Computes `IDFT(Y conj(K) / (|K|² + nsr[f])) / n`; real samples return the real part.
/// Non-finite samples are unchecked. Writes `out[..n]`; scratch contents are unspecified.
/// # Errors
/// Checks, in order: nonzero power-of-two `y` length; nonempty `k` no longer than `y`;
/// `nsr.len() == n` with every entry finite and positive; `out.len() >= n`;
/// `scratch.len() >= wiener_scratch_len(n)`. Returns [`Error::InvalidInput`] naming
/// the first invalid argument, or [`Error::NoValue`] for scratch length overflow.
/// # Examples
/// ```
/// use ricemath_conv::{Complex, wiener::wiener_deconvolve_nsr};
/// let mut out = [0.0_f64];
/// wiener_deconvolve_nsr(&[4.0], &[1.0], &[1.0], &mut out, &mut [Complex::ZERO; 2])?;
/// assert!((out[0] - 2.0).abs() < 1e-14);
/// # Ok::<(), ricemath_conv::Error>(())
/// ```
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/wiener.md#wiener_deconvolve_nsr`.
pub fn wiener_deconvolve_nsr<S: Sample>(
    y: &[S],
    k: &[S],
    nsr: &[S::Real],
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error> {
    let n = check_inputs(y, k)?;
    if nsr.len() != n || nsr.iter().any(|v| !v.is_finite() || *v <= S::Real::ZERO) {
        return Err(invalid("nsr", "requires n finite positive values"));
    }
    at_least("out", out.len(), n)?;
    at_least("scratch", scratch.len(), wiener_scratch_len(n)?)?;
    let (a, b, w) = split_scratch(scratch, n)?;
    load(a, y, false);
    load(b, k, false);
    fft(a, w, false)?;
    fft(b, w, false)?;
    for ((p, q), lambda) in a.iter_mut().zip(b.iter()).zip(nsr) {
        let d = q.re * q.re + q.im * q.im + *lambda;
        *p = *p * Complex::new(q.re / d, -q.im / d);
    }
    fft(a, w, true)?;
    let inv = S::Real::from_f64(1.0 / index_f64(n));
    for (o, v) in out.iter_mut().take(n).zip(a.iter()) {
        *o = S::from_complex(v.scale(inv));
    }
    Ok(n)
}

/// Scores a smoothing setting for a blurred record. Compare scores for several settings when you
/// need help choosing a strength.
///
/// **How it fits:** Compare scores across strengths, then use [`wiener_deconvolve`] with the reciprocal
/// strength as its signal-to-noise ratio. [`tikhonov_lcurve`](crate::lcurve::tikhonov_lcurve) selects a
/// strength by another rule. Read about [Generalized
/// cross-validation](https://en.wikipedia.org/wiki/Cross-validation_(statistics)) on English Wikipedia.
///
/// Returns the GCV score `n ||(I-A)y||² / trace(I-A)²` for circular Tikhonov smoothing.
/// Here `A = C (C* C + lambda I)^-1 C*`, with `C` the circulant of the padded kernel.
/// Sums in ascending DFT order: `r = lambda / (|K|² + lambda)`,
/// `num += |Y|² r r`, `tr += r`; returns `num / (tr tr)`.
/// Non-finite samples and arithmetic overflow are unchecked; scratch contents are unspecified.
/// # Errors
/// Checks, in order: nonzero power-of-two `y` length; nonempty `k` no longer than `y`;
/// finite positive `lambda`; `scratch.len() >= wiener_scratch_len(n)`.
/// Returns [`Error::InvalidInput`] naming the first invalid argument, or [`Error::NoValue`]
/// for scratch length overflow.
/// # Examples
/// ```
/// use ricemath_conv::{Complex, wiener::tikhonov_gcv};
/// let g = tikhonov_gcv(&[4.0_f64], &[1.0], 1.0, &mut [Complex::ZERO; 2])?;
/// assert!((g - 16.0).abs() < 1e-14);
/// # Ok::<(), ricemath_conv::Error>(())
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/wiener.md#tikhonov_gcv`.
/// - `Hansen`, Textbook on discrete inverse problems (L-curve choice of the regularization strength); role: algorithm; locator: missing; no source text was read.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn tikhonov_gcv<S: Sample>(
    y: &[S],
    k: &[S],
    lambda: S::Real,
    scratch: &mut [Complex<S::Real>],
) -> Result<S::Real, Error> {
    let n = check_inputs(y, k)?;
    if !lambda.is_finite() || lambda <= S::Real::ZERO {
        return Err(invalid("lambda", "must be finite and greater than zero"));
    }
    at_least("scratch", scratch.len(), wiener_scratch_len(n)?)?;
    let (a, b, w) = split_scratch(scratch, n)?;
    load(a, y, false);
    load(b, k, false);
    fft(a, w, false)?;
    fft(b, w, false)?;
    let (mut num, mut tr) = (S::Real::ZERO, S::Real::ZERO);
    for (p, q) in a.iter().zip(b.iter()) {
        let d = q.re * q.re + q.im * q.im + lambda;
        let r = lambda / d;
        num = num + (p.re * p.re + p.im * p.im) * r * r;
        tr = tr + r;
    }
    let value = num / (tr * tr);
    if !value.is_finite() {
        return Err(invalid("lambda", "the criterion is not a finite number"));
    }
    Ok(value)
}

fn check_inputs<S: Sample>(y: &[S], k: &[S]) -> Result<usize, Error> {
    if !y.len().is_power_of_two() {
        return Err(invalid("y", "length must be a nonzero power of two"));
    }
    if k.is_empty() || k.len() > y.len() {
        return Err(invalid("k", "must be nonempty and no longer than y"));
    }
    Ok(y.len())
}

/// Estimates a nonnegative record before a known filter spread it out. Use it when negative
/// measurements have no meaning and you want repeated corrections.
///
/// **How it fits:** Use [`circular_convolve`] to form a forward blur with the same boundary model.
/// [`wiener_deconvolve`] is an alternative that uses a supplied noise ratio. Read about
/// [Richardson-Lucy deconvolution](https://en.wikipedia.org/wiki/Richardson%E2%80%93Lucy_deconvolution)
/// on English Wikipedia.
///
/// Richardson-Lucy deconvolution of a circular model by direct sums, for real samples.
/// With `n = y.len()` and `k` zero padded to `n`, starts at `u = y` and repeats `iterations`
/// times: `c = y / (k ⊛ u)` (0 where the denominator is not positive), then
/// `u[i] *= (k ⋆ c)[i]`. Writes `u` to `out[..n]` and returns `n`.
///
/// `scratch` holds `c` and the correlation in two halves of `n` samples. No allocation.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in this order and before any write: `y` empty or with a
/// non-finite or negative sample (name `y`); `k` empty, longer than `y`, with a non-finite or
/// negative sample, or with sum not above 0 (name `k`); `iterations` 0 (name `iterations`);
/// short `out` (name `out`); `scratch` shorter than `2n` (name `scratch`).
/// [`Error::NoValue`] when `2n` does not fit in `usize`.
///
/// # Examples
///
/// ```
/// use ricemath_conv::wiener::richardson_lucy;
/// let mut out = [0.0_f64; 2];
/// let mut scratch = [0.0_f64; 4];
/// assert_eq!(richardson_lucy(&[1.0, 2.0], &[1.0], 3, &mut out, &mut scratch), Ok(2));
/// assert_eq!(out.map(f64::to_bits), [1.0_f64, 2.0].map(f64::to_bits));
/// ```
///
/// # References
///
/// Kind: published. Method notes: `docs/methods/wiener.md#richardson_lucy`.
/// - `Richardson` (1972), Bayesian-Based Iterative Method of Image Restoration; role: algorithm; locator: missing; no source text was read.
/// - `Lucy` (1974), An iterative technique for the rectification of observed distributions; role: algorithm; locator: missing; no source text was read.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn richardson_lucy<S: Sample<Real = S>>(
    y: &[S],
    k: &[S],
    iterations: usize,
    out: &mut [S],
    scratch: &mut [S],
) -> Result<usize, Error> {
    richardson_lucy_impl(y, k, iterations, out, scratch)
}

fn richardson_lucy_impl<S: Sample>(
    y: &[S],
    k: &[S],
    iterations: usize,
    out: &mut [S],
    scratch: &mut [S],
) -> Result<usize, Error> {
    let nonneg = |v: &[S]| {
        v.iter()
            .all(|s| s.is_finite() && s.to_complex().re >= S::Real::ZERO)
    };
    not_empty("y", y.len())?;
    if !nonneg(y) {
        return Err(invalid("y", "samples must be finite and not negative"));
    }
    if k.is_empty() || k.len() > y.len() || !nonneg(k) {
        return Err(invalid(
            "k",
            "must be nonempty, no longer than y, finite, not negative",
        ));
    }
    if k.iter().fold(S::Real::ZERO, |a, b| a + b.to_complex().re) <= S::Real::ZERO {
        return Err(invalid("k", "sum must be greater than zero"));
    }
    if iterations == 0 {
        return Err(invalid("iterations", "must be at least 1"));
    }
    let n = y.len();
    at_least("out", out.len(), n)?;
    at_least(
        "scratch",
        scratch.len(),
        n.checked_mul(2).ok_or_else(too_large)?,
    )?;
    let (c, rest) = scratch.split_at_mut(n);
    let s = rest.split_at_mut(n).0;
    let u = out.split_at_mut(n).0;
    u.copy_from_slice(y);
    if iterations > 100_000 {
        return Err(invalid("iterations", "must be at most 100000"));
    }
    for _ in 0..iterations {
        circular_convolve(u, k, c)?;
        for (v, t) in c.iter_mut().zip(y) {
            let (d, num) = (v.to_complex().re, t.to_complex().re);
            *v = S::from_complex(Complex::<S::Real>::new(
                if d > S::Real::ZERO {
                    num / d
                } else {
                    S::Real::ZERO
                },
                S::Real::ZERO,
            ));
        }
        circular_correlate(c, k, s)?;
        for (v, f) in u.iter_mut().zip(s.iter()) {
            *v = *v * *f;
        }
    }
    if !u.iter().all(|v| v.is_finite()) {
        return Err(invalid("y", "the result overflows"));
    }
    Ok(n)
}
