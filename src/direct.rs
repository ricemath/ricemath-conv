//! Linear convolution and correlation by direct sums.
//!
//! Status: implemented (seed). This module is the model for the other function modules: the
//! input checks, the docs, the unit tests (`tests/direct.rs`) and the replay of the fixture rows.
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/direct.yaml` | `convolve`, `correlate` | `values.tsv convolve`, `values.tsv correlate` |
//!
//! Method (design point G7 of `PLAN.md`): full output `t` is
//! `sum_j k[j] x[t - j]` over `j = max(0, t - nx + 1) ..= min(t, nk - 1)`, summed in increasing
//! `j` from 0, one IEEE product and one IEEE sum per term (no fused multiply-add). The
//! correlation uses the kernel `conj(k[nk - 1 - j])` in place of `k[j]`, so
//! `correlate(x, k) = convolve(x, reverse(conj(k)))`, the rule of `scipy.signal.correlate`.
//! The cost is `nx nk` products for the full output.
//!
//! Accuracy: each output is within `gamma (sum_j |k[j]| |x[t - j]|)` of the exact sum, with
//! `gamma` about `(terms + 2) eps`; the fixtures check this bound element by element, so a
//! small output next to large ones keeps its accuracy. A non-finite input sample makes only the
//! outputs that use it non-finite (IEEE arithmetic of the terms). The results are not checked:
//! a sum that overflows gives an infinite output.

use crate::error::Error;
use crate::mode::{Mode, check_linear};
use crate::sample::Sample;

/// The direct sum of full output `t`; `correlate` uses the kernel `conj(k[nk - 1 - j])`.
fn sum<S: Sample>(x: &[S], k: &[S], t: usize, correlate: bool) -> S {
    let nx = x.len();
    let nk = k.len();
    let jlo = t.saturating_sub(nx - 1);
    let jhi = t.min(nk - 1);
    let xs = x.get(t - jhi..=t - jlo).unwrap_or(&[]);
    if correlate {
        let ks = k.get(nk - 1 - jhi..=nk - 1 - jlo).unwrap_or(&[]);
        ks.iter()
            .rev()
            .zip(xs.iter().rev())
            .fold(S::ZERO, |acc, (a, b)| acc + a.conj() * *b)
    } else {
        let ks = k.get(jlo..=jhi).unwrap_or(&[]);
        ks.iter()
            .zip(xs.iter().rev())
            .fold(S::ZERO, |acc, (a, b)| acc + *a * *b)
    }
}

fn run<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    correlate: bool,
) -> Result<usize, Error> {
    let (start, n) = check_linear(x.len(), k.len(), mode, out.len())?;
    for (i, o) in out.iter_mut().take(n).enumerate() {
        *o = sum(x, k, start + i, correlate);
    }
    Ok(n)
}

/// Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a
/// known filter.
///
/// # How it fits
///
/// Use [`output_len`](crate::mode::output_len) first to reserve the result. For long inputs,
/// compare [`fftconvolve`](crate::fftconv::fftconvolve) or let
/// [`convolve_auto`](crate::auto::convolve_auto) choose. Read about [discrete
/// convolution](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution) on English
/// Wikipedia.
///
/// Linear convolution of the signal `x` with the kernel `k` by direct sums; writes the outputs
/// of `mode` into `out[..n]` and returns `n` (`crate::mode::output_len`).
///
/// `out[i]` is full output `start + i` with `start` of the mode (`Full` 0, `Same`
/// `(k.len() - 1) / 2`, `Valid` `k.len() - 1`); full output `t` is `sum_j k[j] x[t - j]`.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in this order: `x` or `k` empty; `k` longer than `x` with
/// [`Mode::Valid`] (name `k`); `out` shorter than `n`. [`Error::NoValue`] when
/// `x.len() + k.len() - 1` does not fit in `usize`.
///
/// # Examples
///
/// ```
/// use ricemath_conv::direct::convolve;
/// use ricemath_conv::mode::Mode;
/// let mut out = [0.0_f64; 5];
/// assert_eq!(convolve(&[1.0, 2.0, 3.0], &[0.0, 1.0, 0.5], Mode::Full, &mut out), Ok(5));
/// assert_eq!(out, [0.0, 1.0, 2.5, 4.0, 1.5]);
/// ```
pub fn convolve<S: Sample>(x: &[S], k: &[S], mode: Mode, out: &mut [S]) -> Result<usize, Error> {
    run(x, k, mode, out, false)
}

/// Shows where a known pattern matches your measurements. Use it to compare the pattern at each
/// possible shift.
///
/// # How it fits
///
/// Use [`output_len`](crate::mode::output_len) to size the result.
/// [`fftcorrelate`](crate::fftconv::fftcorrelate) computes the same mathematical scores with
/// different rounding. Read about
/// [cross-correlation](https://en.wikipedia.org/wiki/Cross-correlation) on English Wikipedia.
///
/// Linear correlation of the signal `x` with the kernel `k` by direct sums:
/// `convolve(x, reverse(conj(k)))`; writes the outputs of `mode` into `out[..n]` and returns
/// `n`.
///
/// Full output `t` is `sum_j conj(k[nk - 1 - j]) x[t - j]`: in mode `Full`, output
/// `nk - 1 + s` is `sum_m conj(k[m]) x[m + s]` (lag `s`, from `-(nk - 1)` to `nx - 1`).
///
/// # Errors
///
/// As [`convolve`].
///
/// # Examples
///
/// ```
/// use ricemath_conv::direct::correlate;
/// use ricemath_conv::mode::Mode;
/// let mut out = [0.0_f64; 2];
/// assert_eq!(correlate(&[1.0, 2.0, 3.0], &[1.0, 1.0], Mode::Valid, &mut out), Ok(2));
/// assert_eq!(out, [3.0, 5.0]);
/// ```
pub fn correlate<S: Sample>(x: &[S], k: &[S], mode: Mode, out: &mut [S]) -> Result<usize, Error> {
    run(x, k, mode, out, true)
}

#[cfg(test)]
mod tests {
    use super::sum;
    use crate::complex::Complex;

    #[test]
    fn sums_use_the_terms_in_range() {
        let x = [1.0_f64, 2.0, 3.0];
        let k = [1.0_f64, 10.0];
        let s = |t: usize, c: bool| sum(&x, &k, t, c).to_bits();
        assert_eq!(s(0, false), 1.0_f64.to_bits());
        assert_eq!(s(1, false), 12.0_f64.to_bits());
        assert_eq!(s(3, false), 30.0_f64.to_bits());
        assert_eq!(s(0, true), 10.0_f64.to_bits());
        assert_eq!(s(1, true), 21.0_f64.to_bits());
        assert_eq!(s(3, true), 3.0_f64.to_bits());
        let z = [Complex::new(0.0_f32, 1.0)];
        assert_eq!(sum(&z, &z, 0, true), Complex::new(1.0, 0.0));
        assert_eq!(sum(&z, &z, 0, false), Complex::new(-1.0, 0.0));
    }
}
