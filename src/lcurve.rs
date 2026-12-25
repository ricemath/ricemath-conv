//! Tikhonov deconvolution with the strength at the corner of the L-curve.
//!
//! The model is that of [`wiener_deconvolve`]: `y` is the circular convolution of an unknown
//! signal with `k` plus noise, with DFTs of length `n = y.len()`. For a strength `lambda > 0`
//! the Tikhonov estimate has `X = conj(K) Y / (|K|^2 + lambda)` and, up to a constant factor of
//! `n` that does not move the corner, the residual norm `rho` and the solution norm `eta` are
//!
//! ```text
//! rho^2 = sum_f |Y|^2 (lambda / (|K|^2 + lambda))^2
//! eta^2 = sum_f |Y|^2 |K|^2 / (|K|^2 + lambda)^2
//! ```
//!
//! The L-curve is the curve `(ln rho, ln eta)` with the parameter `t = ln lambda`; its corner is
//! the point of largest curvature `kappa = (r' e'' - r'' e') / (r'^2 + e'^2)^(3/2)` with `r = ln rho`,
//! `e = ln eta` and derivatives by `t`. The function evaluates the curve at `GRID` values of `t`
//! with equal steps from `1e-14 s` to `1e2 s` (`s` the largest `|K|^2`), takes central differences,
//! and refines the best grid point with the vertex of a parabola through three curvatures.
//!
//! The curve has no corner (error, name `y`) when a norm is zero or not finite, or when the
//! largest curvature is not positive or lies at an end of the grid (a curve that is a straight
//! line, or whose bend is outside the range).
//!
//! `tikhonov_lcurve_u` adds the standard uncertainty of each output for the chosen strength
//! (as [`wiener_deconvolve_u`]): the strength is treated as fixed, so the uncertainty does not
//! include the dependence of the corner on `y`. The value part has the same bits as
//! [`tikhonov_lcurve`].

use crate::complex::Complex;
use crate::error::{Error, at_least, invalid};
use crate::fft::fft;
use crate::fftconv::{load, split_scratch};
use crate::float::{Float, index_f64};
use crate::mode::wiener_scratch_len;
use crate::sample::Sample;
use crate::uncertainty::wiener_deconvolve_u;
use crate::wiener::wiener_deconvolve;

/// Number of values of `ln lambda` on the grid.
const GRID: usize = 321;
/// Grid start and end: decades of the largest `|K|^2`.
const LOG10_LO: f64 = -14.0;
const LOG10_HI: f64 = 2.0;

/// `(ln rho, ln eta)` at `lambda`, or `None` when a norm is zero or not finite.
fn log_norms<T: Float>(a: &[Complex<T>], b: &[Complex<T>], lambda: f64) -> Option<(f64, f64)> {
    let (mut rho2, mut eta2) = (0.0_f64, 0.0_f64);
    for (p, q) in a.iter().zip(b.iter()) {
        let (yr, yi) = (p.re.to_f64(), p.im.to_f64());
        let (kr, ki) = (q.re.to_f64(), q.im.to_f64());
        let y2 = yr * yr + yi * yi;
        let s = kr * kr + ki * ki;
        let d = s + lambda;
        let r = lambda / d;
        rho2 += y2 * r * r;
        eta2 += y2 * s / (d * d);
    }
    if rho2 > 0.0 && eta2 > 0.0 && rho2.is_finite() && eta2.is_finite() {
        Some((0.5 * libm::log(rho2), 0.5 * libm::log(eta2)))
    } else {
        None
    }
}

fn curvature(p: [(f64, f64); 3], h: f64) -> f64 {
    let [(l0, e0), (l1, e1), (l2, e2)] = p;
    let (dl, de) = ((l2 - l0) / (2.0 * h), (e2 - e0) / (2.0 * h));
    let (ddl, dde) = (
        (l2 - 2.0 * l1 + l0) / (h * h),
        (e2 - 2.0 * e1 + e0) / (h * h),
    );
    let den = dl * dl + de * de;
    (dl * dde - ddl * de) / (den * libm::sqrt(den))
}

fn no_corner() -> Error {
    invalid("y", "the L-curve has no corner")
}

/// The strength at the corner, from the DFTs `a` of `y` and `b` of `k`.
fn corner<T: Float>(a: &[Complex<T>], b: &[Complex<T>]) -> Result<f64, Error> {
    let smax = b
        .iter()
        .map(|q| q.re.to_f64() * q.re.to_f64() + q.im.to_f64() * q.im.to_f64())
        .fold(0.0_f64, f64::max);
    if !(smax > 0.0 && smax.is_finite()) {
        return Err(no_corner());
    }
    let ln10 = libm::log(10.0);
    let t_lo = libm::log(smax) + LOG10_LO * ln10;
    let h = (LOG10_HI - LOG10_LO) * ln10 / index_f64(GRID - 1);
    let mut pts = [(0.0, 0.0); 3];
    let mut ks = [f64::NAN; 3];
    let (mut best, mut best_ks, mut best_at) = (f64::NEG_INFINITY, [f64::NAN; 3], 0_usize);
    let mut max_all = f64::NEG_INFINITY;
    for i in 0..GRID {
        let t = t_lo + h * index_f64(i);
        let p = log_norms(a, b, libm::exp(t)).ok_or_else(no_corner)?;
        pts = [pts[1], pts[2], p];
        if i < 2 {
            continue;
        }
        let kappa = curvature(pts, h);
        if !kappa.is_finite() {
            return Err(no_corner());
        }
        ks = [ks[1], ks[2], kappa];
        max_all = max_all.max(kappa);
        // The curvature at grid index i - 1 is `ks[1]`; it has both neighbours when i >= 3.
        if i >= 3 && ks[1] > best {
            best = ks[1];
            best_ks = ks;
            best_at = i - 1;
        }
    }
    if best.partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater) || best < max_all {
        return Err(no_corner());
    }
    let [ka, kb, kc] = best_ks;
    let den = ka - 2.0 * kb + kc;
    let delta = if den < 0.0 {
        (0.5 * (ka - kc) / den).clamp(-1.0, 1.0)
    } else {
        0.0
    };
    Ok(libm::exp(t_lo + h * (index_f64(best_at) + delta)))
}

fn check<S: Sample>(y: &[S], k: &[S]) -> Result<usize, Error> {
    if !y.len().is_power_of_two() {
        return Err(invalid("y", "length must be a nonzero power of two"));
    }
    if k.is_empty() || k.len() > y.len() {
        return Err(invalid("k", "must be nonempty and no longer than y"));
    }
    Ok(y.len())
}

/// The strength at the corner of the L-curve (see the module text), no output written.
fn choose<S: Sample>(y: &[S], k: &[S], scratch: &mut [Complex<S::Real>]) -> Result<S::Real, Error> {
    let n = check(y, k)?;
    at_least("scratch", scratch.len(), wiener_scratch_len(n)?)?;
    let (a, b, w) = split_scratch(scratch, n)?;
    load(a, y, false);
    load(b, k, false);
    fft(a, w, false)?;
    fft(b, w, false)?;
    Ok(S::Real::from_f64(corner(a, b)?))
}

/// Estimates a record before a known filter blurred it, and picks the smoothing strength itself.
/// Use it when you have no good value for the strength.
///
/// **How it fits:** Use [`tikhonov_gcv`](crate::wiener::tikhonov_gcv) to compare strengths with a
/// different score. [`tikhonov_lcurve_u`] also propagates observation uncertainties. Read about
/// [L-curve method](https://en.wikipedia.org/wiki/L-curve) on English Wikipedia.
///
/// Tikhonov deconvolution of `y` by `k` with the strength `lambda` at the corner of the L-curve.
/// Writes the estimate to `out[..n]` (the estimate of [`wiener_deconvolve`] with
/// `snr = 1 / lambda`) and returns `lambda`.
///
/// # Errors
/// Checked in this order: `y` length a nonzero power of two (name `y`); `k` nonempty and not
/// longer than `y` (name `k`); `scratch` short (name `scratch`); the curve has no corner
/// (name `y`); `out` short (name `out`).
///
/// # Examples
/// ```
/// use ricemath_conv::{Complex, lcurve::tikhonov_lcurve};
/// // A zero signal has no L-curve.
/// let r = tikhonov_lcurve(&[0.0_f64; 4], &[1.0], &mut [0.0; 4], &mut [Complex::ZERO; 8]);
/// assert!(r.is_err());
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/lcurve.md#tikhonov_lcurve`.
/// - `Hansen`, Textbook on discrete inverse problems (L-curve choice of the regularization strength); role: algorithm; locator: missing; no source text was read.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn tikhonov_lcurve<S: Sample>(
    y: &[S],
    k: &[S],
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<S::Real, Error> {
    let lambda = choose(y, k, scratch)?;
    at_least("out", out.len(), y.len())?;
    wiener_deconvolve(y, k, S::Real::ONE / lambda, out, scratch)?;
    Ok(lambda)
}

/// Does the same as `tikhonov_lcurve` and also tells you how uncertain each estimated sample is.
/// Use it when each observation has a known uncertainty.
///
/// **How it fits:** Use [`tikhonov_lcurve`] when uncertainties are not needed. [`wiener_deconvolve_u`]
/// propagates uncertainties for a supplied strength instead. Read about [L-curve
/// method](https://en.wikipedia.org/wiki/L-curve) on English Wikipedia.
///
/// [`tikhonov_lcurve`] and the standard uncertainty `out_std` of each output from the
/// uncertainty `std_dev` of `y` (one value or one for each sample; the kernel and the strength
/// have none). `work` needs `2 y.len()`; `out_std` needs `y.len()`.
///
/// # Errors
/// The errors of [`tikhonov_lcurve`]; `std_dev`, `out_std` or `work` unusable (name `std_dev`
/// for a negative, non-finite or wrongly sized value).
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/lcurve.md#tikhonov_lcurve_u`.
/// - `Hansen`, Textbook on discrete inverse problems (L-curve choice of the regularization strength); role: see-also; locator: missing; no source text was read.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn tikhonov_lcurve_u<S: Sample<Real = S> + Float>(
    y: &[S],
    k: &[S],
    std_dev: &[S],
    out: &mut [S],
    out_std: &mut [S],
    work: &mut [S],
    scratch: &mut [Complex<S>],
) -> Result<S, Error> {
    let lambda = choose(y, k, scratch)?;
    wiener_deconvolve_u(
        y,
        k,
        <S as Float>::ONE / lambda,
        std_dev,
        out,
        out_std,
        work,
        scratch,
    )?;
    Ok(lambda)
}
