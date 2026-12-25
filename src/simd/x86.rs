//! AVX2 kernels (x86-64). No fused multiply-add: a separate product and sum per term.

use core::arch::x86_64::{
    _mm256_add_pd, _mm256_add_ps, _mm256_loadu_pd, _mm256_loadu_ps, _mm256_mul_pd, _mm256_mul_ps,
    _mm256_set1_pd, _mm256_set1_ps, _mm256_setzero_pd, _mm256_setzero_ps, _mm256_storeu_pd,
    _mm256_storeu_ps,
};

fn has_avx2() -> bool {
    #[cfg(feature = "std")]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(feature = "std"))]
    {
        cfg!(target_feature = "avx2")
    }
}

pub(super) fn block16_f64(sums: &mut [f64; 16], w: &[f64], k: &[f64], rev: bool) -> bool {
    if !has_avx2() || w.len() < k.len() + 15 {
        return false;
    }
    // SAFETY: AVX2 is present (checked above), the only requirement of the kernel.
    unsafe { kernel_f64(sums, w, k, rev) }
}

pub(super) fn block16_f32(sums: &mut [f32; 16], w: &[f32], k: &[f32], rev: bool) -> bool {
    if !has_avx2() || w.len() < k.len() + 15 {
        return false;
    }
    // SAFETY: AVX2 is present (checked above), the only requirement of the kernel.
    unsafe { kernel_f32(sums, w, k, rev) }
}

#[target_feature(enable = "avx2")]
fn kernel_f64(sums: &mut [f64; 16], w: &[f64], k: &[f64], rev: bool) -> bool {
    let nk = k.len();
    let (mut s0, mut s1, mut s2, mut s3) = (
        _mm256_setzero_pd(),
        _mm256_setzero_pd(),
        _mm256_setzero_pd(),
        _mm256_setzero_pd(),
    );
    macro_rules! step {
        ($a:expr, $off:expr) => {{
            let Some(c) = w.get($off..$off + 16) else {
                return false;
            };
            let p = c.as_ptr();
            let av = _mm256_set1_pd($a);
            // SAFETY: `c` holds 16 samples; this load reads the first 4.
            let b0 = unsafe { _mm256_loadu_pd(p) };
            // SAFETY: this load reads samples 4 to 7 of `c`.
            let b1 = unsafe { _mm256_loadu_pd(p.wrapping_add(4)) };
            // SAFETY: this load reads samples 8 to 11 of `c`.
            let b2 = unsafe { _mm256_loadu_pd(p.wrapping_add(8)) };
            // SAFETY: this load reads samples 12 to 15 of `c`.
            let b3 = unsafe { _mm256_loadu_pd(p.wrapping_add(12)) };
            s0 = _mm256_add_pd(s0, _mm256_mul_pd(av, b0));
            s1 = _mm256_add_pd(s1, _mm256_mul_pd(av, b1));
            s2 = _mm256_add_pd(s2, _mm256_mul_pd(av, b2));
            s3 = _mm256_add_pd(s3, _mm256_mul_pd(av, b3));
        }};
    }
    if rev {
        for (m, &a) in k.iter().enumerate().rev() {
            step!(a, m);
        }
    } else {
        for (j, &a) in k.iter().enumerate() {
            step!(a, nk - 1 - j);
        }
    }
    let p = sums.as_mut_ptr();
    // SAFETY: `sums` holds 16 samples; this store writes the first 4.
    unsafe { _mm256_storeu_pd(p, s0) };
    // SAFETY: this store writes samples 4 to 7 of `sums`.
    unsafe { _mm256_storeu_pd(p.wrapping_add(4), s1) };
    // SAFETY: this store writes samples 8 to 11 of `sums`.
    unsafe { _mm256_storeu_pd(p.wrapping_add(8), s2) };
    // SAFETY: this store writes samples 12 to 15 of `sums`.
    unsafe { _mm256_storeu_pd(p.wrapping_add(12), s3) };
    true
}

#[target_feature(enable = "avx2")]
fn kernel_f32(sums: &mut [f32; 16], w: &[f32], k: &[f32], rev: bool) -> bool {
    let nk = k.len();
    let (mut s0, mut s1) = (_mm256_setzero_ps(), _mm256_setzero_ps());
    macro_rules! step {
        ($a:expr, $off:expr) => {{
            let Some(c) = w.get($off..$off + 16) else {
                return false;
            };
            let p = c.as_ptr();
            let av = _mm256_set1_ps($a);
            // SAFETY: `c` holds 16 samples; this load reads the first 8.
            let b0 = unsafe { _mm256_loadu_ps(p) };
            // SAFETY: this load reads samples 8 to 15 of `c`.
            let b1 = unsafe { _mm256_loadu_ps(p.wrapping_add(8)) };
            s0 = _mm256_add_ps(s0, _mm256_mul_ps(av, b0));
            s1 = _mm256_add_ps(s1, _mm256_mul_ps(av, b1));
        }};
    }
    if rev {
        for (m, &a) in k.iter().enumerate().rev() {
            step!(a, m);
        }
    } else {
        for (j, &a) in k.iter().enumerate() {
            step!(a, nk - 1 - j);
        }
    }
    let p = sums.as_mut_ptr();
    // SAFETY: `sums` holds 16 samples; this store writes the first 8.
    unsafe { _mm256_storeu_ps(p, s0) };
    // SAFETY: this store writes samples 8 to 15 of `sums`.
    unsafe { _mm256_storeu_ps(p.wrapping_add(8), s1) };
    true
}

use crate::complex::Complex;
use crate::fft::next_reversed;
use core::arch::x86_64::{
    __m256, __m256d, _mm256_addsub_pd, _mm256_addsub_ps, _mm256_movedup_pd, _mm256_movehdup_ps,
    _mm256_moveldup_ps, _mm256_permute_pd, _mm256_permute_ps, _mm256_set_pd, _mm256_set_ps,
    _mm256_sub_pd, _mm256_sub_ps, _mm256_xor_pd, _mm256_xor_ps,
};

/// Checks the stage shape: blocks of `m` values, `lg` bits of the half size, `need` butterflies
/// per vector. Returns the half size.
fn shape<T>(d: &[Complex<T>], w: &[Complex<T>], m: usize, need: usize) -> Option<usize> {
    let half = m / 2;
    if !has_avx2() || half < need || !m.is_power_of_two() || w.len() < half {
        return None;
    }
    if d.len() % m != 0 {
        return None;
    }
    Some(half)
}

pub(super) fn stage_f64(d: &mut [Complex<f64>], w: &[Complex<f64>], m: usize, inv: bool) -> bool {
    let Some(half) = shape(d, w, m, 2) else {
        return false;
    };
    // SAFETY: AVX2 is present (checked in `shape`), the only requirement of the kernel.
    unsafe { stage_kernel_f64(d, w, half, inv) };
    true
}

pub(super) fn stage_f32(d: &mut [Complex<f32>], w: &[Complex<f32>], m: usize, inv: bool) -> bool {
    let Some(half) = shape(d, w, m, 4) else {
        return false;
    };
    // SAFETY: AVX2 is present (checked in `shape`), the only requirement of the kernel.
    unsafe { stage_kernel_f32(d, w, half, inv) };
    true
}

#[target_feature(enable = "avx2")]
fn stage_kernel_f64(d: &mut [Complex<f64>], w: &[Complex<f64>], half: usize, inv: bool) {
    let lg = half.trailing_zeros();
    // Negating the imaginary lane of the twiddle gives the conjugate (exact).
    let flip = if inv {
        _mm256_set_pd(-0.0, 0.0, -0.0, 0.0)
    } else {
        _mm256_set_pd(0.0, 0.0, 0.0, 0.0)
    };
    for block in d.chunks_exact_mut(2 * half) {
        let (lo, hi) = block.split_at_mut(half);
        let mut r = 0_usize;
        for (a, b) in lo.chunks_exact_mut(2).zip(hi.chunks_exact_mut(2)) {
            let r1 = next_reversed(r, lg);
            let (Some(&t0), Some(&t1)) = (w.get(r), w.get(r1)) else {
                return;
            };
            let t = [t0, t1];
            r = next_reversed(r1, lg);
            let (ap, bp, tp) = (
                a.as_mut_ptr().cast::<f64>(),
                b.as_mut_ptr().cast::<f64>(),
                t.as_ptr().cast::<f64>(),
            );
            // SAFETY: `t` holds 2 complex values (4 `f64`); the load reads all of them.
            let tv: __m256d = unsafe { _mm256_loadu_pd(tp) };
            // SAFETY: `a` holds 2 complex values; the load reads all of them.
            let av: __m256d = unsafe { _mm256_loadu_pd(ap) };
            // SAFETY: `b` holds 2 complex values; the load reads all of them.
            let bv: __m256d = unsafe { _mm256_loadu_pd(bp) };
            let tv = _mm256_xor_pd(tv, flip);
            // re = br*tr - bi*ti, im = br*ti + bi*tr
            let x = _mm256_mul_pd(_mm256_movedup_pd(bv), tv);
            let y = _mm256_mul_pd(_mm256_permute_pd(bv, 0b1111), _mm256_permute_pd(tv, 0b0101));
            let p = _mm256_addsub_pd(x, y);
            let s = _mm256_add_pd(av, p);
            let df = _mm256_sub_pd(av, p);
            // SAFETY: the store writes the 2 complex values of `a`.
            unsafe { _mm256_storeu_pd(ap, s) };
            // SAFETY: the store writes the 2 complex values of `b`.
            unsafe { _mm256_storeu_pd(bp, df) };
        }
    }
}

#[target_feature(enable = "avx2")]
fn stage_kernel_f32(d: &mut [Complex<f32>], w: &[Complex<f32>], half: usize, inv: bool) {
    let lg = half.trailing_zeros();
    let flip = if inv {
        _mm256_set_ps(-0.0, 0.0, -0.0, 0.0, -0.0, 0.0, -0.0, 0.0)
    } else {
        _mm256_set_ps(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
    };
    for block in d.chunks_exact_mut(2 * half) {
        let (lo, hi) = block.split_at_mut(half);
        let mut r = 0_usize;
        for (a, b) in lo.chunks_exact_mut(4).zip(hi.chunks_exact_mut(4)) {
            let mut t = [Complex::<f32>::ZERO; 4];
            for slot in &mut t {
                let Some(&v) = w.get(r) else {
                    return;
                };
                *slot = v;
                r = next_reversed(r, lg);
            }
            let (ap, bp, tp) = (
                a.as_mut_ptr().cast::<f32>(),
                b.as_mut_ptr().cast::<f32>(),
                t.as_ptr().cast::<f32>(),
            );
            // SAFETY: `t` holds 4 complex values (8 `f32`); the load reads all of them.
            let tv: __m256 = unsafe { _mm256_loadu_ps(tp) };
            // SAFETY: `a` holds 4 complex values; the load reads all of them.
            let av: __m256 = unsafe { _mm256_loadu_ps(ap) };
            // SAFETY: `b` holds 4 complex values; the load reads all of them.
            let bv: __m256 = unsafe { _mm256_loadu_ps(bp) };
            let tv = _mm256_xor_ps(tv, flip);
            let x = _mm256_mul_ps(_mm256_moveldup_ps(bv), tv);
            let y = _mm256_mul_ps(
                _mm256_movehdup_ps(bv),
                _mm256_permute_ps(tv, 0b1011_0001),
            );
            let p = _mm256_addsub_ps(x, y);
            let s = _mm256_add_ps(av, p);
            let df = _mm256_sub_ps(av, p);
            // SAFETY: the store writes the 4 complex values of `a`.
            unsafe { _mm256_storeu_ps(ap, s) };
            // SAFETY: the store writes the 4 complex values of `b`.
            unsafe { _mm256_storeu_ps(bp, df) };
        }
    }
}
