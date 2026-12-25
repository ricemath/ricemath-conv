//! Vector kernels for the blocks of 16 outputs of the direct sums (feature `simd`).
//!
//! Each kernel computes 16 sums `acc + a * b` with one IEEE product and one IEEE sum per term,
//! in the order of the scalar loop and with no fused multiply-add, so every finite result has
//! the same bits as the code without the feature. A kernel returns `false` when it does not
//! run (no vector unit, or a window that is too short); the caller then uses the scalar loop.

use crate::complex::Complex;

#[cfg(target_arch = "x86_64")]
#[expect(
    unsafe_code,
    reason = "AVX2 intrinsics from core::arch need unsafe calls"
)]
mod x86;

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[expect(
    unsafe_code,
    reason = "NEON intrinsics from core::arch need unsafe calls"
)]
mod neon;

/// Computes the 16 sums of a block for `f64`. `w` is the signal window of `k.len() + 15`
/// samples; `rev` selects the correlation order (kernel from the last sample to the first).
pub(crate) fn block16_f64(sums: &mut [f64; 16], w: &[f64], k: &[f64], rev: bool) -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        x86::block16_f64(sums, w, k, rev)
    }
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    {
        neon::block16_f64(sums, w, k, rev)
    }
    #[cfg(not(any(
        target_arch = "x86_64",
        all(target_arch = "aarch64", target_feature = "neon")
    )))]
    {
        let _ = (sums, w, k, rev);
        false
    }
}

/// As [`block16_f64`], for `f32`.
pub(crate) fn block16_f32(sums: &mut [f32; 16], w: &[f32], k: &[f32], rev: bool) -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        x86::block16_f32(sums, w, k, rev)
    }
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    {
        neon::block16_f32(sums, w, k, rev)
    }
    #[cfg(not(any(
        target_arch = "x86_64",
        all(target_arch = "aarch64", target_feature = "neon")
    )))]
    {
        let _ = (sums, w, k, rev);
        false
    }
}

/// Runs one FFT stage (blocks of `m` values) for `f64`. Returns false when the kernel does not
/// run (no vector unit, or a block that is too short); the caller then uses the scalar loop.
pub(crate) fn stage_f64(
    d: &mut [Complex<f64>],
    w: &[Complex<f64>],
    m: usize,
    inv: bool,
) -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        x86::stage_f64(d, w, m, inv)
    }
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    {
        neon::stage_f64(d, w, m, inv)
    }
    #[cfg(not(any(
        target_arch = "x86_64",
        all(target_arch = "aarch64", target_feature = "neon")
    )))]
    {
        let _ = (d, w, m, inv);
        false
    }
}

/// As [`stage_f64`], for `f32`.
pub(crate) fn stage_f32(
    d: &mut [Complex<f32>],
    w: &[Complex<f32>],
    m: usize,
    inv: bool,
) -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        x86::stage_f32(d, w, m, inv)
    }
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    {
        neon::stage_f32(d, w, m, inv)
    }
    #[cfg(not(any(
        target_arch = "x86_64",
        all(target_arch = "aarch64", target_feature = "neon")
    )))]
    {
        let _ = (d, w, m, inv);
        false
    }
}
