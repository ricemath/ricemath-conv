//! NEON kernels (`AArch64`). No fused multiply-add: a separate product and sum per term.

use core::arch::aarch64::{
    vaddq_f32, vaddq_f64, vdupq_n_f32, vdupq_n_f64, vld1q_f32, vld1q_f64, vmulq_f32, vmulq_f64,
    vst1q_f32, vst1q_f64,
};

pub(super) fn block16_f64(sums: &mut [f64; 16], w: &[f64], k: &[f64], rev: bool) -> bool {
    if w.len() < k.len() + 15 {
        return false;
    }
    // SAFETY: NEON is enabled in the build configuration, the only requirement of the kernel.
    unsafe { kernel_f64(sums, w, k, rev) }
}

#[target_feature(enable = "neon")]
fn kernel_f64(sums: &mut [f64; 16], w: &[f64], k: &[f64], rev: bool) -> bool {
    let nk = k.len();
    let z = vdupq_n_f64(0.0);
    let mut s = [z; 8];
    macro_rules! step {
        ($a:expr, $off:expr) => {{
            let Some(c) = w.get($off..$off + 16) else {
                return false;
            };
            let p = c.as_ptr();
            let av = vdupq_n_f64($a);
            for (n, acc) in s.iter_mut().enumerate() {
                // SAFETY: `c` holds 16 samples; this load reads samples `2n` and `2n + 1`.
                let b = unsafe { vld1q_f64(p.wrapping_add(2 * n)) };
                *acc = vaddq_f64(*acc, vmulq_f64(av, b));
            }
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
    for (n, acc) in s.iter().enumerate() {
        // SAFETY: `sums` holds 16 samples; this store writes samples `2n` and `2n + 1`.
        unsafe { vst1q_f64(p.wrapping_add(2 * n), *acc) };
    }
    true
}

pub(super) fn block16_f32(sums: &mut [f32; 16], w: &[f32], k: &[f32], rev: bool) -> bool {
    if w.len() < k.len() + 15 {
        return false;
    }
    // SAFETY: NEON is enabled in the build configuration, the only requirement of the kernel.
    unsafe { kernel_f32(sums, w, k, rev) }
}

#[target_feature(enable = "neon")]
fn kernel_f32(sums: &mut [f32; 16], w: &[f32], k: &[f32], rev: bool) -> bool {
    let nk = k.len();
    let z = vdupq_n_f32(0.0);
    let mut s = [z; 4];
    macro_rules! step {
        ($a:expr, $off:expr) => {{
            let Some(c) = w.get($off..$off + 16) else {
                return false;
            };
            let p = c.as_ptr();
            let av = vdupq_n_f32($a);
            for (n, acc) in s.iter_mut().enumerate() {
                // SAFETY: `c` holds 16 samples; this load reads samples `4n` to `4n + 3`.
                let b = unsafe { vld1q_f32(p.wrapping_add(4 * n)) };
                *acc = vaddq_f32(*acc, vmulq_f32(av, b));
            }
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
    for (n, acc) in s.iter().enumerate() {
        // SAFETY: `sums` holds 16 samples; this store writes samples `4n` to `4n + 3`.
        unsafe { vst1q_f32(p.wrapping_add(4 * n), *acc) };
    }
    true
}

use crate::complex::Complex;
use crate::fft::next_reversed;
use core::arch::aarch64::{
    float32x4_t, float64x2_t, vdupq_laneq_f64, vextq_f64, vld1q_f32, vreinterpretq_f32_u32,
    vreinterpretq_f64_u64, vreinterpretq_u32_f32, vreinterpretq_u64_f64, vrev64q_f32, vsubq_f32,
    vsubq_f64, vtrn1q_f32, vtrn2q_f32, veorq_u32, veorq_u64,
};

/// Runs one FFT stage (blocks of `m` values) with 2 butterflies per step for `f64`.
pub(super) fn stage_f64(d: &mut [Complex<f64>], w: &[Complex<f64>], m: usize, inv: bool) -> bool {
    let half = m / 2;
    if half < 2 || !m.is_power_of_two() || w.len() < half || d.len() % m != 0 {
        return false;
    }
    // SAFETY: NEON is enabled in the build configuration, the only requirement of the kernel.
    unsafe { stage_kernel_f64(d, w, half, inv) };
    true
}

/// As [`stage_f64`], with 2 butterflies per step for `f32` (4 per loop pass).
pub(super) fn stage_f32(d: &mut [Complex<f32>], w: &[Complex<f32>], m: usize, inv: bool) -> bool {
    let half = m / 2;
    if half < 4 || !m.is_power_of_two() || w.len() < half || d.len() % m != 0 {
        return false;
    }
    // SAFETY: NEON is enabled in the build configuration, the only requirement of the kernel.
    unsafe { stage_kernel_f32(d, w, half, inv) };
    true
}

#[target_feature(enable = "neon")]
fn stage_kernel_f64(d: &mut [Complex<f64>], w: &[Complex<f64>], half: usize, inv: bool) {
    let lg = half.trailing_zeros();
    // Sign masks: the product subtracts in lane 0 (flip y0); the inverse conjugates the twiddle.
    let neg_lo: [u64; 2] = [0x8000_0000_0000_0000, 0];
    let neg_hi: [u64; 2] = [0, if inv { 0x8000_0000_0000_0000 } else { 0 }];
    for block in d.chunks_exact_mut(2 * half) {
        let (lo, hi) = block.split_at_mut(half);
        let mut r = 0_usize;
        for (a, b) in lo.iter_mut().zip(hi.iter_mut()) {
            let Some(&t) = w.get(r) else {
                return;
            };
            r = next_reversed(r, lg);
            let (ap, bp, tp) = (
                core::ptr::from_mut(a).cast::<f64>(),
                core::ptr::from_mut(b).cast::<f64>(),
                core::ptr::from_ref(&t).cast::<f64>(),
            );
            // SAFETY: `t` is one complex value (2 `f64`); the load reads both.
            let tv: float64x2_t = unsafe { core::arch::aarch64::vld1q_f64(tp) };
            // SAFETY: `a` is one complex value; the load reads both parts.
            let av: float64x2_t = unsafe { core::arch::aarch64::vld1q_f64(ap) };
            // SAFETY: `b` is one complex value; the load reads both parts.
            let bv: float64x2_t = unsafe { core::arch::aarch64::vld1q_f64(bp) };
            // SAFETY: both arrays hold 2 `u64`; the loads read all of them.
            let (m_lo, m_hi) = unsafe {
                (
                    core::arch::aarch64::vld1q_u64(neg_lo.as_ptr()),
                    core::arch::aarch64::vld1q_u64(neg_hi.as_ptr()),
                )
            };
            let tv = vreinterpretq_f64_u64(veorq_u64(vreinterpretq_u64_f64(tv), m_hi));
            let x = core::arch::aarch64::vmulq_f64(vdupq_laneq_f64::<0>(bv), tv);
            let y = core::arch::aarch64::vmulq_f64(vdupq_laneq_f64::<1>(bv), vextq_f64::<1>(tv, tv));
            let y = vreinterpretq_f64_u64(veorq_u64(vreinterpretq_u64_f64(y), m_lo));
            let p = core::arch::aarch64::vaddq_f64(x, y);
            let s = core::arch::aarch64::vaddq_f64(av, p);
            let df = vsubq_f64(av, p);
            // SAFETY: the store writes the complex value of `a`.
            unsafe { core::arch::aarch64::vst1q_f64(ap, s) };
            // SAFETY: the store writes the complex value of `b`.
            unsafe { core::arch::aarch64::vst1q_f64(bp, df) };
        }
    }
}

#[target_feature(enable = "neon")]
fn stage_kernel_f32(d: &mut [Complex<f32>], w: &[Complex<f32>], half: usize, inv: bool) {
    let lg = half.trailing_zeros();
    let neg_lo: [u32; 4] = [0x8000_0000, 0, 0x8000_0000, 0];
    let ineg = if inv { 0x8000_0000 } else { 0 };
    let neg_hi: [u32; 4] = [0, ineg, 0, ineg];
    for block in d.chunks_exact_mut(2 * half) {
        let (lo, hi) = block.split_at_mut(half);
        let mut r = 0_usize;
        for (a, b) in lo.chunks_exact_mut(2).zip(hi.chunks_exact_mut(2)) {
            let mut t = [Complex::<f32>::ZERO; 2];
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
            // SAFETY: `t` holds 2 complex values (4 `f32`); the load reads all of them.
            let tv: float32x4_t = unsafe { vld1q_f32(tp) };
            // SAFETY: `a` holds 2 complex values; the load reads all of them.
            let av: float32x4_t = unsafe { vld1q_f32(ap) };
            // SAFETY: `b` holds 2 complex values; the load reads all of them.
            let bv: float32x4_t = unsafe { vld1q_f32(bp) };
            // SAFETY: both arrays hold 4 `u32`; the loads read all of them.
            let (m_lo, m_hi) = unsafe {
                (
                    core::arch::aarch64::vld1q_u32(neg_lo.as_ptr()),
                    core::arch::aarch64::vld1q_u32(neg_hi.as_ptr()),
                )
            };
            let tv = vreinterpretq_f32_u32(veorq_u32(vreinterpretq_u32_f32(tv), m_hi));
            let x = core::arch::aarch64::vmulq_f32(vtrn1q_f32(bv, bv), tv);
            let y = core::arch::aarch64::vmulq_f32(vtrn2q_f32(bv, bv), vrev64q_f32(tv));
            let y = vreinterpretq_f32_u32(veorq_u32(vreinterpretq_u32_f32(y), m_lo));
            let p = core::arch::aarch64::vaddq_f32(x, y);
            let s = core::arch::aarch64::vaddq_f32(av, p);
            let df = vsubq_f32(av, p);
            // SAFETY: the store writes the 2 complex values of `a`.
            unsafe { core::arch::aarch64::vst1q_f32(ap, s) };
            // SAFETY: the store writes the 2 complex values of `b`.
            unsafe { core::arch::aarch64::vst1q_f32(bp, df) };
        }
    }
}
