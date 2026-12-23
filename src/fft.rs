//! The private FFT of the crate: an iterative, in-place, complex radix-2 transform.
//!
//! Design point G6 (`PLAN.md`). It is used only by the FFT methods (`fftconv`, `overlap_add`,
//! `stream`, `wiener`); it is not public. A row calls `crate::fft::twiddles` and
//! `crate::fft::fft` and does not edit this file. Method, so that the results are the same bits on
//! every platform and equal to the float mirror of the generator (`tools/oracle/mirror.py`):
//!
//! ```text
//! twiddles(w), w.len() = n / 2: w[j] = (cos t, -sin t), t = TAU * (j / n) in f64
//!     (libm::cos and libm::sin of each index, not a recurrence), rounded to the type.
//! fft(data, w, inverse), n = data.len() a power of two, w = twiddles of n:
//!     1. permute data into bit-reversed index order;
//!     2. for m = 2, 4, ..., n: for each block of m values, for j in 0..m/2:
//!            t = w[j * n / m] (conjugated when inverse); a = data[j]; p = data[j + m/2] * t;
//!            data[j] = a + p; data[j + m/2] = a - p.
//!     The inverse is not scaled: the caller multiplies by 1 / n.
//! ```

use crate::complex::Complex;
use crate::error::{Error, invalid};
use crate::float::{Float, index_f64};

/// Fills `w` with the twiddle factors of FFT length `2 w.len()`:
/// `w[j] = exp(-2 pi i j / n)`, computed in `f64` by `libm` for each index.
///
/// The table is stored in bit-reversed order: slot `p` holds the factor of index `k`, where `k` is
/// `p` with its `log2(w.len())` low bits reversed. Every stage of half size `h` then reads the
/// slots `0..h` only, so the early stages touch a small part of the table, and the table keeps
/// `n / 2` values (the scratch length does not change).
pub(crate) fn twiddles<T: Float>(w: &mut [Complex<T>]) {
    let n = index_f64(w.len()) * 2.0;
    let bits = w.len().trailing_zeros();
    for (p, slot) in w.iter_mut().enumerate() {
        let k = reverse_low_bits(p, bits);
        let t = core::f64::consts::TAU * (index_f64(k) / n);
        *slot = Complex::new(T::from_f64(libm::cos(t)), T::from_f64(-libm::sin(t)));
    }
}

/// Reverses the low `bits` bits of `p` (`p < 2^bits`); zero bits give zero.
fn reverse_low_bits(p: usize, bits: u32) -> usize {
    let shift = usize::BITS - bits;
    p.reverse_bits().checked_shr(shift).unwrap_or(0)
}

/// The in-place radix-2 FFT of `data` (forward: `sum_t data[t] exp(-2 pi i t f / n)`; inverse:
/// the sign `+`, not scaled). `w` holds the twiddles of `n = data.len()` ([`twiddles`]).
///
/// # Errors
///
/// [`Error::InvalidInput`] `data` when its length is not a power of two, or `w` when
/// `w.len() != n / 2`.
pub(crate) fn fft<T: Float>(
    data: &mut [Complex<T>],
    w: &[Complex<T>],
    inverse: bool,
) -> Result<(), Error> {
    let n = data.len();
    if !n.is_power_of_two() {
        return Err(invalid("data", "the FFT length must be a power of two"));
    }
    if w.len() != n / 2 {
        return Err(invalid("w", "the twiddle table must have n / 2 values"));
    }
    if n == 1 {
        return Ok(());
    }
    let shift = usize::BITS - n.trailing_zeros();
    for i in 0..n {
        let r = i.reverse_bits() >> shift;
        if i < r {
            data.swap(i, r);
        }
    }
    let mut m = 2;
    while m <= n {
        let half = m / 2;
        let lg = half.trailing_zeros();
        for block in data.chunks_exact_mut(m) {
            let (lo, hi) = block.split_at_mut(half);
            for (j, (a, b)) in lo.iter_mut().zip(hi.iter_mut()).enumerate() {
                let t = w.get(reverse_low_bits(j, lg)).copied().unwrap_or(Complex::ZERO);
                let t = if inverse { t.conj() } else { t };
                let p = *b * t;
                let x = *a;
                *a = x + p;
                *b = x - p;
            }
        }
        m *= 2;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{fft, twiddles};
    use crate::complex::Complex;
    use crate::float::{Float, index_f64};

    /// The naive DFT in f64 (twiddles by libm per product index), for comparison.
    fn dft(v: &[Complex<f64>], sign: f64) -> [Complex<f64>; 16] {
        let mut out = [Complex::ZERO; 16];
        let n = index_f64(v.len());
        for (f, o) in out.iter_mut().take(v.len()).enumerate() {
            for (t, x) in v.iter().enumerate() {
                let a = core::f64::consts::TAU * (index_f64((t * f) % v.len()) / n);
                *o = *o + *x * Complex::new(libm::cos(a), sign * libm::sin(a));
            }
        }
        out
    }

    fn input() -> [Complex<f64>; 16] {
        let mut v = [Complex::ZERO; 16];
        for (i, s) in v.iter_mut().enumerate() {
            let a = index_f64(i);
            *s = Complex::new(libm::sin(1.3 * a + 0.2), libm::cos(0.7 * a * a) - 0.25);
        }
        v
    }

    #[test]
    fn matches_the_naive_dft_within_the_norm_bound() {
        let x = input();
        for n in [1_usize, 2, 4, 8, 16] {
            for inverse in [false, true] {
                let mut w = [Complex::ZERO; 8];
                twiddles(&mut w[..n / 2]);
                let mut d = x;
                fft(&mut d[..n], &w[..n / 2], inverse).unwrap();
                let r = dft(&x[..n], if inverse { 1.0 } else { -1.0 });
                let (mut e2, mut x2) = (0.0_f64, 0.0_f64);
                for i in 0..n {
                    e2 += (d[i] - r[i]).norm_sqr();
                    x2 += x[i].norm_sqr();
                }
                // ||error|| <= 4 eps log2(n) sqrt(n) ||x|| (the naive DFT has its own error).
                let lg = f64::from(n.trailing_zeros().max(1));
                let bound = 4.0 * f64::EPSILON * lg * (index_f64(n) * x2).sqrt();
                assert!(
                    e2.sqrt() <= bound,
                    "n {n}: error {} bound {bound}",
                    e2.sqrt()
                );
            }
        }
    }

    #[test]
    fn round_trip_and_delta() {
        let x = input();
        let mut w = [Complex::ZERO; 8];
        twiddles(&mut w);
        let mut d = x;
        fft(&mut d, &w, false).unwrap();
        fft(&mut d, &w, true).unwrap();
        for (a, b) in d.iter().zip(x.iter()) {
            assert!((a.scale(1.0 / 16.0) - *b).abs() <= 8.0 * f64::EPSILON);
        }
        let mut delta = [Complex::<f32>::ZERO; 8];
        delta[0] = Complex::new(1.0, 0.0);
        let mut w32 = [Complex::<f32>::ZERO; 4];
        twiddles(&mut w32);
        fft(&mut delta, &w32, false).unwrap();
        assert!(delta.iter().all(|z| *z == Complex::new(1.0, 0.0)));
        assert_eq!(w32[0], Complex::new(1.0, -0.0));
        assert!(<f32 as Float>::to_f64(w32[2].re).abs() < 1e-7);
    }

    #[test]
    fn four_point_impulse_has_exact_spectrum_in_both_directions() {
        // Given an impulse at index 1, reversal exchanges indices 1 and 2;
        // indices 0 and 3 are fixed points. The DFT is [1, -i, -1, i].
        for inverse in [false, true] {
            let mut data = [Complex::ZERO; 4];
            data[1] = Complex::new(1.0_f64, 0.0);
            let w = [Complex::new(1.0, 0.0), Complex::new(0.0, -1.0)];
            // When transforming, then both fixed points and the exchanged pair agree.
            assert_eq!(fft(&mut data, &w, inverse), Ok(()));
            let sign = if inverse { 1.0 } else { -1.0 };
            let expected = [
                Complex::new(1.0, 0.0),
                Complex::new(0.0, sign),
                Complex::new(-1.0, 0.0),
                Complex::new(0.0, -sign),
            ];
            for (actual, expected) in data.iter().zip(expected) {
                assert!((*actual - expected).norm_sqr() <= f64::EPSILON);
            }
        }
    }

    #[test]
    fn rejects_bad_lengths() {
        let mut d = [Complex::<f64>::ZERO; 6];
        let w = [Complex::<f64>::ZERO; 3];
        assert!(fft(&mut d, &w, false).is_err());
        let mut d = [Complex::<f64>::ZERO; 8];
        assert!(fft(&mut d, &w, false).is_err());
        let mut one = [Complex::new(2.0_f64, 1.0)];
        assert_eq!(fft(&mut one, &[], false), Ok(()));
        assert_eq!(one[0], Complex::new(2.0, 1.0));
    }
}
