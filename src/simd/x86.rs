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
