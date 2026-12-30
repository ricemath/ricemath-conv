//! Output uncertainties of convolution, correlation and Wiener deconvolution.
//!
//! Status: real samples (`f32`, `f64`) only. Complex samples (variance of the real part, of the
//! imaginary part and their covariance) are not written yet.
//!
//! `std_dev` is the standard uncertainty of each sample of the signal, in the unit of the sample:
//! one value for all samples (a slice of length 1) or one value for each sample. `std_dev_k` is the
//! same for the kernel. Each value is finite and not negative, else the error names the parameter.
//! A zero is allowed. The errors of two samples are independent.
//!
//! For independent errors the output of a linear transform `y = A x` has the exact variance
//! `var(y_k) = sum_j (A_kj s_j)^2`. For `y = x * k` with both inputs uncertain:
//!
//! ```text
//! var = conv(sx^2, k^2) + conv(x^2, sk^2) + conv(sx^2, sk^2)
//!     = conv(sx^2, k^2 + sk^2) + conv(x^2, sk^2)
//! ```
//!
//! A correlation uses the same sums with `correlate` of the squares. The FFT forms compute the
//! sums with the FFT form of the same name; a small negative value from round-off becomes zero.
//! The output is the standard uncertainty (the square root). The value part has the same bits as
//! the function without uncertainty, and zero `std_dev` and `std_dev_k` give zero uncertainty.
//!
//! The `work` slice holds the squares: its length is [`u_work_len`] (`2 nx + 2 nk + nout`).
//!
//! Deconvolution: with a fixed filter `h` (real kernel, so `h` is real) the output is linear in
//! the measured signal, and the variance is the circular convolution of `sy^2` with `h^2`. The
//! kernel and the chosen regularisation have no uncertainty here, and the bias of the
//! regularisation is not in the number. `tikhonov_gcv_u` returns the score and its uncertainty by
//! the first derivative (the score is quadratic in `y`, so this is an approximation).
//!
//! `richardson_lucy` has no `_u` form: it is not linear and has no simple rule. To estimate its
//! uncertainty, run it repeatedly on copies of `y` with noise drawn with the standard
//! uncertainty `std_dev` (a fixed seed) and take the standard deviation of the outputs.

use crate::circular::{circular_convolve, circular_correlate};
use crate::complex::Complex;
use crate::direct::{convolve, correlate};
use crate::error::{Error, at_least, invalid};
use crate::fft::fft;
use crate::fftconv::{fftconvolve, fftcorrelate, load, split_scratch};
use crate::float::{Float, index_f64};
use crate::mode::{Mode, output_len, wiener_scratch_len};
use crate::overlap_add::{oaconvolve, oacorrelate};
use crate::sample::Sample;
use crate::wiener::{tikhonov_gcv, wiener_deconvolve, wiener_deconvolve_nsr};

/// The standard uncertainties of the signal and of the kernel (see the module text).
#[derive(Clone, Copy, Debug)]
pub struct StdDevs<'a, S> {
    /// Standard uncertainty of each sample of the signal, or one value for all.
    pub std_dev: &'a [S],
    /// Standard uncertainty of each sample of the kernel, or one value for all.
    pub std_dev_k: &'a [S],
}

/// Gives the size of the work space that the `_u` functions need. Call it before reserving the
/// real work buffer.
///
/// **How it fits:** Use this before [`convolve_u`] or [`correlate_u`]. Circular forms use the separate
/// work count stated in their inputs. Read about [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// Length of the `work` slice of the convolution and correlation `_u` functions.
///
/// # Errors
/// The errors of [`output_len`].
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/uncertainty.md#u_work_len`.
pub fn u_work_len(nx: usize, nk: usize, mode: Mode) -> Result<usize, Error> {
    let nout = output_len(nx, nk, mode)?;
    nx.checked_mul(2)
        .and_then(|a| a.checked_add(nk.checked_mul(2)?))
        .and_then(|a| a.checked_add(nout))
        .ok_or_else(crate::error::too_large)
}

fn check_sd<S: Sample<Real = S> + Float>(
    name: &'static str,
    sd: &[S],
    n: usize,
) -> Result<(), Error> {
    if sd.len() != 1 && sd.len() != n {
        return Err(invalid(
            name,
            "needs one value or one value for each sample",
        ));
    }
    if sd
        .iter()
        .any(|v| !Float::is_finite(*v) || *v < <S as Float>::ZERO)
    {
        return Err(invalid(name, "values must be finite and not negative"));
    }
    Ok(())
}

fn sd_at<S: Sample<Real = S> + Float>(sd: &[S], i: usize) -> S {
    let at = if sd.len() == 1 { 0 } else { i };
    sd.get(at).copied().unwrap_or(<S as Float>::ZERO)
}

fn clamp_sqrt<S: Sample<Real = S> + Float>(v: S) -> S {
    if v > <S as Float>::ZERO {
        Float::sqrt(v)
    } else {
        <S as Float>::ZERO
    }
}

/// Shared core: `op` is the direct or FFT form (convolution or correlation) of the squares.
fn variance<S, Op>(
    x: &[S],
    k: &[S],
    sd: StdDevs<'_, S>,
    nout: usize,
    out_std: &mut [S],
    work: &mut [S],
    mut op: Op,
) -> Result<usize, Error>
where
    S: Sample<Real = S> + Float,
    Op: FnMut(&[S], &[S], &mut [S]) -> Result<usize, Error>,
{
    let (sx, sk) = (sd.std_dev, sd.std_dev_k);
    check_sd("std_dev", sx, x.len())?;
    check_sd("std_dev_k", sk, k.len())?;
    at_least("out_std", out_std.len(), nout)?;
    at_least("work", work.len(), 2 * x.len() + 2 * k.len() + nout)?;
    let (a1, r) = work.split_at_mut(x.len());
    let (a2, r) = r.split_at_mut(x.len());
    let (b1, r) = r.split_at_mut(k.len());
    let (b2, r) = r.split_at_mut(k.len());
    let t = r.split_at_mut(nout).0;
    for (i, ((p, q), v)) in a1.iter_mut().zip(a2.iter_mut()).zip(x).enumerate() {
        let s = sd_at(sx, i);
        *p = s * s;
        *q = *v * *v;
    }
    for (i, ((p, q), v)) in b1.iter_mut().zip(b2.iter_mut()).zip(k).enumerate() {
        let s = sd_at(sk, i);
        *q = s * s;
        *p = *v * *v + s * s;
    }
    op(a1, b1, t)?;
    op(a2, b2, out_std)?;
    for (o, v) in out_std.iter_mut().zip(t.iter()).take(nout) {
        *o = clamp_sqrt(*o + *v);
    }
    Ok(nout)
}

/// Combines nearby measurements with your chosen weights and gives the uncertainty of each
/// output. Use it when the measurements have known independent uncertainties.
///
/// **How it fits:** Use [`convolve`] when uncertainties are not needed. Reserve real work space with
/// [`u_work_len`]. Read about [Propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// Direct convolution and its output uncertainty. Returns the output length.
///
/// # Errors
/// The errors of [`convolve`]; `std_dev`, `std_dev_k`, `out_std` or `work` unusable.
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/uncertainty.md#convolve_u`.
pub fn convolve_u<S: Sample<Real = S> + Float>(
    x: &[S],
    k: &[S],
    sd: StdDevs<'_, S>,
    mode: Mode,
    out: &mut [S],
    out_std: &mut [S],
    work: &mut [S],
) -> Result<usize, Error> {
    let n = convolve(x, k, mode, out)?;
    variance(x, k, sd, n, out_std, work, |a, b, o| {
        convolve(a, b, mode, o)
    })
}

/// Shows where a known pattern matches your measurements and gives the uncertainty of each
/// output. Use it when the measurements have known independent uncertainties.
///
/// **How it fits:** Use [`correlate`] when uncertainties are not needed. Reserve real work space with
/// [`u_work_len`]. Read about [Propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// Direct correlation and its output uncertainty. Returns the output length.
///
/// # Errors
/// The errors of [`correlate`]; `std_dev`, `std_dev_k`, `out_std` or `work` unusable.
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/uncertainty.md#correlate_u`.
pub fn correlate_u<S: Sample<Real = S> + Float>(
    x: &[S],
    k: &[S],
    sd: StdDevs<'_, S>,
    mode: Mode,
    out: &mut [S],
    out_std: &mut [S],
    work: &mut [S],
) -> Result<usize, Error> {
    let n = correlate(x, k, mode, out)?;
    variance(x, k, sd, n, out_std, work, |a, b, o| {
        correlate(a, b, mode, o)
    })
}

/// Applies your filter to a whole signal with a fast transform and gives the uncertainty of each
/// output. Use it when the measurements have known independent uncertainties.
///
/// **How it fits:** Use [`fftconvolve`] when uncertainties are not needed. Reserve real work space with
/// [`u_work_len`]. Read about [Propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// FFT convolution and its output uncertainty (the three terms by FFT).
///
/// # Errors
/// The errors of [`fftconvolve`]; `std_dev`, `std_dev_k`, `out_std` or `work` unusable.
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/uncertainty.md#fftconvolve_u`.
pub fn fftconvolve_u<S: Sample<Real = S> + Float>(
    x: &[S],
    k: &[S],
    sd: StdDevs<'_, S>,
    mode: Mode,
    out: &mut [S],
    out_std: &mut [S],
    work: &mut [S],
    scratch: &mut [Complex<S>],
) -> Result<usize, Error> {
    let n = fftconvolve(x, k, mode, out, scratch)?;
    variance(x, k, sd, n, out_std, work, |a, b, o| {
        fftconvolve(a, b, mode, o, scratch)
    })
}

/// Compares a pattern with a whole signal with a fast transform and gives the uncertainty of each
/// output. Use it when the measurements have known independent uncertainties.
///
/// **How it fits:** Use [`fftcorrelate`] when uncertainties are not needed. Reserve real work space
/// with [`u_work_len`]. Read about [Propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// FFT correlation and its output uncertainty. Not part of the task list, but the same rule.
///
/// # Errors
/// The errors of [`fftcorrelate`]; `std_dev`, `std_dev_k`, `out_std` or `work` unusable.
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/uncertainty.md#fftcorrelate_u`.
pub fn fftcorrelate_u<S: Sample<Real = S> + Float>(
    x: &[S],
    k: &[S],
    sd: StdDevs<'_, S>,
    mode: Mode,
    out: &mut [S],
    out_std: &mut [S],
    work: &mut [S],
    scratch: &mut [Complex<S>],
) -> Result<usize, Error> {
    let n = fftcorrelate(x, k, mode, out, scratch)?;
    variance(x, k, sd, n, out_std, work, |a, b, o| {
        fftcorrelate(a, b, mode, o, scratch)
    })
}

/// Filters a long record in smaller pieces and gives the uncertainty of each output. Use it when
/// the measurements have known independent uncertainties.
///
/// **How it fits:** Use [`oaconvolve`] when uncertainties are not needed. Reserve real work space with
/// [`u_work_len`]. Read about [Propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// Overlap-add convolution and its output uncertainty.
///
/// # Errors
/// The errors of [`oaconvolve`]; `std_dev`, `std_dev_k`, `out_std` or `work` unusable.
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/uncertainty.md#oaconvolve_u`.
pub fn oaconvolve_u<S: Sample<Real = S> + Float>(
    x: &[S],
    k: &[S],
    sd: StdDevs<'_, S>,
    mode: Mode,
    out: &mut [S],
    out_std: &mut [S],
    work: &mut [S],
    scratch: &mut [Complex<S>],
) -> Result<usize, Error> {
    let n = oaconvolve(x, k, mode, out, scratch)?;
    variance(x, k, sd, n, out_std, work, |a, b, o| {
        oaconvolve(a, b, mode, o, scratch)
    })
}

/// Searches a long record for a short pattern in smaller pieces and gives the uncertainty of each
/// output. Use it when the measurements have known independent uncertainties.
///
/// **How it fits:** Use [`oacorrelate`] when uncertainties are not needed. Reserve real work space with
/// [`u_work_len`]. Read about [Propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// Overlap-add correlation and its output uncertainty.
///
/// # Errors
/// The errors of [`oacorrelate`]; `std_dev`, `std_dev_k`, `out_std` or `work` unusable.
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/uncertainty.md#oacorrelate_u`.
pub fn oacorrelate_u<S: Sample<Real = S> + Float>(
    x: &[S],
    k: &[S],
    sd: StdDevs<'_, S>,
    mode: Mode,
    out: &mut [S],
    out_std: &mut [S],
    work: &mut [S],
    scratch: &mut [Complex<S>],
) -> Result<usize, Error> {
    let n = oacorrelate(x, k, mode, out, scratch)?;
    variance(x, k, sd, n, out_std, work, |a, b, o| {
        oacorrelate(a, b, mode, o, scratch)
    })
}

/// Filters a repeating record and gives the uncertainty of each output. Use it when the
/// measurements have known independent uncertainties.
///
/// **How it fits:** Use [`circular_convolve`] when uncertainties are not needed. Reserve the work count
/// stated below for the circular form. Read about [Propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// Circular convolution and its output uncertainty; `work` needs `3 x.len() + 2 k.len()`.
///
/// # Errors
/// The errors of [`circular_convolve`]; `std_dev`, `std_dev_k`, `out_std` or `work` unusable.
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/uncertainty.md#circular_convolve_u`.
pub fn circular_convolve_u<S: Sample<Real = S> + Float>(
    x: &[S],
    k: &[S],
    sd: StdDevs<'_, S>,
    out: &mut [S],
    out_std: &mut [S],
    work: &mut [S],
) -> Result<usize, Error> {
    let n = circular_convolve(x, k, out)?;
    variance(x, k, sd, n, out_std, work, |a, b, o| {
        circular_convolve(a, b, o)
    })
}

/// Finds pattern matches in a repeating record and gives the uncertainty of each output. Use it
/// when the measurements have known independent uncertainties.
///
/// **How it fits:** Use [`circular_correlate`] when uncertainties are not needed. Reserve the work
/// count stated below for the circular form. Read about [Propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// Circular correlation and its output uncertainty; `work` needs `3 x.len() + 2 k.len()`.
///
/// # Errors
/// The errors of [`circular_correlate`]; `std_dev`, `std_dev_k`, `out_std` or `work` unusable.
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/uncertainty.md#circular_correlate_u`.
pub fn circular_correlate_u<S: Sample<Real = S> + Float>(
    x: &[S],
    k: &[S],
    sd: StdDevs<'_, S>,
    out: &mut [S],
    out_std: &mut [S],
    work: &mut [S],
) -> Result<usize, Error> {
    let n = circular_correlate(x, k, out)?;
    variance(x, k, sd, n, out_std, work, |a, b, o| {
        circular_correlate(a, b, o)
    })
}

/// Variance of the Wiener-type output: `h = IDFT(conj(K) / (|K|^2 + lambda_f))`, then the circular
/// convolution of `sy^2` with `h^2`. `lambda` gives the regularisation of each bin.
fn filter_variance<S, L>(
    k: &[S],
    sy: &[S],
    lambda: L,
    out_std: &mut [S],
    work: &mut [S],
    scratch: &mut [Complex<S>],
) -> Result<usize, Error>
where
    S: Sample<Real = S> + Float,
    L: Fn(usize) -> S,
{
    let n = out_std.len().min(work.len() / 2);
    let (a, b, w) = split_scratch(scratch, n)?;
    load(b, k, false);
    fft(b, w, false)?;
    for (f, (p, q)) in a.iter_mut().zip(b.iter()).enumerate() {
        let d = q.re * q.re + q.im * q.im + lambda(f);
        *p = Complex::new(q.re / d, -q.im / d);
    }
    fft(a, w, true)?;
    let inv = <S as Float>::from_f64(1.0 / index_f64(n));
    let (s2, h2) = work.split_at_mut(n);
    for (i, ((p, q), c)) in s2.iter_mut().zip(h2.iter_mut()).zip(a.iter()).enumerate() {
        let s = sd_at(sy, i);
        *p = s * s;
        let h = c.re * inv;
        *q = h * h;
    }
    circular_convolve(s2, h2, out_std)?;
    for o in out_std.iter_mut().take(n) {
        *o = clamp_sqrt(*o);
    }
    Ok(n)
}

/// Estimates a record before a known filter changed it and gives the uncertainty of each output.
/// Use it when the measurements have known independent uncertainties.
///
/// **How it fits:** Use [`wiener_deconvolve`] for the value-only estimate. [`wiener_scratch_len`] sizes
/// the complex scratch in addition to the real work buffer. Read about [Propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// Wiener deconvolution and its output uncertainty from the uncertainty `std_dev` of `y`.
/// `work` needs `2 y.len()`; `out_std` needs `y.len()`. The kernel and `snr` have no uncertainty.
///
/// # Errors
/// The errors of [`wiener_deconvolve`]; `std_dev`, `out_std` or `work` unusable.
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/uncertainty.md#wiener_deconvolve_u`.
pub fn wiener_deconvolve_u<S: Sample<Real = S> + Float>(
    y: &[S],
    k: &[S],
    snr: S,
    std_dev: &[S],
    out: &mut [S],
    out_std: &mut [S],
    work: &mut [S],
    scratch: &mut [Complex<S>],
) -> Result<usize, Error> {
    let n = wiener_deconvolve(y, k, snr, out, scratch)?;
    check_sd("std_dev", std_dev, n)?;
    at_least("out_std", out_std.len(), n)?;
    at_least("work", work.len(), 2 * n)?;
    let lambda = <S as Float>::ONE / snr;
    filter_variance(
        k,
        std_dev,
        |_| lambda,
        out_std.split_at_mut(n).0,
        work.split_at_mut(2 * n).0,
        scratch,
    )
}

/// Estimates a record before filtering with a different noise level for each frequency and gives
/// the uncertainty of each output. Use it when the measurements have known independent
/// uncertainties.
///
/// **How it fits:** Use [`wiener_deconvolve_nsr`] for the value-only estimate. [`wiener_scratch_len`]
/// sizes the complex scratch in addition to the real work buffer. Read about [Propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// Wiener deconvolution with a noise-to-signal ratio for each bin, and its output uncertainty.
///
/// # Errors
/// The errors of [`wiener_deconvolve_nsr`]; `std_dev`, `out_std` or `work` unusable.
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/uncertainty.md#wiener_deconvolve_nsr_u`.
pub fn wiener_deconvolve_nsr_u<S: Sample<Real = S> + Float>(
    y: &[S],
    k: &[S],
    nsr: &[S],
    std_dev: &[S],
    out: &mut [S],
    out_std: &mut [S],
    work: &mut [S],
    scratch: &mut [Complex<S>],
) -> Result<usize, Error> {
    let n = wiener_deconvolve_nsr(y, k, nsr, out, scratch)?;
    check_sd("std_dev", std_dev, n)?;
    at_least("out_std", out_std.len(), n)?;
    at_least("work", work.len(), 2 * n)?;
    filter_variance(
        k,
        std_dev,
        |f| nsr.get(f).copied().unwrap_or(<S as Float>::ONE),
        out_std.split_at_mut(n).0,
        work.split_at_mut(2 * n).0,
        scratch,
    )
}

/// Scores a smoothing setting and estimates the uncertainty of that score. Use it to compare
/// settings when measurement errors are known.
///
/// **How it fits:** Use [`tikhonov_gcv`] for a score alone. [`wiener_deconvolve_u`] instead returns
/// recovered samples and their uncertainties. Read about [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// The Tikhonov GCV score and its standard uncertainty by the first derivative.
/// The score is `num / tr^2` with `num = y^T M y`, `M` circulant with the symbol `r_f^2`
/// (`r_f = lambda / (|K_f|^2 + lambda)`); the gradient is `2 n M y / tr^2` (the DFT is not normalised), and
/// `var = sum (grad_i sy_i)^2`. `work` needs `2 y.len()`. Returns `(score, std)`.
///
/// # Errors
/// The errors of [`tikhonov_gcv`]; `std_dev` or `work` unusable.
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/uncertainty.md#tikhonov_gcv_u`.
/// - `Hansen`, Textbook on discrete inverse problems (L-curve choice of the regularization strength); role: algorithm; locator: missing; no source text was read.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn tikhonov_gcv_u<S: Sample<Real = S> + Float>(
    y: &[S],
    k: &[S],
    lambda: S,
    std_dev: &[S],
    work: &mut [S],
    scratch: &mut [Complex<S>],
) -> Result<(S, S), Error> {
    let score = tikhonov_gcv(y, k, lambda, scratch)?;
    let n = y.len();
    check_sd("std_dev", std_dev, n)?;
    at_least("work", work.len(), 2 * n)?;
    let (a, b, w) = split_scratch(scratch, n)?;
    load(b, k, false);
    fft(b, w, false)?;
    let mut tr = <S as Float>::ZERO;
    for (p, q) in a.iter_mut().zip(b.iter()) {
        let d = q.re * q.re + q.im * q.im + lambda;
        let r = lambda / d;
        tr = tr + r;
        *p = Complex::new(r * r, <S as Float>::ZERO);
    }
    fft(a, w, true)?;
    let inv = <S as Float>::from_f64(1.0 / index_f64(n));
    let (m, g) = work.split_at_mut(n);
    for (p, q) in m.iter_mut().zip(a.iter()) {
        *p = q.re * inv;
    }
    circular_convolve(y, m, g.split_at_mut(n).0)?;
    let mut var = <S as Float>::ZERO;
    for (i, v) in g.iter().take(n).enumerate() {
        let d = <S as Float>::from_f64(2.0 * index_f64(n)) * *v * sd_at(std_dev, i) / (tr * tr);
        var = var + d * d;
    }
    Ok((score, clamp_sqrt(var)))
}

/// Silences the unused-import check for helpers used only by some builds.
const _: fn(usize) -> Result<usize, Error> = wiener_scratch_len;
