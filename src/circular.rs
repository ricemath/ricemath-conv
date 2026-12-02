//! Circular convolution and correlation of length `n = x.len()` by direct sums.
//!
//! Status: implemented. Row `CIRCULAR` provides this module and `tests/circular.rs`,
//! with `status: implemented` in `spec/circular.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn circular_convolve<S: Sample>(x: &[S], k: &[S], out: &mut [S]) -> Result<usize, Error>
//! pub fn circular_correlate<S: Sample>(x: &[S], k: &[S], out: &mut [S]) -> Result<usize, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/circular.yaml` | `circular_convolve`, `circular_correlate` | `values.tsv circular_convolve`, `values.tsv circular_correlate` |
//!
//! Result: `n = x.len()` outputs in `out[..n]`; returns `n`. The kernel is zero padded to `n`.
//!
//! ```text
//! circular_convolve:  out[t] = sum_{j = 0}^{nk - 1} k[j] x[(t - j) mod n]
//! circular_correlate: out[t] = sum_{j = 0}^{nk - 1} conj(k[j]) x[(t + j) mod n]
//! ```
//!
//! Each sum runs over `j` in increasing order from `S::ZERO`, one IEEE product and one sum per
//! term (as `crate::direct`). The fixtures bound each output by `K eps sum_j |k[j]| |x[i]|`
//! over its terms (elementwise); a non-finite sample makes only the outputs that use it
//! non-finite.
//!
//! Input rules (checked first, in this order, `crate::error::invalid` and
//! `crate::error::at_least`): `x` not empty (name `x`); `k` not empty and `k.len() <= x.len()`
//! (name `k`); `out.len() >= x.len()` (name `out`). No allocation; no FFT (the cost is
//! `n nk` products).

use crate::error::{Error, at_least, invalid, not_empty};
use crate::sample::Sample;

fn run<S: Sample>(x: &[S], k: &[S], out: &mut [S], correlate: bool) -> Result<usize, Error> {
    not_empty("x", x.len())?;
    not_empty("k", k.len())?;
    if k.len() > x.len() {
        return Err(invalid("k", "must not be longer than x"));
    }
    let n = x.len();
    at_least("out", out.len(), n)?;
    for (t, o) in out.iter_mut().take(n).enumerate() {
        *o = if correlate {
            let (before, after) = x.split_at(t);
            k.iter()
                .zip(after.iter().chain(before))
                .fold(S::ZERO, |acc, (a, b)| acc + a.conj() * *b)
        } else {
            let (before, after) = x.split_at(t + 1);
            k.iter()
                .zip(before.iter().rev().chain(after.iter().rev()))
                .fold(S::ZERO, |acc, (a, b)| acc + *a * *b)
        };
    }
    Ok(n)
}

/// Circular convolution of `x` with `k`, zero padded to `n = x.len()`.
/// Writes `n` outputs and returns `n`, leaving any output tail unchanged.
///
/// Output `t` is `sum_j k[j] x[(t - j) mod n]`, with `j` ascending from zero.
/// Each sum starts at zero and uses one product and one sum per term.
/// Non-finite samples affect only outputs whose sums use them.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in this order: `x` empty (name `x`); `k` empty
/// or longer than `x` (name `k`); `out` shorter than `x` (name `out`).
/// No output is written when a check fails.
///
/// # Examples
///
/// ```
/// use ricemath_conv::circular::circular_convolve;
/// let mut out = [0.0_f64; 3];
/// assert_eq!(circular_convolve(&[2.0, 4.0, 8.0], &[0.0, 1.0], &mut out), Ok(3));
/// assert_eq!(out.map(f64::to_bits), [8.0_f64, 2.0, 4.0].map(f64::to_bits));
/// ```
pub fn circular_convolve<S: Sample>(x: &[S], k: &[S], out: &mut [S]) -> Result<usize, Error> {
    run(x, k, out, false)
}

/// Circular correlation of `x` with `k`, zero padded to `n = x.len()`.
/// Writes `n` outputs and returns `n`, leaving any output tail unchanged.
///
/// Output `t` is `sum_j conj(k[j]) x[(t + j) mod n]`, with `j` ascending from zero.
/// Each sum starts at zero and uses one product and one sum per term.
/// Non-finite samples affect only outputs whose sums use them.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in this order: `x` empty (name `x`); `k` empty
/// or longer than `x` (name `k`); `out` shorter than `x` (name `out`).
/// No output is written when a check fails.
///
/// # Examples
///
/// ```
/// use ricemath_conv::circular::circular_correlate;
/// let mut out = [0.0_f32; 3];
/// assert_eq!(circular_correlate(&[2.0, 4.0, 8.0], &[0.0, 1.0], &mut out), Ok(3));
/// assert_eq!(out.map(f32::to_bits), [4.0_f32, 8.0, 2.0].map(f32::to_bits));
/// ```
pub fn circular_correlate<S: Sample>(x: &[S], k: &[S], out: &mut [S]) -> Result<usize, Error> {
    run(x, k, out, true)
}

fn wrap(pos: usize, offset: usize, len: usize, forward: bool) -> usize {
    if forward {
        if pos >= len - offset {
            pos - (len - offset)
        } else {
            pos + offset
        }
    } else if pos >= offset {
        pos - offset
    } else {
        len - (offset - pos)
    }
}

fn run_2d<S: Sample>(
    x: &[S],
    rows: usize,
    k: &[S],
    k_rows: usize,
    out: &mut [S],
    correlate: bool,
) -> Result<usize, Error> {
    not_empty("x", x.len())?;
    if rows == 0 || x.len() % rows != 0 {
        return Err(invalid("rows", "must be positive and divide x.len()"));
    }
    not_empty("k", k.len())?;
    if k_rows == 0 || k.len() % k_rows != 0 {
        return Err(invalid("k_rows", "must be positive and divide k.len()"));
    }
    let cols = x.len() / rows;
    let k_cols = k.len() / k_rows;
    if k_rows > rows || k_cols > cols {
        return Err(invalid("k", "kernel exceeds signal shape"));
    }
    at_least("out", out.len(), x.len())?;
    for (t, o) in out.iter_mut().take(x.len()).enumerate() {
        *o = S::ZERO;
        for (j, a) in k.iter().enumerate() {
            let r = wrap(t / cols, j / k_cols, rows, correlate);
            let c = wrap(t % cols, j % k_cols, cols, correlate);
            if let Some(b) = x.get(r * cols + c) {
                *o = *o + (if correlate { a.conj() } else { *a }) * *b;
            }
        }
    }
    Ok(x.len())
}

/// Row-major circular convolution: `sum_i sum_j k[i,j] x[(r-i) mod rows,(c-j) mod cols]`.
/// Here `cols = x.len()/rows`; `i`, then `j`, ascend from zero in one sum.
/// Writes and returns `x.len()`, preserving the tail; non-finite effects stay local.
///
/// # Errors
/// Returns [`Error::InvalidInput`] without writes, checking in order: nonempty `x`;
/// positive `rows` dividing `x.len()`; nonempty `k`; positive `k_rows` dividing
/// `k.len()`; kernel dimensions <= signal dimensions (`k`); sufficient `out`.
///
/// # Examples
/// ```
/// use ricemath_conv::circular::circular_convolve_2d;
/// let mut out = [0.0_f64; 4];
/// assert_eq!(circular_convolve_2d(&[1.0; 4], 2, &[2.0], 1, &mut out), Ok(4));
/// assert_eq!(out.map(f64::to_bits), [2.0_f64; 4].map(f64::to_bits));
/// ```
pub fn circular_convolve_2d<S: Sample>(
    x: &[S],
    rows: usize,
    k: &[S],
    k_rows: usize,
    out: &mut [S],
) -> Result<usize, Error> {
    run_2d(x, rows, k, k_rows, out, false)
}

/// Row-major circular correlation: `sum_i sum_j conj(k[i,j]) x[(r+i) mod rows,(c+j) mod cols]`.
/// Uses the order, dimensions, return value and locality of [`circular_convolve_2d`].
///
/// # Errors
/// The ordered checks of [`circular_convolve_2d`]: `x`, `rows`, `k`, `k_rows`,
/// kernel dimensions (`k`), `out`; no output is written on error.
///
/// # Examples
/// ```
/// use ricemath_conv::circular::circular_correlate_2d;
/// let mut out = [0.0_f32; 4];
/// assert_eq!(circular_correlate_2d(&[1.0; 4], 2, &[2.0], 1, &mut out), Ok(4));
/// assert_eq!(out.map(f32::to_bits), [2.0_f32; 4].map(f32::to_bits));
/// ```
pub fn circular_correlate_2d<S: Sample>(
    x: &[S],
    rows: usize,
    k: &[S],
    k_rows: usize,
    out: &mut [S],
) -> Result<usize, Error> {
    run_2d(x, rows, k, k_rows, out, true)
}
