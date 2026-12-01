//! Linear convolution and correlation with the method of the cost model (`auto`).
//!
//! Status: implemented. Row `AUTO-METHOD`; tests in `tests/auto.rs`,
//! specification in `spec/auto.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn convolve_auto<S: Sample>(x: &[S], k: &[S], mode: Mode, out: &mut [S],
//!     scratch: &mut [Complex<S::Real>]) -> Result<usize, Error>
//! pub fn correlate_auto<S: Sample>(x: &[S], k: &[S], mode: Mode, out: &mut [S],
//!     scratch: &mut [Complex<S::Real>]) -> Result<usize, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/auto.yaml` | `convolve_auto`, `correlate_auto` | `values.tsv convolve_auto`, `values.tsv correlate_auto` |
//!
//! Method: `crate::mode::check_linear` first; then `scratch.len() >=
//! crate::mode::fft_scratch_len(nx, nk)` (name `scratch`, also when the choice is `Direct`, so
//! that the caller's buffer does not depend on the choice); then
//! `m = crate::method::choose_method(nx, nk, S::IS_COMPLEX, finite)` with `finite` true when
//! every sample of `x` and `k` is finite; then the call of `crate::direct::convolve`
//! (`correlate`), `crate::fftconv::fftconvolve` (`fftcorrelate`) or
//! `crate::overlap_add::oaconvolve` (`oacorrelate`). The result is the result of that call, so
//! it has the accuracy of the chosen method (the fixture row states the bound: `elem` for
//! direct, `norm` for the FFT methods). A non-finite input always takes the direct method
//! (NaN stays local).

use crate::complex::Complex;
use crate::error::{Error, at_least};
use crate::method::choose_method;
use crate::mode::{Method, Mode, check_linear, fft_scratch_len};
use crate::sample::{Sample, all_finite};

fn checked_method<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out_len: usize,
    scratch_len: usize,
) -> Result<Method, Error> {
    check_linear(x.len(), k.len(), mode, out_len)?;
    at_least("scratch", scratch_len, fft_scratch_len(x.len(), k.len())?)?;
    choose_method(
        x.len(),
        k.len(),
        S::IS_COMPLEX,
        all_finite(x) && all_finite(k),
    )
}

/// Linear convolution using the deterministic cost model of [`choose_method`].
///
/// Writes the mode window into `out[..n]` and returns `n`, with the exact result and
/// accuracy of the chosen direct, FFT or overlap-add method. Non-finite input uses
/// direct sums, keeping its effects local. Results are not checked for overflow.
/// `scratch` needs [`fft_scratch_len(x.len(), k.len())`](fft_scratch_len) complex
/// values even when direct sums are chosen; its contents on return are unspecified.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in order: empty `x`, empty `k`, longer `k` in
/// [`Mode::Valid`], short `out`, short `scratch`. [`Error::NoValue`] when a required
/// length does not fit in `usize`.
///
/// # Examples
///
/// ```
/// use ricemath_conv::auto::convolve_auto;
/// use ricemath_conv::{Complex, Mode};
/// use ricemath_conv::mode::fft_scratch_len;
/// let mut out = [0.0_f64; 3];
/// let mut scratch = vec![Complex::ZERO; fft_scratch_len(2, 2).unwrap()];
/// assert_eq!(convolve_auto(&[1.0, 2.0], &[1.0, 1.0], Mode::Full,
///     &mut out, &mut scratch), Ok(3));
/// assert_eq!(out, [1.0, 3.0, 2.0]);
/// ```
pub fn convolve_auto<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error> {
    match checked_method(x, k, mode, out.len(), scratch.len())? {
        Method::Direct => crate::direct::convolve(x, k, mode, out),
        Method::Fft => crate::fftconv::fftconvolve(x, k, mode, out, scratch),
        Method::OverlapAdd => crate::overlap_add::oaconvolve(x, k, mode, out, scratch),
    }
}

/// Linear correlation using the deterministic cost model of [`choose_method`].
///
/// Computes convolution with the reversed conjugate kernel, writing `out[..n]`
/// and returning `n`. The result is bit for bit that of the chosen method.
/// Non-finite input uses direct sums. The scratch requirement and accuracy are
/// as for [`convolve_auto`], including full FFT scratch for a direct choice.
///
/// # Errors
///
/// As [`convolve_auto`], with the same input check order.
///
/// # Examples
///
/// ```
/// use ricemath_conv::auto::correlate_auto;
/// use ricemath_conv::{Complex, Mode};
/// use ricemath_conv::mode::fft_scratch_len;
/// let mut out = [0.0_f64; 2];
/// let mut scratch = vec![Complex::ZERO; fft_scratch_len(3, 2).unwrap()];
/// assert_eq!(correlate_auto(&[1.0, 2.0, 3.0], &[1.0, 1.0], Mode::Valid,
///     &mut out, &mut scratch), Ok(2));
/// assert_eq!(out, [3.0, 5.0]);
/// ```
pub fn correlate_auto<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error> {
    match checked_method(x, k, mode, out.len(), scratch.len())? {
        Method::Direct => crate::direct::correlate(x, k, mode, out),
        Method::Fft => crate::fftconv::fftcorrelate(x, k, mode, out, scratch),
        Method::OverlapAdd => crate::overlap_add::oacorrelate(x, k, mode, out, scratch),
    }
}
