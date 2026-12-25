//! Linear convolution and correlation by overlap-add: blocks of the signal, one FFT length `N`.
//!
//! Status: implemented. Row `OVERLAP-ADD`; tests in `tests/overlap_add.rs`,
//! specification in `spec/overlap_add.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn oaconvolve<S: Sample>(x: &[S], k: &[S], mode: Mode, out: &mut [S],
//!     scratch: &mut [Complex<S::Real>]) -> Result<usize, Error>
//! pub fn oacorrelate<S: Sample>(x: &[S], k: &[S], mode: Mode, out: &mut [S],
//!     scratch: &mut [Complex<S::Real>]) -> Result<usize, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/overlap_add.yaml` | `oaconvolve`, `oacorrelate` | `values.tsv oaconvolve`, `values.tsv oacorrelate` |
//!
//! Input rules and errors: exactly as `crate::fftconv::fftconvolve` (call
//! `crate::mode::check_linear` first, then `crate::mode::oa_block_len`, then
//! `crate::fftconv::split_scratch(scratch, N)`; `scratch.len() >=
//! crate::mode::oa_scratch_len(nx, nk)`). Non-finite input: every output is NaN, as
//! `fftconvolve`. `oacorrelate(x, k)` is `oaconvolve(x, reverse(conj(k)))`.
//!
//! Method (the fixture bound was measured with a float mirror of exactly this method):
//!
//! ```text
//! N = oa_block_len(nx, nk); P = N - nk + 1 (signal samples per block)
//! (a, b, w) = split_scratch(scratch, N); load(b, k, correlate); fft(b, w, false)
//! out[..n] = 0
//! for each block start s = 0, P, 2P, ... < nx:
//!     load(a, x[s .. min(s + P, nx)], false); fft(a); a[i] = a[i] * b[i]; inverse fft(a)
//!     for i in 0 .. (block length + nk - 1): full output t = s + i;
//!         when start <= t < start + n: out[t - start] += from_complex(a[i] * (1 / N))
//! ```
//!
//! Blocks are added in increasing `s`. Accuracy: the norm bound of the fixtures
//! (`norm:K`, scale `max(1, log2 N) ||x||_2 ||k||_2`).

use crate::complex::Complex;
use crate::error::Error;
use crate::fft::fft;
use crate::fftconv::{load, split_scratch};
use crate::float::{Float, index_f64};
use crate::mode::{Mode, check_linear, oa_block_len};
use crate::sample::{Sample, all_finite};

fn run<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
    correlate: bool,
) -> Result<usize, Error> {
    let (start, n) = check_linear(x.len(), k.len(), mode, out.len())?;
    let block_len = oa_block_len(x.len(), k.len())?;
    let (a, b, w) = split_scratch(scratch, block_len)?;
    let out = out.get_mut(..n).unwrap_or(&mut []);
    if !(all_finite(x) && all_finite(k)) {
        out.fill(S::NAN);
        return Ok(n);
    }
    load(b, k, correlate);
    fft(b, w, false)?;
    out.fill(S::ZERO);
    let p = block_len - k.len() + 1;
    let inv = S::Real::from_f64(1.0 / index_f64(block_len));
    for (block_index, block) in x.chunks(p).enumerate() {
        let s = block_index * p;
        load(a, block, false);
        fft(a, w, false)?;
        for (v, kernel) in a.iter_mut().zip(b.iter()) {
            *v = *v * *kernel;
        }
        fft(a, w, true)?;
        for (i, v) in a.iter().take(block.len() + k.len() - 1).enumerate() {
            let t = s + i;
            if t >= start {
                if let Some(o) = out.get_mut(t - start) {
                    *o = *o + S::from_complex(v.scale(inv));
                }
            }
        }
    }
    Ok(n)
}

/// Filters a long record in smaller pieces. Use it when the filter is short compared with the
/// record.
///
/// **How it fits:** Use [`oa_block_len`] and [`oa_scratch_len`](crate::mode::oa_scratch_len) to plan
/// work space. [`fftconvolve`](crate::fftconv::fftconvolve) instead transforms the whole record at
/// once. Read about [overlap-add method](https://en.wikipedia.org/wiki/Overlap%E2%80%93add_method) on
/// English Wikipedia.
///
/// Linear convolution: full output `t` is `sum_j k[j] x[t - j]`, evaluated by overlap-add.
/// Writes the mode window into `out[..n]` and returns `n`; see the module's norm bound.
///
/// Inputs must be nonempty; [`Mode::Valid`] requires `k.len() <= x.len()`.
/// `out` holds at least `crate::mode::output_len` values and `scratch` at least
/// `crate::mode::oa_scratch_len(x.len(), k.len())` complex values. Scratch contents on
/// return are unspecified. Any non-finite input makes every output NaN.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in order: empty `x`, empty `k`, longer `k` in valid
/// mode, short `out`, short `scratch`. [`Error::NoValue`] if a length does not fit in `usize`.
///
/// # Examples
///
/// ```
/// use ricemath_conv::overlap_add::oaconvolve;
/// use ricemath_conv::{Complex, Mode};
/// let mut out = [0.0_f64; 4];
/// let mut scratch = [Complex::ZERO; 10];
/// assert_eq!(oaconvolve(&[1.0, 2.0, 3.0], &[1.0, 0.5], Mode::Full,
///     &mut out, &mut scratch), Ok(4));
/// for (y, expected) in out.iter().zip([1.0, 2.5, 4.0, 1.5]) {
///     assert!((y - expected).abs() < 1e-14);
/// }
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/overlap_add.md#oaconvolve`.
/// - `Oppenheim and Schafer`, Discrete-Time Signal Processing; role: algorithm; locator: missing; no source text was read.
/// - `Cooley and Tukey` (1965), An algorithm for the machine calculation of complex Fourier series; role: algorithm; locator: missing; no source text was read.
/// - `Higham`, Accuracy and Stability of Numerical Algorithms; role: range; locator: missing; no source text was read.
/// - `SciPy developers`, scipy.signal.convolve, documented output modes full, same and valid; role: see-also; locator: missing; no source text was read.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn oaconvolve<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error> {
    run(x, k, mode, out, scratch, false)
}

/// Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of
/// the whole record.
///
/// **How it fits:** Reserve work space with [`oa_scratch_len`](crate::mode::oa_scratch_len).
/// [`correlate`](crate::direct::correlate) provides direct sums when small scores need individual
/// accuracy. Read about [overlap-add method](https://en.wikipedia.org/wiki/Overlap%E2%80%93add_method)
/// on English Wikipedia.
///
/// Linear correlation by overlap-add: `oaconvolve(x, reverse(conj(k)))` bit for bit.
/// Full output `t` is `sum_j conj(k[k.len() - 1 - j]) x[t - j]`.
/// Writes the mode window into `out[..n]` and returns `n`.
///
/// The input and buffer rules, non-finite rule and norm bound are as for [`oaconvolve`].
///
/// # Errors
///
/// As [`oaconvolve`], in the same order.
///
/// # Examples
///
/// ```
/// use ricemath_conv::overlap_add::oacorrelate;
/// use ricemath_conv::{Complex, Mode};
/// let mut out = [0.0_f32; 2];
/// let mut scratch = [Complex::ZERO; 10];
/// assert_eq!(oacorrelate(&[1.0, 2.0, 3.0], &[1.0, 1.0], Mode::Valid,
///     &mut out, &mut scratch), Ok(2));
/// assert!((out[0] - 3.0).abs() < 1e-6 && (out[1] - 5.0).abs() < 1e-6);
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/overlap_add.md#oacorrelate`.
/// - `Oppenheim and Schafer`, Discrete-Time Signal Processing; role: algorithm; locator: missing; no source text was read.
/// - `Cooley and Tukey` (1965), An algorithm for the machine calculation of complex Fourier series; role: algorithm; locator: missing; no source text was read.
/// - `Higham`, Accuracy and Stability of Numerical Algorithms; role: range; locator: missing; no source text was read.
/// - `SciPy developers`, scipy.signal.convolve, documented output modes full, same and valid; role: see-also; locator: missing; no source text was read.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn oacorrelate<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error> {
    run(x, k, mode, out, scratch, true)
}
