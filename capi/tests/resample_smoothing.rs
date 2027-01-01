//! C exports of resampling and smoothing: the results equal the Rust core bit for bit.
// Keep number-form checks in this target, which all release jobs execute.
#[path = "resample_smoothing/number_forms.rs"]
mod number_forms;

use ricemath_conv::smoothing::{Edge, SavgolSpec};
use ricemath_conv_capi::*;

#[test]
fn resample_poly_matches_core_in_both_widths() {
    let x = [1.0_f64, -2.0, 3.0, 0.5, 4.0, -1.0];
    let h = [0.25_f64, 0.5, 1.0, 0.5, 0.25];
    let mut want = [0.0_f64; 9];
    let n = ricemath_conv::resample::resample_poly(&x, 3, 2, &h, &mut want).unwrap();
    let mut got = [0.0_f64; 9];
    let mut written = 0;
    let mut detail = RmConvErrorDetail::default();
    // SAFETY: all buffers are live, disjoint and sized as stated.
    let code = unsafe {
        rm_conv_resample_poly(
            x.as_ptr(),
            6,
            3,
            2,
            h.as_ptr(),
            5,
            got.as_mut_ptr(),
            9,
            &raw mut written,
            &raw mut detail,
        )
    };
    assert_eq!((code, written), (0, n));
    for (a, b) in got.iter().zip(&want) {
        assert_eq!(a.to_bits(), b.to_bits());
    }
    let x32 = [1.0_f32, -2.0, 3.0, 0.5, 4.0, -1.0];
    let h32 = [0.25_f32, 0.5, 1.0, 0.5, 0.25];
    let mut want32 = [0.0_f32; 9];
    ricemath_conv::resample::resample_poly(&x32, 3, 2, &h32, &mut want32).unwrap();
    let mut got32 = [0.0_f32; 9];
    // SAFETY: all buffers are live, disjoint and sized as stated.
    let code = unsafe {
        rm_conv_resample_poly_f32(
            x32.as_ptr(),
            6,
            3,
            2,
            h32.as_ptr(),
            5,
            got32.as_mut_ptr(),
            9,
            &raw mut written,
            &raw mut detail,
        )
    };
    assert_eq!(code, 0);
    assert_eq!(got32.map(f32::to_bits), want32.map(f32::to_bits));
}

#[test]
fn resample_poly_rejects_zero_up_and_names_it() {
    let x = [1.0_f64, 2.0];
    let h = [1.0_f64];
    let mut out = [0.0_f64; 4];
    let mut written = 7;
    let mut detail = RmConvErrorDetail::default();
    // SAFETY: all buffers are live, disjoint and sized as stated.
    let code = unsafe {
        rm_conv_resample_poly(
            x.as_ptr(),
            2,
            0,
            1,
            h.as_ptr(),
            1,
            out.as_mut_ptr(),
            4,
            &raw mut written,
            &raw mut detail,
        )
    };
    assert_eq!(rm_conv_error_kind(code), RM_CONV_INVALID_INPUT);
    assert_eq!(written, 7);
}

#[test]
fn savgol_filter_matches_core_and_bad_edge_is_invalid() {
    let x = [1.0_f64, 4.0, 9.0, 16.0, 25.0, 36.0, 49.0, 64.0];
    let spec = SavgolSpec {
        window: 5,
        degree: 2,
        deriv: 0,
        delta: 1.0,
    };
    let mut work = [0.0_f64; 64];
    let mut want = [0.0_f64; 8];
    ricemath_conv::smoothing::savgol_filter(&x, &spec, Edge::Reflect, 0.0, &mut want, &mut work)
        .unwrap();
    let mut got = [0.0_f64; 8];
    let mut written = 0;
    let mut detail = RmConvErrorDetail::default();
    // SAFETY: all buffers are live, disjoint and sized as stated.
    let code = unsafe {
        rm_conv_savgol_filter(
            x.as_ptr(),
            8,
            5,
            2,
            0,
            1.0,
            0,
            0.0,
            got.as_mut_ptr(),
            8,
            work.as_mut_ptr(),
            64,
            &raw mut written,
            &raw mut detail,
        )
    };
    assert_eq!((code, written), (0, 8));
    assert_eq!(got.map(f64::to_bits), want.map(f64::to_bits));
    // SAFETY: as above.
    let code = unsafe {
        rm_conv_savgol_filter(
            x.as_ptr(),
            8,
            5,
            2,
            0,
            1.0,
            9,
            0.0,
            got.as_mut_ptr(),
            8,
            work.as_mut_ptr(),
            64,
            &raw mut written,
            &raw mut detail,
        )
    };
    assert_eq!(rm_conv_error_kind(code), RM_CONV_INVALID_INPUT);
}

#[test]
fn gaussian_filter_2d_matches_core() {
    let x: Vec<f64> = (0..12).map(|i| f64::from(i * i % 7)).collect();
    let spec = ricemath_conv::smoothing::GaussianSpec {
        sigma: [1.0, 0.7],
        order: [0, 0],
        truncate: 3.0,
    };
    let mut kernel = [0.0_f64; 32];
    let mut work = [0.0_f64; 12];
    let mut want = [0.0_f64; 12];
    ricemath_conv::smoothing::gaussian_filter_2d(
        &x,
        [3, 4],
        &spec,
        Edge::Nearest,
        0.0,
        &mut kernel,
        &mut work,
        &mut want,
    )
    .unwrap();
    let shape = [3_usize, 4];
    let sigma = [1.0_f64, 0.7];
    let order = [0_usize, 0];
    let mut got = [0.0_f64; 12];
    let mut written = 0;
    let mut detail = RmConvErrorDetail::default();
    // SAFETY: all buffers are live, disjoint and sized as stated.
    let code = unsafe {
        rm_conv_gaussian_filter_2d(
            x.as_ptr(),
            12,
            shape.as_ptr(),
            sigma.as_ptr(),
            order.as_ptr(),
            3.0,
            1,
            0.0,
            kernel.as_mut_ptr(),
            32,
            work.as_mut_ptr(),
            12,
            got.as_mut_ptr(),
            12,
            &raw mut written,
            &raw mut detail,
        )
    };
    assert_eq!((code, written), (0, 12));
    assert_eq!(got.map(f64::to_bits), want.map(f64::to_bits));
}
