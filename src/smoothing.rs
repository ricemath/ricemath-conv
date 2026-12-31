//! Smoothing: Savitzky-Golay coefficients and filter, and Gaussian filters in 1, 2 and 3
//! dimensions.
//!
//! The specification is in `spec/smoothing.yaml` and the tests are in `tests/smoothing.rs`. The
//! equations come from the definitions below; no paper and no other library were read (`read:
//! none`, `locator: missing`).
//!
//! # Definitions
//!
//! **Savitzky-Golay.** A window of odd length `w = 2 m + 1` holds the samples at offsets
//! `j = -m ..= m`. The least-squares polynomial of degree `p < w` through the window is
//! `q(t) = sum_k a_k P_k(t)`, with the discrete orthogonal polynomials `P_0 = 1`, `P_1 = t`,
//! `P_{k+1} = t P_k - b_k P_{k-1}`, `b_k = N_k / N_{k-1}`, `N_k = sum_j P_k(j)^2`. These are
//! orthogonal on the window offsets, so `a_k = sum_j y_j P_k(j) / N_k`. The output is the
//! derivative of order `d <= p` of `q` at the evaluation offset `q0`, divided by `delta^d`
//! (`delta` is the sample distance):
//!
//! ```text
//! c_j = (1 / delta^d) sum_k P_k(j) P_k^(d)(q0) / N_k,      y = sum_j c_j x[n + j]
//! ```
//!
//! The centre value is `q0 = 0`. With the edge mode [`Edge::Polynomial`] the first and the last `m`
//! outputs use the same fit of the first (last) `w` samples, evaluated at their own offset `q0`.
//! The filter returns a polynomial of degree `p` unchanged (and its exact derivative) because the
//! fit reproduces it.
//!
//! **Gaussian.** With `g(i) = exp(-i^2 / (2 s^2))`, `r = ceil(truncate s)` and
//! `S = sum_{i=-r..r} g(i)`, the kernel of order 0, 1, 2 is `g/S`, `-(i / s^2) g/S` and
//! `(i^2 / s^4 - 1 / s^2) g/S` (the derivative of the continuous Gaussian, sampled). The order 0
//! weights add up to 1. The output is `y[n] = sum_i k(i) x[n - i]`: the derivative orders give the
//! derivative of the smoothed signal in units of the signal per sample. Orders 1 and 2 are
//! sampled, not corrected: their sums are close to, not exactly, zero, and a ramp gives a slope
//! close to 1; the error is small for `s >= 1` and `truncate >= 3`. The 2-D and 3-D filters
//! apply the 1-D filter along each axis in turn (separable); this equals the direct sum with the
//! product kernel.
//!
//! **Edge modes** ([`Edge`]): for an index outside `0..n` the value is, with `x = a b c d`,
//! `Reflect`: `d c b a | a b c d | d c b a`; `Nearest`: the end sample; `Constant`: the value
//! `cval`; `Periodic`: the signal repeated. `Polynomial` is for Savitzky-Golay only.
//!
//! # When to use which
//!
//! * [`savgol_filter`]: smooth a noisy curve and keep peaks (degree 2 to 4), or get a derivative.
//! * [`gaussian_filter_1d`], [`gaussian_filter_2d`], [`gaussian_filter_3d`]: a smooth, ringing-free
//!   blur or its derivative, for a signal, an image or a volume.
//!
//! Uncertainties: the filters are linear, so the exact first-order standard deviation for
//! independent sample errors is available in [`savgol_filter_u`] and [`gaussian_filter_1d_u`]; a
//! sample used twice by an edge mode counts with the sum of its weights.
//!
//! The functions use real samples (`f32`, `f64`), allocate nothing and use `libm`. The
//! Savitzky-Golay work memory is `f64`.

use crate::error::{Error, at_least, invalid, not_empty, too_large};
use crate::float::{Float, index_f64};

/// What a filter reads beyond the ends of the signal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Edge {
    /// The signal mirrored at each end, the end sample repeated: `d c b a | a b c d | d c b a`.
    Reflect,
    /// The end sample repeated.
    Nearest,
    /// The value `cval`.
    Constant,
    /// The signal repeated with period `n`.
    Periodic,
    /// Savitzky-Golay only: the first and last `window / 2` outputs come from the polynomial
    /// fitted to the first (last) `window` samples. Gaussian filters give an error.
    Polynomial,
}

/// The index of the source sample, or `None` for the constant value.
fn source(i: isize, n: isize, edge: Edge) -> Option<usize> {
    let s = match edge {
        Edge::Constant | Edge::Polynomial => {
            if i < 0 || i >= n {
                return None;
            }
            i
        }
        Edge::Nearest => i.clamp(0, n - 1),
        Edge::Periodic => i.rem_euclid(n),
        Edge::Reflect => {
            let r = i.rem_euclid(2 * n);
            if r >= n { 2 * n - 1 - r } else { r }
        }
    };
    usize::try_from(s).ok()
}

fn to_isize(n: usize) -> Result<isize, Error> {
    match isize::try_from(n) {
        Ok(v) if v < isize::MAX / 8 => Ok(v),
        _ => Err(too_large()),
    }
}

fn signed(a: usize, b: usize) -> isize {
    let (x, y) = (isize::try_from(a), isize::try_from(b));
    x.unwrap_or(0) - y.unwrap_or(0)
}

// ---------------------------------------------------------------- Savitzky-Golay

fn check_sg(window: usize, degree: usize, deriv: usize) -> Result<(), Error> {
    if window == 0 || window % 2 == 0 {
        return Err(invalid("window", "must be odd and at least 1"));
    }
    if degree >= window {
        return Err(invalid("degree", "must be less than window"));
    }
    if deriv > degree {
        return Err(invalid("deriv", "must not exceed degree"));
    }
    Ok(())
}

fn check_samples<T: Float>(x: &[T], cval: T) -> Result<(), Error> {
    if !x.iter().all(|v| v.is_finite()) {
        return Err(invalid("x", "must be finite"));
    }
    if cval.is_finite() {
        Ok(())
    } else {
        Err(invalid("cval", "must be finite"))
    }
}

fn check_delta<T: Float>(delta: T) -> Result<(), Error> {
    if delta.is_finite() && delta > T::ZERO && (1.0 / delta.to_f64()).is_finite() {
        Ok(())
    } else {
        Err(invalid("delta", "must be finite and positive"))
    }
}

/// `P_k(t)` by the three-term recurrence; `beta[k]` is `b_k`.
fn poly_at(beta: &[f64], k: usize, t: f64) -> f64 {
    if k == 0 {
        return 1.0;
    }
    let (mut p0, mut p1) = (1.0, t);
    for b in beta.iter().take(k).skip(1) {
        let next = t * p1 - *b * p0;
        p0 = p1;
        p1 = next;
    }
    p1
}

/// Fills `beta` and `nrm` (`N_k`) for `k = 0..=p`.
fn norms(w: usize, beta: &mut [f64], nrm: &mut [f64]) {
    let m = w / 2;
    if let Some(n0) = nrm.first_mut() {
        *n0 = index_f64(w);
    }
    for k in 1..nrm.len() {
        let mut s = 0.0;
        for t in 0..w {
            let v = poly_at(beta, k, index_f64(t) - index_f64(m));
            s += v * v;
        }
        let prev = nrm.get(k - 1).copied().unwrap_or(1.0);
        if let Some(n) = nrm.get_mut(k) {
            *n = s;
        }
        if let Some(b) = beta.get_mut(k) {
            *b = s / prev;
        }
    }
}

/// One step of the derivative table: row `o` of `out` is `P_{k+1}^(o)(q)`.
fn next_row(cur: &[f64], prev: &[f64], b: f64, q: f64, out: &mut [f64]) {
    let mut below = 0.0;
    for (o, (n, (c, p))) in out.iter_mut().zip(cur.iter().zip(prev)).enumerate() {
        *n = q * *c + index_f64(o) * below - b * *p;
        below = *c;
    }
}

/// Fills `dk[k] = P_k^(d)(q)` for every `k`. `rows` holds three rows of `d + 1` values.
fn derivs(beta: &[f64], d: usize, q: f64, dk: &mut [f64], rows: &mut [f64]) {
    let (r0, rest) = rows.split_at_mut(d + 1);
    let (r1, rest) = rest.split_at_mut(d + 1);
    let (r2, _) = rest.split_at_mut(d + 1);
    r0.fill(0.0);
    r1.fill(0.0);
    if let Some(v) = r1.first_mut() {
        *v = 1.0;
    }
    for (k, out) in dk.iter_mut().enumerate() {
        *out = r1.get(d).copied().unwrap_or(0.0);
        let b = beta.get(k).copied().unwrap_or(0.0);
        next_row(r1, r0, b, q, r2);
        r0.copy_from_slice(r1);
        r1.copy_from_slice(r2);
    }
}

/// Writes the `w` weights `c_j` (`j = -m ..= m`, `coef[t]` is offset `t - m`) for the derivative
/// of order `d` at the offset `q`. `work` holds `6 (p + 1)` values.
fn sg_weights(
    w: usize,
    p: usize,
    d: usize,
    delta: f64,
    q: f64,
    coef: &mut [f64],
    work: &mut [f64],
) {
    let (beta, rest) = work.split_at_mut(p + 1);
    let (nrm, rest) = rest.split_at_mut(p + 1);
    let (dk, rows) = rest.split_at_mut(p + 1);
    beta.fill(0.0);
    norms(w, beta, nrm);
    derivs(beta, d, q, dk, rows);
    let scale = 1.0 / libm::pow(delta, index_f64(d));
    let m = w / 2;
    for (t, c) in coef.iter_mut().enumerate().take(w) {
        let j = index_f64(t) - index_f64(m);
        let (mut p0, mut p1, mut acc) = (0.0, 1.0, 0.0);
        for ((n, b), dv) in nrm.iter().zip(beta.iter()).zip(dk.iter()) {
            acc += p1 * *dv / *n;
            let next = j * p1 - *b * p0;
            p0 = p1;
            p1 = next;
        }
        *c = acc * scale;
    }
}

/// Tells you how many `f64` values of work memory [`savgol_coeffs`] needs. Use it to size `work`.
///
/// **How it fits:** Call it before [`savgol_coeffs`]; [`savgol_filter_work_len`] gives the size for
/// the filter. Read about [Savitzky-Golay
/// filters](https://en.wikipedia.org/wiki/Savitzky%E2%80%93Golay_filter) on English Wikipedia.
///
/// Returns `window + 6 (degree + 1)`. Errors: `window` even or zero, `degree` not less than
/// `window` (`InvalidInput`), a length that does not fit in `usize` (`NoValue`).
///
/// # Errors
///
/// An argument is not valid (the error names it), or the length does not fit in `usize`.
///
/// ```
/// use ricemath_conv::smoothing::savgol_coeffs_work_len;
/// assert_eq!(savgol_coeffs_work_len(5, 2), Ok(23));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/smoothing.md#savgol_coeffs_work_len`.
pub fn savgol_coeffs_work_len(window: usize, degree: usize) -> Result<usize, Error> {
    check_sg(window, degree, 0)?;
    degree
        .checked_add(1)
        .and_then(|v| v.checked_mul(6))
        .and_then(|v| v.checked_add(window))
        .ok_or_else(too_large)
}

/// Tells you how many `f64` values of work memory [`savgol_filter`] needs. Use it to size `work`.
///
/// **How it fits:** Call it before [`savgol_filter`] or [`savgol_filter_u`]. Read about
/// [Savitzky-Golay filters](https://en.wikipedia.org/wiki/Savitzky%E2%80%93Golay_filter) on
/// English Wikipedia.
///
/// Returns `2 window + 6 (degree + 1)`. Errors as [`savgol_coeffs_work_len`].
///
/// # Errors
///
/// An argument is not valid (the error names it), or the length does not fit in `usize`.
///
/// ```
/// use ricemath_conv::smoothing::savgol_filter_work_len;
/// assert_eq!(savgol_filter_work_len(5, 2), Ok(28));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/smoothing.md#savgol_filter_work_len`.
pub fn savgol_filter_work_len(window: usize, degree: usize) -> Result<usize, Error> {
    savgol_coeffs_work_len(window, degree)?
        .checked_add(window)
        .ok_or_else(too_large)
}

/// Gives the Savitzky-Golay weights of a window. Use it to smooth or differentiate with your own
/// loop.
///
/// **How it fits:** [`savgol_filter`] applies the weights with edge handling. Read about
/// [Savitzky-Golay filters](https://en.wikipedia.org/wiki/Savitzky%E2%80%93Golay_filter) on
/// English Wikipedia.
///
/// Inputs: `window` odd, at least 1 (samples); `degree` less than `window`; `deriv` at most
/// `degree` (order of the derivative); `delta` finite and positive (the distance between samples,
/// in the unit of the axis; the weights then give the derivative per unit); `coeffs` at least
/// `window` long; `work` at least [`savgol_coeffs_work_len`]. Returns `window`. `coeffs[t]` is the
/// weight of the sample at offset `t - window / 2`; output `n` is
/// `sum_t coeffs[t] x[n + t - window / 2]`. Errors name the argument.
///
/// # Errors
///
/// An argument is not valid (the error names it).
///
/// ```
/// use ricemath_conv::smoothing::savgol_coeffs;
/// let (mut c, mut work) = ([0.0_f64; 5], [0.0_f64; 23]);
/// // Test numbers: window 5, degree 2, no derivative.
/// savgol_coeffs(5, 2, 0, 1.0, &mut c, &mut work).unwrap();
/// assert!((c[2] - 17.0 / 35.0).abs() < 1e-14);
/// ```
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/smoothing.md#savgol_coeffs`.
pub fn savgol_coeffs<T: Float>(
    window: usize,
    degree: usize,
    deriv: usize,
    delta: T,
    coeffs: &mut [T],
    work: &mut [f64],
) -> Result<usize, Error> {
    check_sg(window, degree, deriv)?;
    check_delta(delta)?;
    at_least("coeffs", coeffs.len(), window)?;
    at_least("work", work.len(), savgol_coeffs_work_len(window, degree)?)?;
    let (wt, scratch) = work.split_at_mut(window);
    sg_weights(window, degree, deriv, delta.to_f64(), 0.0, wt, scratch);
    for (o, v) in coeffs.iter_mut().zip(wt.iter()) {
        *o = T::from_f64(*v);
    }
    Ok(window)
}

/// The parameters of a Savitzky-Golay filter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SavgolSpec<T> {
    /// The window length in samples: odd, at least 1.
    pub window: usize,
    /// The polynomial degree: less than `window`.
    pub degree: usize,
    /// The derivative order: at most `degree`. 0 smooths.
    pub deriv: usize,
    /// The distance between samples, finite and positive (the unit of the axis).
    pub delta: T,
}

fn std_at<T: Float>(s: &[T], i: usize) -> f64 {
    let v = if s.len() == 1 { s.first() } else { s.get(i) };
    v.map_or(0.0, |v| v.to_f64())
}

/// The variance of one output: each distinct source sample counts once with the sum of its
/// weights; the constant value has no error.
fn var_taps<T: Float>(
    taps: usize,
    weight: impl Fn(usize) -> f64,
    src: impl Fn(usize) -> Option<usize>,
    std_dev: &[T],
) -> f64 {
    let mut var = 0.0;
    for t in 0..taps {
        let Some(s) = src(t) else { continue };
        if (0..t).any(|u| src(u) == Some(s)) {
            continue;
        }
        let mut total = 0.0;
        for u in t..taps {
            if src(u) == Some(s) {
                total += weight(u);
            }
        }
        let e = total * std_at(std_dev, s);
        var += e * e;
    }
    var
}

fn sg_core<T: Float>(
    x: &[T],
    spec: &SavgolSpec<T>,
    edge: Edge,
    cval: T,
    std_dev: &[T],
    out: &mut [T],
    out_std: &mut [T],
    work: &mut [f64],
) -> Result<usize, Error> {
    let SavgolSpec {
        window: w,
        degree: p,
        deriv: d,
        delta,
    } = *spec;
    check_sg(w, p, d)?;
    check_delta(delta)?;
    let n = x.len();
    not_empty("x", n)?;
    let nn = to_isize(n)?;
    if edge == Edge::Polynomial && n < w {
        return Err(invalid(
            "x",
            "must have at least window samples for the polynomial edge",
        ));
    }
    at_least("out", out.len(), n)?;
    at_least("work", work.len(), savgol_filter_work_len(w, p)?)?;
    let (central, rest) = work.split_at_mut(w);
    let (end_w, scratch) = rest.split_at_mut(w);
    let dl = delta.to_f64();
    sg_weights(w, p, d, dl, 0.0, central, scratch);
    let m = w / 2;
    let with_std = !std_dev.is_empty();
    for (i, o) in out.iter_mut().enumerate().take(n) {
        let (taps, first): (&[f64], isize) = if edge == Edge::Polynomial && (i < m || i + m >= n) {
            let s0 = if i < m { 0 } else { n - w };
            sg_weights(
                w,
                p,
                d,
                dl,
                index_f64(i) - index_f64(s0 + m),
                end_w,
                scratch,
            );
            (&*end_w, signed(s0, 0))
        } else {
            (&*central, signed(i, m))
        };
        let src = |t: usize| source(first + signed(t, 0), nn, edge);
        let mut acc = 0.0;
        for (t, c) in taps.iter().enumerate() {
            let v = src(t)
                .and_then(|s| x.get(s))
                .map_or(cval.to_f64(), |v| v.to_f64());
            acc += *c * v;
        }
        *o = T::from_f64(acc);
        if with_std {
            let var = var_taps(w, |t| taps.get(t).copied().unwrap_or(0.0), src, std_dev);
            if let Some(s) = out_std.get_mut(i) {
                *s = T::from_f64(libm::sqrt(var));
            }
        }
    }
    Ok(n)
}

/// Smooths a signal or takes its derivative with a Savitzky-Golay filter. Use it to reduce noise
/// and keep the height and width of peaks.
///
/// **How it fits:** Size `work` with [`savgol_filter_work_len`]; [`savgol_filter_u`] adds the
/// uncertainty; [`gaussian_filter_1d`] is the choice when no peak shape matters. Read about
/// [Savitzky-Golay filters](https://en.wikipedia.org/wiki/Savitzky%E2%80%93Golay_filter) on
/// English Wikipedia.
///
/// Inputs: `x` samples (any unit, not empty); `spec` the window, degree, derivative order and
/// sample distance (see [`SavgolSpec`]); `edge` what to read beyond the ends (use
/// [`Edge::Polynomial`] to fit the ends, which needs `x.len() >= window`); `cval` the value for
/// [`Edge::Constant`]; `out` at least `x.len()` long; `work` at least [`savgol_filter_work_len`]
/// `f64` values. Returns `x.len()`. The unit of the result is the unit of `x` per unit of the axis
/// to the power `deriv`. A polynomial of degree at most `degree` comes back unchanged (derivative:
/// exactly its derivative) up to rounding where the window is inside the signal, and with
/// [`Edge::Polynomial`] also at the ends. Errors name the argument: `window`, `degree`, `deriv`,
/// `delta`, `x`, `out`, `work`.
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length does not fit in `usize`.
///
/// ```
/// use ricemath_conv::smoothing::{Edge, SavgolSpec, savgol_filter};
/// let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
/// let (mut out, mut work) = ([0.0_f64; 7], [0.0_f64; 28]);
/// // Test numbers: a straight line has the slope 1 per sample.
/// let spec = SavgolSpec { window: 5, degree: 2, deriv: 1, delta: 1.0 };
/// savgol_filter(&x, &spec, Edge::Polynomial, 0.0, &mut out, &mut work).unwrap();
/// assert!(out.iter().all(|v| (v - 1.0).abs() < 1e-13));
/// ```
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/smoothing.md#savgol_filter`.
pub fn savgol_filter<T: Float>(
    x: &[T],
    spec: &SavgolSpec<T>,
    edge: Edge,
    cval: T,
    out: &mut [T],
    work: &mut [f64],
) -> Result<usize, Error> {
    if !x.iter().all(|v| v.is_finite()) {
        return Err(invalid("x", "must be finite"));
    }
    if !cval.is_finite() {
        return Err(invalid("cval", "must be finite"));
    }
    sg_core(x, spec, edge, cval, &[], out, &mut [], work)
}

/// Gives [`savgol_filter`] with the uncertainty of each output. Use it when each sample has a
/// standard uncertainty.
///
/// **How it fits:** The values are the bits of [`savgol_filter`]. Read about [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// `std_dev` (unit of `x`) has length 1 or `x.len()`, finite and not negative; independent
/// errors. `out_std[n] = sqrt(sum_s (W_s s_s)^2)` where `W_s` is the sum of the weights of the
/// source sample `s` (an edge mode may use a sample twice); exact for a linear filter. `cval` has
/// no error. `out_std` at least `x.len()` long. Other inputs and errors as [`savgol_filter`], plus
/// `std_dev` and `out_std`.
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length does not fit in `usize`.
///
/// ```
/// use ricemath_conv::smoothing::{Edge, SavgolSpec, savgol_filter_u};
/// let x = [1.0_f64, 2.0, 4.0, 3.0, 5.0];
/// let (mut out, mut sd, mut work) = ([0.0_f64; 5], [0.0_f64; 5], [0.0_f64; 28]);
/// let spec = SavgolSpec { window: 5, degree: 2, deriv: 0, delta: 1.0 };
/// savgol_filter_u(&x, &spec, Edge::Nearest, 0.0, &[0.1], &mut out, &mut sd, &mut work).unwrap();
/// assert!(sd.iter().all(|s| *s > 0.0 && *s < 0.1));
/// ```
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/smoothing.md#savgol_filter_u`.
pub fn savgol_filter_u<T: Float>(
    x: &[T],
    spec: &SavgolSpec<T>,
    edge: Edge,
    cval: T,
    std_dev: &[T],
    out: &mut [T],
    out_std: &mut [T],
    work: &mut [f64],
) -> Result<usize, Error> {
    check_std(std_dev, x.len())?;
    at_least("out_std", out_std.len(), x.len())?;
    sg_core(x, spec, edge, cval, std_dev, out, out_std, work)
}

fn check_std<T: Float>(std_dev: &[T], nx: usize) -> Result<(), Error> {
    if std_dev.len() != 1 && std_dev.len() != nx {
        return Err(invalid("std_dev", "must have length 1 or x.len()"));
    }
    if std_dev.iter().any(|s| !s.is_finite() || *s < T::ZERO) {
        return Err(invalid("std_dev", "must be finite and not negative"));
    }
    Ok(())
}

// ---------------------------------------------------------------- Gaussian

const TAPS_MAX: f64 = 1.0e7;

/// The smallest `r` with `r >= v` (`0 <= v <= TAPS_MAX`), found by bisection (no lossy cast).
fn ceil_usize(v: f64) -> usize {
    let (mut lo, mut hi) = (0_usize, 1 << 24);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if index_f64(mid) >= v {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
}

fn radius<T: Float>(sigma: T, truncate: T) -> Result<usize, Error> {
    if !sigma.is_finite() || sigma <= T::ZERO || sigma.to_f64() * sigma.to_f64() <= 0.0 {
        return Err(invalid("sigma", "must be finite and positive"));
    }
    if !truncate.is_finite() || truncate <= T::ZERO {
        return Err(invalid("truncate", "must be finite and positive"));
    }
    let r = libm::ceil(truncate.to_f64() * sigma.to_f64());
    if r > TAPS_MAX {
        return Err(too_large());
    }
    Ok(ceil_usize(r))
}

/// Tells you how many taps a Gaussian kernel has. Use it to size `kernel`.
///
/// **How it fits:** Call it before [`gaussian_kernel`] or [`gaussian_filter_1d`]; the 2-D and
/// 3-D filters need the largest length of their axes. Read about [Gaussian
/// filters](https://en.wikipedia.org/wiki/Gaussian_filter) on English Wikipedia.
///
/// `sigma` (samples) and `truncate` (standard deviations) finite and positive. Returns
/// `2 ceil(truncate sigma) + 1`. Errors name `sigma` or `truncate`; a length above 10 million
/// gives `NoValue`.
///
/// # Errors
///
/// An argument is not valid (the error names it), or the length is too large.
///
/// ```
/// use ricemath_conv::smoothing::gaussian_kernel_len;
/// assert_eq!(gaussian_kernel_len(2.0_f64, 4.0), Ok(17));
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/smoothing.md#gaussian_kernel_len`.
pub fn gaussian_kernel_len<T: Float>(sigma: T, truncate: T) -> Result<usize, Error> {
    Ok(2 * radius(sigma, truncate)? + 1)
}

/// Gives the sampled Gaussian kernel or its first or second derivative. Use it to filter with
/// your own loop.
///
/// **How it fits:** [`gaussian_filter_1d`] applies the kernel. Read about [Gaussian
/// filters](https://en.wikipedia.org/wiki/Gaussian_filter) on English Wikipedia.
///
/// Inputs: `sigma` standard deviation in samples; `order` 0, 1 or 2; `truncate` the radius in
/// standard deviations; `kernel` at least [`gaussian_kernel_len`] long. Returns the length. Tap `t`
/// is for the offset `i = t - radius`; the order 0 taps add up to 1; the output is
/// `y[n] = sum_t kernel[t] x[n - i]`. Errors: `sigma`, `truncate`, `order`, `kernel`.
///
/// # Errors
///
/// An argument is not valid (the error names it).
///
/// ```
/// use ricemath_conv::smoothing::gaussian_kernel;
/// let mut k = [0.0_f64; 5];
/// assert_eq!(gaussian_kernel(1.0, 0, 1.5, &mut k), Ok(5));
/// assert!((k.iter().sum::<f64>() - 1.0).abs() < 1e-15);
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/smoothing.md#gaussian_kernel`.
pub fn gaussian_kernel<T: Float>(
    sigma: T,
    order: usize,
    truncate: T,
    kernel: &mut [T],
) -> Result<usize, Error> {
    let r = radius(sigma, truncate)?;
    if order > 2 {
        return Err(invalid("order", "must be 0, 1 or 2"));
    }
    let len = 2 * r + 1;
    at_least("kernel", kernel.len(), len)?;
    let s = sigma.to_f64();
    let g = |t: usize| {
        let i = index_f64(t) - index_f64(r);
        libm::exp(-i * i / (2.0 * s * s))
    };
    let total: f64 = (0..len).map(g).sum();
    for (t, k) in kernel.iter_mut().enumerate().take(len) {
        let i = index_f64(t) - index_f64(r);
        let v = match order {
            0 => 1.0,
            1 => -i / (s * s),
            _ => i * i / (s * s * s * s) - 1.0 / (s * s),
        };
        *k = T::from_f64(v * g(t) / total);
    }
    Ok(len)
}

/// One pass of the kernel along one axis of a 3-index array.
struct Axis<T> {
    shape: [usize; 3],
    dim: usize,
    sigma: T,
    order: usize,
    truncate: T,
    edge: Edge,
    cval: T,
}

fn run_axis<T: Float>(
    src: &[T],
    dst: &mut [T],
    ax: &Axis<T>,
    kernel: &mut [T],
) -> Result<(), Error> {
    let len = gaussian_kernel_len(ax.sigma, ax.truncate)?;
    let (kernel, _) = kernel
        .split_at_mut_checked(len)
        .ok_or_else(|| invalid("kernel", "the slice is too short (see the length helper)"))?;
    gaussian_kernel(ax.sigma, ax.order, ax.truncate, kernel)?;
    let n_ax = ax.shape.get(ax.dim).copied().unwrap_or(1);
    let stride: usize = ax.shape.iter().skip(ax.dim + 1).product();
    let nn = to_isize(n_ax)?;
    let r = len / 2;
    for (o, d) in dst.iter_mut().enumerate() {
        let coord = (o / stride) % n_ax;
        let base = o - coord * stride;
        let mut acc = T::ZERO;
        for (t, k) in kernel.iter().enumerate() {
            let v = match source(signed(coord, 0) + signed(r, t), nn, ax.edge) {
                Some(s) => src.get(base + s * stride).copied().unwrap_or(T::ZERO),
                None => ax.cval,
            };
            acc = acc + *k * v;
        }
        *d = acc;
    }
    Ok(())
}

fn check_gauss_edge(edge: Edge) -> Result<(), Error> {
    if edge == Edge::Polynomial {
        return Err(invalid("edge", "Polynomial is for Savitzky-Golay only"));
    }
    Ok(())
}

/// Filters a signal with a Gaussian or its derivative. Use it to smooth without ringing.
///
/// **How it fits:** Size `kernel` with [`gaussian_kernel_len`]; [`gaussian_filter_1d_u`] adds the
/// uncertainty; [`gaussian_filter_2d`] and [`gaussian_filter_3d`] do images and volumes; for peaks
/// that keep their height use [`savgol_filter`]. Read about [Gaussian
/// filters](https://en.wikipedia.org/wiki/Gaussian_filter) on English Wikipedia.
///
/// Inputs: `x` samples (any unit, not empty); `sigma` standard deviation in samples; `order` 0, 1
/// or 2 (derivative of the smoothed signal per sample); `truncate` radius in standard deviations
/// (4 is a usual choice); `edge` and `cval` as in [`Edge`] (not `Polynomial`); `kernel` at least
/// [`gaussian_kernel_len`] long (work memory); `out` at least `x.len()` long. Returns `x.len()`.
/// Errors name the argument: `x`, `sigma`, `order`, `truncate`, `edge`, `kernel`, `out`.
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length is too large.
///
/// ```
/// use ricemath_conv::smoothing::{Edge, gaussian_filter_1d};
/// let x = [0.0_f64, 0.0, 4.0, 0.0, 0.0];
/// let (mut k, mut out) = ([0.0_f64; 9], [0.0_f64; 5]);
/// // Test numbers: the peak spreads and its area stays 4.
/// gaussian_filter_1d(&x, 1.0, 0, 2.0, Edge::Constant, 0.0, &mut k[..5], &mut out).unwrap();
/// assert!((out.iter().sum::<f64>() - 4.0).abs() < 0.2);
/// ```
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/smoothing.md#gaussian_filter_1d`.
pub fn gaussian_filter_1d<T: Float>(
    x: &[T],
    sigma: T,
    order: usize,
    truncate: T,
    edge: Edge,
    cval: T,
    kernel: &mut [T],
    out: &mut [T],
) -> Result<usize, Error> {
    let n = x.len();
    not_empty("x", n)?;
    check_gauss_edge(edge)?;
    check_samples(x, cval)?;
    at_least("out", out.len(), n)?;
    let ax = Axis {
        shape: [1, 1, n],
        dim: 2,
        sigma,
        order,
        truncate,
        edge,
        cval,
    };
    let (dst, _) = out.split_at_mut(n);
    run_axis(x, dst, &ax, kernel)?;
    Ok(n)
}

/// Gives [`gaussian_filter_1d`] with the uncertainty of each output. Use it when each sample has a
/// standard uncertainty.
///
/// **How it fits:** The values are the bits of [`gaussian_filter_1d`]. Read about [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) on English Wikipedia.
///
/// `std_dev` (unit of `x`) has length 1 or `x.len()`, finite and not negative; independent
/// errors. `out_std[n]` is the exact first-order value for the linear filter; a sample that an
/// edge mode uses twice counts with the sum of its weights; `cval` has no error. `out_std` at
/// least `x.len()` long. Other inputs and errors as [`gaussian_filter_1d`], plus `std_dev` and
/// `out_std`.
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length is too large.
///
/// ```
/// use ricemath_conv::smoothing::{Edge, GaussianSpec, gaussian_filter_1d_u};
/// let x = [1.0_f64, 2.0, 3.0, 2.0, 1.0];
/// let spec = GaussianSpec { sigma: [1.0], order: [0], truncate: 2.0 };
/// let (mut k, mut out, mut sd) = ([0.0_f64; 5], [0.0_f64; 5], [0.0_f64; 5]);
/// gaussian_filter_1d_u(&x, &spec, Edge::Reflect, 0.0, &[0.1], &mut k, &mut out, &mut sd).unwrap();
/// assert!(sd.iter().all(|s| *s > 0.0 && *s < 0.1));
/// ```
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/smoothing.md#gaussian_filter_1d_u`.
pub fn gaussian_filter_1d_u<T: Float>(
    x: &[T],
    spec: &GaussianSpec<T, 1>,
    edge: Edge,
    cval: T,
    std_dev: &[T],
    kernel: &mut [T],
    out: &mut [T],
    out_std: &mut [T],
) -> Result<usize, Error> {
    let [sigma] = spec.sigma;
    let [order] = spec.order;
    let truncate = spec.truncate;
    check_std(std_dev, x.len())?;
    at_least("out_std", out_std.len(), x.len())?;
    let n = gaussian_filter_1d(x, sigma, order, truncate, edge, cval, kernel, out)?;
    let len = gaussian_kernel_len(sigma, truncate)?;
    let r = len / 2;
    let nn = to_isize(n)?;
    for (i, s) in out_std.iter_mut().enumerate().take(n) {
        let w = |t: usize| kernel.get(t).map_or(0.0, |k| k.to_f64());
        let src = |t: usize| source(signed(i, 0) + signed(r, t), nn, edge);
        *s = T::from_f64(libm::sqrt(var_taps(len, w, src, std_dev)));
    }
    Ok(n)
}

/// The parameters of a multi-dimensional Gaussian filter: one value for each axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GaussianSpec<T, const N: usize> {
    /// The standard deviation of each axis, in samples.
    pub sigma: [T; N],
    /// The derivative order of each axis: 0, 1 or 2.
    pub order: [usize; N],
    /// The kernel radius in standard deviations (4 is a usual choice).
    pub truncate: T,
}

/// The pass of one axis for the 2-D and 3-D filters.
fn axis_of<T: Float>(shape: [usize; 3], axis: usize, spec: (T, usize, T), e: (Edge, T)) -> Axis<T> {
    Axis {
        shape,
        dim: axis,
        sigma: spec.0,
        order: spec.1,
        truncate: spec.2,
        edge: e.0,
        cval: e.1,
    }
}

fn check_shape(name: &'static str, shape: &[usize], x: usize) -> Result<usize, Error> {
    let mut total = 1_usize;
    for s in shape {
        not_empty(name, *s)?;
        total = total.checked_mul(*s).ok_or_else(too_large)?;
    }
    at_least("x", x, total)?;
    Ok(total)
}

/// Filters an image (row-major, `shape = [rows, cols]`) with a Gaussian along each axis. Use it to
/// blur an image or take a derivative along one axis.
///
/// **How it fits:** Size `kernel` with [`gaussian_kernel_len`] (the larger of the two axes) and
/// `work` as `x`. [`gaussian_filter_1d`] does one axis; [`gaussian_filter_3d`] a volume. Read about
/// [Gaussian blur](https://en.wikipedia.org/wiki/Gaussian_blur) on English Wikipedia.
///
/// Inputs: `x` at least `rows cols` samples, element `(r, c)` at `r cols + c`; `spec` (see
/// [`GaussianSpec`]) with the values of the axes `[rows, cols]`; `edge` and `cval` as in
/// [`Edge`] (not `Polynomial`; `Constant` applies `cval` to the signal of each pass, so use 0
/// when the result must equal the direct 2-D sum); `kernel` and `work` (type `T`) and `out` at
/// least `rows cols` long for `work` and `out`. Returns `rows cols`. The result equals the direct
/// 2-D sum with the product of the two 1-D kernels. Errors name the argument: `shape`, `x`,
/// `sigma`, `order`, `truncate`, `edge`, `kernel`, `work`, `out`.
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length is too large.
///
/// ```
/// use ricemath_conv::smoothing::{Edge, GaussianSpec, gaussian_filter_2d};
/// let x = [1.0_f64; 12];
/// let spec = GaussianSpec { sigma: [1.0, 1.0], order: [0, 0], truncate: 2.0 };
/// let (mut k, mut work, mut out) = ([0.0_f64; 5], [0.0_f64; 12], [0.0_f64; 12]);
/// gaussian_filter_2d(&x, [3, 4], &spec, Edge::Nearest, 0.0, &mut k, &mut work, &mut out).unwrap();
/// assert!(out.iter().all(|v| (v - 1.0).abs() < 1e-14));
/// ```
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/smoothing.md#gaussian_filter_2d`.
pub fn gaussian_filter_2d<T: Float>(
    x: &[T],
    shape: [usize; 2],
    spec: &GaussianSpec<T, 2>,
    edge: Edge,
    cval: T,
    kernel: &mut [T],
    work: &mut [T],
    out: &mut [T],
) -> Result<usize, Error> {
    let total = check_shape("shape", &shape, x.len())?;
    check_gauss_edge(edge)?;
    check_samples(x, cval)?;
    at_least("work", work.len(), total)?;
    at_least("out", out.len(), total)?;
    let sh = [1, shape[0], shape[1]];
    let [s0, s1] = spec.sigma;
    let [o0, o1] = spec.order;
    let e = (edge, cval);
    let (w, _) = work.split_at_mut(total);
    let (o, _) = out.split_at_mut(total);
    run_axis(x, w, &axis_of(sh, 2, (s1, o1, spec.truncate), e), kernel)?;
    run_axis(w, o, &axis_of(sh, 1, (s0, o0, spec.truncate), e), kernel)?;
    Ok(total)
}

/// Filters a volume (`shape = [planes, rows, cols]`, row-major) with a Gaussian along each axis.
/// Use it to blur a volume or take a derivative along one axis.
///
/// **How it fits:** As [`gaussian_filter_2d`], for three axes. Read about [Gaussian
/// filters](https://en.wikipedia.org/wiki/Gaussian_filter) on English Wikipedia.
///
/// Inputs: as [`gaussian_filter_2d`], with `x` at least `planes rows cols` samples, element
/// `(p, r, c)` at `(p rows + r) cols + c`, and the values of `spec` for `[planes, rows, cols]`;
/// `kernel` at least the largest [`gaussian_kernel_len`] of the three axes; `work` and `out` at
/// least `planes rows cols`. Returns `planes rows cols`. Errors name the argument as in
/// [`gaussian_filter_2d`].
///
/// # Errors
///
/// An argument is not valid (the error names it), or a length is too large.
///
/// ```
/// use ricemath_conv::smoothing::{Edge, GaussianSpec, gaussian_filter_3d};
/// let x = [2.0_f64; 8];
/// let spec = GaussianSpec { sigma: [1.0; 3], order: [0; 3], truncate: 2.0 };
/// let (mut k, mut work, mut out) = ([0.0_f64; 5], [0.0_f64; 8], [0.0_f64; 8]);
/// gaussian_filter_3d(&x, [2, 2, 2], &spec, Edge::Reflect, 0.0, &mut k, &mut work, &mut out)
///     .unwrap();
/// assert!(out.iter().all(|v| (v - 2.0).abs() < 1e-14));
/// ```
///
/// # References
///
/// Kind: derived. Method notes: `docs/methods/smoothing.md#gaussian_filter_3d`.
pub fn gaussian_filter_3d<T: Float>(
    x: &[T],
    shape: [usize; 3],
    spec: &GaussianSpec<T, 3>,
    edge: Edge,
    cval: T,
    kernel: &mut [T],
    work: &mut [T],
    out: &mut [T],
) -> Result<usize, Error> {
    let total = check_shape("shape", &shape, x.len())?;
    check_gauss_edge(edge)?;
    check_samples(x, cval)?;
    at_least("work", work.len(), total)?;
    at_least("out", out.len(), total)?;
    let [s0, s1, s2] = spec.sigma;
    let [o0, o1, o2] = spec.order;
    let e = (edge, cval);
    let (w, _) = work.split_at_mut(total);
    let (o, _) = out.split_at_mut(total);
    run_axis(x, o, &axis_of(shape, 2, (s2, o2, spec.truncate), e), kernel)?;
    run_axis(o, w, &axis_of(shape, 1, (s1, o1, spec.truncate), e), kernel)?;
    run_axis(w, o, &axis_of(shape, 0, (s0, o0, spec.truncate), e), kernel)?;
    Ok(total)
}

#[rustfmt::skip]
#[path = "generated/smoothing.rs"]
mod forms;
pub use forms::*;
