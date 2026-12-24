//! Smoothing: Savitzky-Golay coefficients and filter, and Gaussian filters in 1, 2 and 3
//! dimensions.
//!
//! Status: implemented. Row `CONV-SMOOTHING-FILTERS-RS` provides this module, `tests/smoothing.rs`
//! and `spec/smoothing.yaml`. The equations come from the definitions below; no paper and no other
//! library were read (`read: none`, `locator: missing`).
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

fn check_all_finite<T: Float>(name: &'static str, x: &[T]) -> Result<(), Error> {
    if x.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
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

fn check_delta<T: Float>(delta: T) -> Result<(), Error> {
    if delta.is_finite() && delta > T::ZERO {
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
    let (r1, r2) = rest.split_at_mut(d + 1);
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
fn sg_weights(w: usize, p: usize, d: usize, delta: f64, q: f64, coef: &mut [f64], work: &mut [f64]) {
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

