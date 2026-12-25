//! Linear convolution and correlation by one FFT of length `L` (zero padding, no wrap-around).
//!
//! Status: implemented (seed). It proves the private FFT (`src/fft.rs`) on the fixtures; the
//! rows `overlap_add`, `stream` and `wiener` use the same FFT and the helpers
//! `crate::fftconv::split_scratch` and `crate::fftconv::load`.
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/fftconv.yaml` | `fftconvolve`, `fftcorrelate` | `values.tsv fftconvolve`, `values.tsv fftcorrelate` |
//!
//! Method (design point G6 of `PLAN.md`), `L = crate::mode::fft_len(nx, nk)`:
//!
//! ```text
//! scratch = [a: L | b: L | w: L / 2]; twiddles(w)
//! a = x as complex, zero padded to L; b = k (correlate: conj(k[nk - 1 - j])), zero padded
//! fft(a); fft(b); a[i] = a[i] * b[i]; inverse fft(a)
//! out[i] = from_complex(a[start + i] * (1 / L))   (1 / L is exact: L is a power of two)
//! ```
//!
//! Accuracy: a norm bound, not an elementwise one: `||y - y_exact||_2 <= K eps log2(L)
//! ||x||_2 ||k||_2` with a small `K` (the fixtures state it). An output much smaller than
//! `||x|| ||k||` can have a large relative error; use `crate::direct` for such data.
//! Non-finite input: when a sample of `x` or `k` is not finite, every output is NaN (the FFT
//! spreads it; the function sets the outputs to NaN without a transform, so the rule is exact).

use crate::complex::Complex;
use crate::error::{Error, at_least};
use crate::fft::{fft, twiddles};
use crate::float::{Float, index_f64};
use crate::mode::{Mode, check_linear, fft_len};
use crate::sample::{Sample, all_finite};

/// A scratch slice split into two FFT buffers of length `n` and the `n / 2` twiddles.
pub(crate) type Parts<'a, T> = (
    &'a mut [Complex<T>],
    &'a mut [Complex<T>],
    &'a mut [Complex<T>],
);

/// Splits `scratch` into `(a, b, w)` of lengths `n`, `n` and `n / 2` and fills `w` with the
/// twiddles of `n`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `scratch` when it is shorter than `2 n + n / 2`.
pub(crate) fn split_scratch<T: Float>(
    scratch: &mut [Complex<T>],
    n: usize,
) -> Result<Parts<'_, T>, Error> {
    at_least("scratch", scratch.len(), 2 * n + n / 2)?;
    let (a, rest) = scratch.split_at_mut(n);
    let (b, rest) = rest.split_at_mut(n);
    let (w, _) = rest.split_at_mut(n / 2);
    twiddles(w);
    Ok((a, b, w))
}

/// Writes `src` as complex values into `dst` and zeros after it; with `reverse_conj` the values
/// `conj(src[len - 1 - j])` (the kernel of a correlation).
pub(crate) fn load<S: Sample>(dst: &mut [Complex<S::Real>], src: &[S], reverse_conj: bool) {
    let zeros = core::iter::repeat(Complex::ZERO);
    if reverse_conj {
        let vals = src.iter().rev().map(|s| s.conj().to_complex());
        for (d, v) in dst.iter_mut().zip(vals.chain(zeros)) {
            *d = v;
        }
    } else {
        for (d, v) in dst
            .iter_mut()
            .zip(src.iter().map(|s| s.to_complex()).chain(zeros))
        {
            *d = v;
        }
    }
}

fn run<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
    correlate: bool,
) -> Result<usize, Error> {
    let (start, n) = check_linear(x.len(), k.len(), mode, out.len())?;
    let l = fft_len(x.len(), k.len())?;
    let (a, b, w) = split_scratch(scratch, l)?;
    let out = out.get_mut(..n).unwrap_or(&mut []);
    if !(all_finite(x) && all_finite(k)) {
        out.fill(S::NAN);
        return Ok(n);
    }
    load(a, x, false);
    load(b, k, correlate);
    fft(a, w, false)?;
    fft(b, w, false)?;
    for (p, q) in a.iter_mut().zip(b.iter()) {
        *p = *p * *q;
    }
    fft(a, w, true)?;
    let inv = S::Real::from_f64(1.0 / index_f64(l));
    for (o, v) in out.iter_mut().zip(a.iter().skip(start)) {
        *o = S::from_complex(v.scale(inv));
    }
    Ok(n)
}

/// Applies your filter to a whole signal with a fast transform. Use it when direct filtering
/// would need too many sums.
///
/// **How it fits:** Reserve work space with [`fft_scratch_len`](crate::mode::fft_scratch_len). Use
/// [`convolve`](crate::direct::convolve) when accuracy of small individual outputs matters. Read about
/// [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform) on English Wikipedia.
///
/// Linear convolution of `x` with `k` by one FFT of length `L = fft_len(x.len(), k.len())`;
/// writes the outputs of `mode` into `out[..n]` and returns `n`. The same outputs as
/// `crate::direct::convolve` within the norm bound of the module doc.
///
/// `scratch` holds at least `crate::mode::fft_scratch_len(x.len(), k.len())` complex values;
/// its contents on return are not specified.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in this order: `x` or `k` empty; `k` longer than `x` with
/// [`Mode::Valid`] (name `k`); `out` shorter than `n`; `scratch` too short.
/// [`Error::NoValue`] when `L` does not fit in `usize`.
///
/// # Examples
///
/// ```
/// use ricemath_conv::fftconv::fftconvolve;
/// use ricemath_conv::mode::{Mode, fft_scratch_len};
/// use ricemath_conv::Complex;
/// let mut out = [0.0_f64; 3];
/// let mut scratch = [Complex::ZERO; 20];
/// assert_eq!(fft_scratch_len(3, 3), Ok(20));
/// fftconvolve(&[1.0, 2.0, 3.0], &[0.0, 1.0, 0.5], Mode::Same, &mut out, &mut scratch).unwrap();
/// for (y, e) in out.iter().zip([1.0, 2.5, 4.0]) {
///     assert!((y - e).abs() < 1e-14);
/// }
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/fftconv.md#fftconvolve`.
/// - `Oppenheim and Schafer`, Discrete-Time Signal Processing; role: algorithm; locator: missing; no source text was read.
/// - `Cooley and Tukey` (1965), An algorithm for the machine calculation of complex Fourier series; role: algorithm; locator: missing; no source text was read.
/// - `Higham`, Accuracy and Stability of Numerical Algorithms; role: range; locator: missing; no source text was read.
/// - `SciPy developers`, scipy.signal.convolve, documented output modes full, same and valid; role: see-also; locator: missing; no source text was read.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn fftconvolve<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error> {
    run(x, k, mode, out, scratch, false)
}

/// Compares a pattern with a whole signal with a fast transform. Use it to search a long record
/// for a match.
///
/// **How it fits:** Use [`correlate`](crate::direct::correlate) for direct sums or
/// [`oacorrelate`](crate::overlap_add::oacorrelate) for a long record and short pattern. Reserve work
/// space with [`fft_scratch_len`](crate::mode::fft_scratch_len). Read about
/// [FFT](https://en.wikipedia.org/wiki/Fast_Fourier_transform) on English Wikipedia.
///
/// Linear correlation of `x` with `k` by one FFT: `fftconvolve(x, reverse(conj(k)))`; the same
/// outputs as `crate::direct::correlate` within the norm bound of the module doc.
///
/// # Errors
///
/// As [`fftconvolve`].
///
/// # Examples
///
/// ```
/// use ricemath_conv::fftconv::fftcorrelate;
/// use ricemath_conv::mode::Mode;
/// use ricemath_conv::Complex;
/// let mut out = [0.0_f32; 2];
/// let mut scratch = [Complex::ZERO; 10];
/// fftcorrelate(&[1.0, 2.0, 3.0], &[1.0, 1.0], Mode::Valid, &mut out, &mut scratch).unwrap();
/// assert!((out[0] - 3.0).abs() < 1e-6 && (out[1] - 5.0).abs() < 1e-6);
/// ```
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/fftconv.md#fftcorrelate`.
/// - `Oppenheim and Schafer`, Discrete-Time Signal Processing; role: algorithm; locator: missing; no source text was read.
/// - `Cooley and Tukey` (1965), An algorithm for the machine calculation of complex Fourier series; role: algorithm; locator: missing; no source text was read.
/// - `Higham`, Accuracy and Stability of Numerical Algorithms; role: range; locator: missing; no source text was read.
/// - `SciPy developers`, scipy.signal.convolve, documented output modes full, same and valid; role: see-also; locator: missing; no source text was read.
///
/// Sources are incomplete: no source text was read and no full derivation is written yet.
pub fn fftcorrelate<S: Sample>(
    x: &[S],
    k: &[S],
    mode: Mode,
    out: &mut [S],
    scratch: &mut [Complex<S::Real>],
) -> Result<usize, Error> {
    run(x, k, mode, out, scratch, true)
}

#[cfg(test)]
mod tests {
    use super::{load, split_scratch};
    use crate::complex::Complex;

    #[test]
    fn load_pads_and_reverses() {
        let mut d = [Complex::new(9.0_f64, 9.0); 4];
        load(&mut d, &[1.0_f64, 2.0], false);
        assert_eq!(d[1], Complex::new(2.0, 0.0));
        assert_eq!(d[3], Complex::ZERO);
        let z = [Complex::new(1.0_f32, 1.0), Complex::new(2.0, -3.0)];
        let mut e = [Complex::new(9.0_f32, 9.0); 3];
        load(&mut e, &z, true);
        assert_eq!(
            e,
            [
                Complex::new(2.0, 3.0),
                Complex::new(1.0, -1.0),
                Complex::ZERO
            ]
        );
    }

    #[test]
    fn scratch_is_split_and_checked() {
        let mut s = [Complex::<f64>::ZERO; 10];
        let (a, b, w) = split_scratch(&mut s, 4).unwrap();
        assert_eq!((a.len(), b.len(), w.len()), (4, 4, 2));
        assert_eq!(w[0], Complex::new(1.0, -0.0));
        assert!(split_scratch(&mut s, 8).is_err());
    }
}
