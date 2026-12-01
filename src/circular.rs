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
