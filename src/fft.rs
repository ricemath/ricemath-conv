//! The private FFT of the crate: an iterative, in-place, complex radix-2 transform.
//!
//! Design point G6 (`PLAN.md`). It is used only by the FFT methods (`fftconv`, `overlap_add`,
//! `stream`, `wiener`); it is not public. A row calls `crate::fft::twiddles` and
//! `crate::fft::fft` and does not edit this file. Method, so that the results are the same bits on
//! every platform (the sign and payload bits of a NaN are not part of this claim and can differ)
//! and equal to the float mirror of the generator (`tools/oracle/mirror.py`):
//!
//! ```text
//! twiddles(w), w.len() = n / 2: slot p holds (cos t, -sin t), t = TAU * (k / n) in f64 with
//!     k = p with its log2(n/2) low bits reversed (libm::cos and libm::sin of each index, not a
//!     recurrence), rounded to the type. The stage of half size h reads slot rev(j) for j < h.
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

/// The slot after `r` for the next index: adds one at the top of the `lg` reversed bits, with carry
/// downward. For `r = reverse_low_bits(j, lg)` the result is `reverse_low_bits(j + 1, lg)`.
pub(crate) fn next_reversed(r: usize, lg: u32) -> usize {
    if lg == 0 {
        return r;
    }
    let mut bit = 1_usize << (lg - 1);
    let mut r = r;
    while bit != 0 && r & bit != 0 {
        r ^= bit;
        bit >>= 1;
    }
    if bit != 0 { r ^ bit } else { r }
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
        if T::stage(data, w, m, inverse) {
            m *= 2;
            continue;
        }
        let lg = half.trailing_zeros();
        for block in data.chunks_exact_mut(m) {
            let (lo, hi) = block.split_at_mut(half);
            // `r` is the slot of index j: `reverse_low_bits(j, lg)`, stepped without bit reversal.
            let mut r = 0_usize;
            for (a, b) in lo.iter_mut().zip(hi.iter_mut()) {
                let t = w.get(r).copied().unwrap_or(Complex::ZERO);
                let t = if inverse { t.conj() } else { t };
                let p = *b * t;
                let x = *a;
                *a = x + p;
                *b = x - p;
                r = next_reversed(r, lg);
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
        // Slot 1 holds index k = 2 of the table of 8 (bit-reversed order): cos(pi/2) = 0.
        assert!(<f32 as Float>::to_f64(w32[1].re).abs() < 1e-7);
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

// Needs `std` (Vec, Instant, println), so it is built only with the `std` feature; the crate is
// `no_std` without it, and the no_std test run skips these bit comparisons.
#[cfg(all(test, feature = "std"))]
mod packed_tests {
    use super::{fft, reverse_low_bits, twiddles};
    use crate::complex::Complex;
    use crate::error::Error;
    use crate::float::{Float, index_f64};
    use std::time::Instant;
    use std::vec::Vec;

    /// Copy of the natural-order table of the previous version (kept only for bit comparison).
    fn old_twiddles<T: Float>(w: &mut [Complex<T>]) {
        let n = index_f64(w.len()) * 2.0;
        for (j, slot) in w.iter_mut().enumerate() {
            let t = core::f64::consts::TAU * (index_f64(j) / n);
            *slot = Complex::new(T::from_f64(libm::cos(t)), T::from_f64(-libm::sin(t)));
        }
    }

    /// Copy of the previous butterfly loop with the strided table (kept only for bit comparison).
    fn old_fft<T: Float>(
        data: &mut [Complex<T>],
        w: &[Complex<T>],
        inverse: bool,
    ) -> Result<(), Error> {
        let n = data.len();
        if !n.is_power_of_two() || w.len() != n / 2 {
            return Err(crate::error::invalid("data", "bad length"));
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
            let stride = n / m;
            for block in data.chunks_exact_mut(m) {
                let (lo, hi) = block.split_at_mut(half);
                for ((a, b), t) in lo
                    .iter_mut()
                    .zip(hi.iter_mut())
                    .zip(w.iter().step_by(stride))
                {
                    let t = if inverse { t.conj() } else { *t };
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

    /// Inputs: normal, zero, signed zero, subnormal, infinite and NaN values.
    const VALUES: [f64; 12] = [
        0.0,
        -0.0,
        1.0,
        -1.5,
        0.3,
        1e-40,
        1e-310,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        2.75,
        -0.125,
    ];

    /// The bits of one part; every NaN counts as the same value, because the sign and the payload
    /// of a NaN are not defined by the processor family (only finite inputs have a bit promise).
    fn part_bits(x: f64) -> u64 {
        if x.is_nan() {
            f64::NAN.to_bits()
        } else {
            x.to_bits()
        }
    }

    fn bits<T: Float>(z: Complex<T>) -> (u64, u64) {
        (part_bits(z.re.to_f64()), part_bits(z.im.to_f64()))
    }

    fn input<T: Float>(n: usize) -> Vec<Complex<T>> {
        (0..n)
            .map(|i| {
                Complex::new(
                    T::from_f64(VALUES.get((i * 5) % 12).copied().unwrap_or(0.0)),
                    T::from_f64(VALUES.get((i * 7 + 3) % 12).copied().unwrap_or(0.0)),
                )
            })
            .collect()
    }

    fn same_bits_for<T: Float>() {
        for n in [1_usize, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024] {
            for inverse in [false, true] {
                let mut wo = std::vec![Complex::<T>::ZERO; n / 2];
                let mut wn = std::vec![Complex::<T>::ZERO; n / 2];
                old_twiddles(&mut wo);
                twiddles(&mut wn);
                let bits_of = n.max(2).trailing_zeros() - 1;
                for (p, z) in wn.iter().enumerate() {
                    let k = reverse_low_bits(p, bits_of);
                    assert_eq!(
                        wo.get(k).map(|v| bits(*v)),
                        Some(bits(*z)),
                        "table slot {p} for n {n}"
                    );
                }
                let src = input::<T>(n);
                let mut old = src.clone();
                let mut new = src;
                assert!(old_fft(&mut old, &wo, inverse).is_ok());
                assert!(fft(&mut new, &wn, inverse).is_ok());
                for (i, (o, z)) in old.iter().zip(new.iter()).enumerate() {
                    assert_eq!(bits(*o), bits(*z), "n {n} inverse {inverse} index {i}");
                }
            }
        }
    }

    #[test]
    fn f64_output_bits_equal_the_old_code() {
        same_bits_for::<f64>();
    }

    #[test]
    fn f32_output_bits_equal_the_old_code() {
        same_bits_for::<f32>();
    }

    #[test]
    fn signed_zero_and_nan_inputs_keep_their_bits() {
        let n = 8;
        let mut wo = [Complex::<f64>::ZERO; 4];
        let mut wn = [Complex::<f64>::ZERO; 4];
        old_twiddles(&mut wo);
        twiddles(&mut wn);
        let src = [
            Complex::new(-0.0, 0.0),
            Complex::new(f64::NAN, -0.0),
            Complex::new(0.0, f64::INFINITY),
            Complex::new(-0.0, -0.0),
            Complex::new(1.0, 0.0),
            Complex::new(0.0, 0.0),
            Complex::new(f64::NEG_INFINITY, 1.0),
            Complex::new(-0.0, f64::NAN),
        ];
        let mut old = src;
        let mut new = src;
        old_fft(&mut old[..n], &wo, false).unwrap();
        fft(&mut new[..n], &wn, false).unwrap();
        for (o, z) in old.iter().zip(new.iter()) {
            assert_eq!(bits(*o), bits(*z));
        }
    }

    /// Pseudo-random finite values (xorshift), a few zeros of both signs, a few near the limit.
    #[cfg(feature = "simd")]
    fn finite_input<T: Float>(n: usize, kind: u32) -> Vec<Complex<T>> {
        let mut s = 0x9E37_79B9_7F4A_7C15_u64 ^ u64::from(kind);
        let mut next = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        let big = T::from_f64(1e30).to_f64() * 1e-10;
        (0..n)
            .map(|_| {
                let mut part = || {
                    let v = next();
                    let u = index_f64((v >> 11) as usize) / 9_007_199_254_740_992.0 - 0.5;
                    let x = match kind {
                        0 => u,
                        1 => match v % 4 {
                            0 => 0.0,
                            1 => -0.0,
                            2 => u,
                            _ => -u,
                        },
                        _ => u * big,
                    };
                    T::from_f64(x)
                };
                let re = part();
                Complex::new(re, part())
            })
            .collect()
    }

    #[cfg(feature = "simd")]
    fn simd_same_bits<T: Float>() {
        let mut n = 2_usize;
        while n <= 4096 {
            for inverse in [false, true] {
                for kind in 0..3 {
                    let mut wo = std::vec![Complex::<T>::ZERO; n / 2];
                    let mut wn = std::vec![Complex::<T>::ZERO; n / 2];
                    old_twiddles(&mut wo);
                    twiddles(&mut wn);
                    let src = finite_input::<T>(n, kind);
                    let mut old = src.clone();
                    let mut new = src;
                    assert!(old_fft(&mut old, &wo, inverse).is_ok());
                    assert!(fft(&mut new, &wn, inverse).is_ok());
                    for (i, (o, z)) in old.iter().zip(new.iter()).enumerate() {
                        assert_eq!(bits(*o), bits(*z), "n {n} inv {inverse} kind {kind} i {i}");
                    }
                }
            }
            n *= 2;
        }
    }

    #[cfg(feature = "simd")]
    #[test]
    fn simd_f64_bits_equal_the_scalar_code() {
        simd_same_bits::<f64>();
    }

    #[cfg(feature = "simd")]
    #[test]
    fn simd_f32_bits_equal_the_scalar_code() {
        simd_same_bits::<f32>();
    }

    /// Timing only; compare the output with and without `--features simd`.
    #[test]
    #[ignore = "timing benchmark, run by hand"]
    fn benchmark_fft_sizes() {
        for n in [1024_usize, 65_536] {
            let src = finite_bench::<f64>(n);
            let mut w = std::vec![Complex::<f64>::ZERO; n / 2];
            twiddles(&mut w);
            let mut work = src.clone();
            let mut best = f64::MAX;
            for round in 0..40 {
                work.copy_from_slice(&src);
                let t0 = Instant::now();
                fft(&mut work, &w, false).unwrap();
                let e = t0.elapsed().as_secs_f64();
                if round > 4 {
                    best = best.min(e);
                }
            }
            std::println!("n {n}: fft best {:.2} us", best * 1e6);
        }
    }

    fn finite_bench<T: Float>(n: usize) -> Vec<Complex<T>> {
        (0..n)
            .map(|i| {
                Complex::new(
                    T::from_f64(index_f64(i % 97) / 97.0 - 0.5),
                    T::from_f64(index_f64(i % 13) / 13.0 - 0.5),
                )
            })
            .collect()
    }

    /// Timing only: `cargo test --release ... benchmark_65536_points -- --ignored --nocapture`.
    /// It prints the ratio and asserts nothing, so a busy machine cannot fail a test.
    #[test]
    #[ignore = "timing benchmark, run by hand"]
    fn benchmark_65536_points() {
        let n = 65_536;
        let src = input::<f64>(n);
        let mut wo = std::vec![Complex::<f64>::ZERO; n / 2];
        let mut wn = std::vec![Complex::<f64>::ZERO; n / 2];
        old_twiddles(&mut wo);
        twiddles(&mut wn);
        let mut work = src.clone();
        let (mut best_old, mut best_new) = (f64::MAX, f64::MAX);
        for round in 0..12 {
            work.copy_from_slice(&src);
            let t0 = Instant::now();
            old_fft(&mut work, &wo, false).unwrap();
            let old_s = t0.elapsed().as_secs_f64();
            work.copy_from_slice(&src);
            let t1 = Instant::now();
            fft(&mut work, &wn, false).unwrap();
            let new_s = t1.elapsed().as_secs_f64();
            if round > 1 {
                best_old = best_old.min(old_s);
                best_new = best_new.min(new_s);
            }
        }
        std::println!(
            "n {n}: old {:.1} us, new {:.1} us, ratio {:.3}",
            best_old * 1e6,
            best_new * 1e6,
            best_old / best_new
        );
    }
}
