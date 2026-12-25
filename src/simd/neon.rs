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
