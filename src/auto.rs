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
use crate::error::{Error, at_least, invalid, not_empty};
use crate::method::choose_method;
use crate::mode::{Method, Mode, check_linear, fft_scratch_len, output_len};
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

/// Applies your filter and chooses how to do the work. Use it when you want the library to choose
/// a method from the input sizes.
///
/// **How it fits:** Use [`choose_method`] to inspect the choice. Reserve [`fft_scratch_len`] elements
/// even when the choice is [`convolve`](crate::direct::convolve). Read about [cost
/// model](https://en.wikipedia.org/wiki/Analysis_of_algorithms) on English Wikipedia.
///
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
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/auto.md#convolve_auto`.
/// - `Oppenheim and Schafer`, Discrete-Time Signal Processing; role: algorithm; locator: missing; no source text was read.
/// - `Cooley and Tukey` (1965), An algorithm for the machine calculation of complex Fourier series; role: algorithm; locator: missing; no source text was read.
/// - `Higham`, Accuracy and Stability of Numerical Algorithms; role: range; locator: missing; no source text was read.
/// - `SciPy developers`, scipy.signal.convolve, documented output modes full, same and valid; role: see-also; locator: missing; no source text was read.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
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

/// Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a
/// comparison method.
///
/// **How it fits:** Use [`choose_method`] to inspect the choice.
/// [`correlate`](crate::direct::correlate), [`fftcorrelate`](crate::fftconv::fftcorrelate), and
/// [`oacorrelate`](crate::overlap_add::oacorrelate) let you select a method explicitly. Read about
/// [cost model](https://en.wikipedia.org/wiki/Analysis_of_algorithms) on English Wikipedia.
///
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
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/auto.md#correlate_auto`.
/// - `Oppenheim and Schafer`, Discrete-Time Signal Processing; role: algorithm; locator: missing; no source text was read.
/// - `Cooley and Tukey` (1965), An algorithm for the machine calculation of complex Fourier series; role: algorithm; locator: missing; no source text was read.
/// - `Higham`, Accuracy and Stability of Numerical Algorithms; role: range; locator: missing; no source text was read.
/// - `SciPy developers`, scipy.signal.convolve, documented output modes full, same and valid; role: see-also; locator: missing; no source text was read.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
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

fn check_batch(
    nx: usize,
    lens: &[usize],
    nk: usize,
    mode: Mode,
    out: usize,
    scratch: usize,
) -> Result<usize, Error> {
    not_empty("x", nx)?;
    not_empty("lens", lens.len())?;
    let sum = lens.iter().try_fold(0_usize, |sum, &n| {
        not_empty("lens", n)?;
        sum.checked_add(n)
            .ok_or_else(|| invalid("lens", "sum overflows usize"))
    })?;
    if sum != nx {
        return Err(invalid("lens", "sum must equal x.len()"));
    }
    not_empty("k", nk)?;
    if mode == Mode::Valid && lens.iter().any(|&n| n < nk) {
        return Err(invalid(
            "k",
            "mode valid needs k no longer than every signal",
        ));
    }
    let total = lens.iter().try_fold(0_usize, |sum, &n| {
        sum.checked_add(output_len(n, nk, mode)?)
            .ok_or(Error::NoValue {
                reason: "batch output length does not fit in usize",
            })
    })?;
    at_least("out", out, total)?;
    let max = lens.iter().copied().max().unwrap_or(1);
    at_least("scratch", scratch, fft_scratch_len(max, nk)?)?;
    Ok(total)
}

/// Filters several separate records with one set of weights. Use it when the records have
/// different lengths.
///
/// **How it fits:** Use [`convolve_auto`] for one record. [`convolve_axis`] applies the same idea to
/// rows or columns of a grid. Read about [automatic convolution
/// method](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution) on English Wikipedia.
///
/// Convolve signals partitioned by `lens`, concatenating their mode windows.
/// Each block equals [`convolve_auto`] bit for bit; NaN stays local.
/// Returns total length; preserves the output tail. Overflow is unchecked. Scratch needs
/// `fft_scratch_len(max(lens), k.len())` values; its final contents are unspecified.
///
/// # Errors
/// Checks before writes, in order: nonempty `x`; nonempty positive `lens` with
/// checked sum equal to `x.len()`; nonempty `k`; valid mode requires `k` no longer
/// than every signal; sufficient `out`; sufficient `scratch`. Invalid arguments
/// give [`Error::InvalidInput`] with that name; length overflow gives [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_conv::{auto::convolve_batch, Complex, Mode};
/// let (mut out, mut scratch) = ([0.0_f64; 5], [Complex::ZERO; 10]);
/// assert_eq!(convolve_batch(&[1.0, 2.0, 3.0], &[1, 2], &[1.0, 1.0],
///     Mode::Full, &mut out, &mut scratch), Ok(5));
/// assert_eq!(out, [1.0, 1.0, 2.0, 5.0, 3.0]);
/// ```
///
/// # References
///
/// Same method as `convolve_auto`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn convolve_batch<S: Sample>(
    mut x: &[S],
    lens: &[usize],
    k: &[S],
    mode: Mode,
    mut out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error> {
    let total = check_batch(x.len(), lens, k.len(), mode, out.len(), scratch.len())?;
    for &n in lens {
        let (signal, rest) = x.split_at(n);
        let (block, remaining) = out.split_at_mut(output_len(n, k.len(), mode)?);
        convolve_auto(signal, k, mode, block, scratch)?;
        x = rest;
        out = remaining;
    }
    Ok(total)
}

/// Finds pattern matches in several separate records with one set of weights. Use it when the
/// records have different lengths.
///
/// **How it fits:** Use [`correlate_auto`] for one record. [`correlate_axis`] applies the same idea to
/// rows or columns of a grid. Read about [automatic convolution
/// method](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution) on English Wikipedia.
///
/// Correlate jagged signals using [`correlate_auto`] for each block.
/// Layout, scratch, return value and non-finite locality follow [`convolve_batch`].
///
/// # Errors
/// As [`convolve_batch`], in the same order, before any write.
///
/// # Examples
/// ```
/// use ricemath_conv::{auto::correlate_batch, Complex, Mode};
/// let (mut out, mut scratch) = ([0.0_f64; 1], [Complex::ZERO; 2]);
/// assert_eq!(correlate_batch(&[3.0], &[1], &[2.0], Mode::Full,
///     &mut out, &mut scratch), Ok(1));
/// assert_eq!(out, [6.0]);
/// ```
///
/// # References
///
/// Same method as `correlate_auto`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn correlate_batch<S: Sample>(
    mut x: &[S],
    lens: &[usize],
    k: &[S],
    mode: Mode,
    mut out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error> {
    let total = check_batch(x.len(), lens, k.len(), mode, out.len(), scratch.len())?;
    for &n in lens {
        let (signal, rest) = x.split_at(n);
        let (block, remaining) = out.split_at_mut(output_len(n, k.len(), mode)?);
        correlate_auto(signal, k, mode, block, scratch)?;
        x = rest;
        out = remaining;
    }
    Ok(total)
}

fn axis_run<S: Sample>(
    x: &[S],
    (shape, axis, mode): ([usize; 2], usize, Mode),
    k: &[S],
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
    lane: &mut [S],
    correlation: bool,
) -> Result<usize, Error> {
    not_empty("x", x.len())?;
    let [rows, cols] = shape;
    if rows == 0 || cols == 0 || rows.checked_mul(cols) != Some(x.len()) {
        return Err(invalid("shape", "dimensions must multiply to x.len()"));
    }
    if axis > 1 {
        return Err(invalid("axis", "must be 0 or 1"));
    }
    let n = if axis == 0 { rows } else { cols };
    let other = if axis == 0 { cols } else { rows };
    not_empty("k", k.len())?;
    if mode == Mode::Valid && k.len() > n {
        return Err(invalid("k", "mode valid needs k no longer than the axis"));
    }
    let m = output_len(n, k.len(), mode)?;
    let overflow = Error::NoValue {
        reason: "axis buffer length does not fit in usize",
    };
    let total = m.checked_mul(other).ok_or(overflow)?;
    at_least("out", out.len(), total)?;
    at_least("scratch", scratch.len(), fft_scratch_len(n, k.len())?)?;
    let run = if correlation {
        correlate_auto
    } else {
        convolve_auto
    };
    if axis == 0 {
        at_least("lane", lane.len(), n.checked_add(m).ok_or(overflow)?)?;
        let (input, output) = lane.split_at_mut(n);
        let output = output.split_at_mut(m).0;
        for j in 0..cols {
            for (a, b) in input.iter_mut().zip(x.iter().skip(j).step_by(cols)) {
                *a = *b;
            }
            run(input, k, mode, output, scratch)?;
            let column = out.iter_mut().take(total).skip(j).step_by(cols);
            for (a, b) in column.zip(output.iter()) {
                *a = *b;
            }
        }
    } else {
        for (input, output) in x.chunks_exact(n).zip(out.chunks_exact_mut(m)) {
            run(input, k, mode, output, scratch)?;
        }
    }
    Ok(total)
}
/// Filters each row or column of a grid separately. Use it when you want to work in only one
/// direction.
///
/// **How it fits:** Use [`convolve_batch`] for consecutive records of different lengths. [`output_len`]
/// gives the new size along the selected axis. Read about [Discrete
/// convolution](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution) on English Wikipedia.
///
/// Convolve row-major `[rows, cols]` lanes using [`convolve_auto`], with its accuracy.
/// Returns total length of `[m, cols]` (axis 0) or `[rows, m]` (axis 1), preserving
/// the tail; `m = output_len(shape[axis], k.len(), mode)`. Needs `fft_scratch_len(shape[axis], k.len())` scratch and axis-0 `lane` of `shape[0]+m`.
/// # Errors
/// Before writes: nonempty `x`; positive `shape` with checked product `x.len()`;
/// axis 0 or 1; nonempty `k`, no longer than the axis in valid mode; sufficient
/// `out`, `scratch`, `lane`. Returns [`Error::InvalidInput`] with the argument name,
/// or [`Error::NoValue`] for buffer length overflow.
/// # Examples
/// ```
/// use ricemath_conv::{auto::convolve_axis, Complex, Mode};
/// let (mut out, mut scratch) = ([0.0_f64; 2], [Complex::ZERO; 5]);
/// assert_eq!(convolve_axis(&[2.0, 3.0], [1, 2], 1, &[1.0], Mode::Same,
///     &mut out, &mut scratch, &mut []), Ok(2));
/// assert_eq!(out, [2.0, 3.0]);
/// ```
///
/// # References
///
/// Same method as `convolve_auto`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn convolve_axis<S: Sample>(
    x: &[S],
    shape: [usize; 2],
    axis: usize,
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
    lane: &mut [S],
) -> Result<usize, Error> {
    axis_run(x, (shape, axis, mode), k, out, scratch, lane, false)
}
/// Finds pattern matches in each row or column of a grid separately. Use it when you want to work
/// in only one direction.
///
/// **How it fits:** Use [`correlate_batch`] for consecutive records of different lengths.
/// [`output_len`] gives the new size along the selected axis. Read about [Discrete
/// convolution](https://en.wikipedia.org/wiki/Convolution#Discrete_convolution) on English Wikipedia.
///
/// Correlate each lane using [`correlate_auto`] and the layout of [`convolve_axis`].
/// # Errors
/// As [`convolve_axis`], before any buffer write.
/// # Examples
/// ```
/// use ricemath_conv::{auto::correlate_axis, Complex, Mode};
/// let (mut out, mut scratch, mut lane) = ([0.0_f64; 1], [Complex::ZERO; 2], [0.0; 2]);
/// assert_eq!(correlate_axis(&[3.0], [1, 1], 0, &[2.0], Mode::Full,
///     &mut out, &mut scratch, &mut lane), Ok(1));
/// assert_eq!(out, [6.0]);
/// ```
///
/// # References
///
/// Same method as `correlate_auto`.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn correlate_axis<S: Sample>(
    x: &[S],
    shape: [usize; 2],
    axis: usize,
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
    lane: &mut [S],
) -> Result<usize, Error> {
    axis_run(x, (shape, axis, mode), k, out, scratch, lane, true)
}
