//! Value equality of C symbols to the Rust core for the same input (bit for bit).
#![cfg(test)]
use ricemath_conv::Mode;
use ricemath_conv::smoothing::Edge;
use ricemath_conv_capi::*;

fn d() -> RmConvErrorDetail {
    RmConvErrorDetail::default()
}

// Given length helpers, when C and core run on the same sizes, then the lengths are equal.
#[test]
fn length_helpers_equal_core() {
    let mut det = d();
    let mut o = 0usize;
    for (nx, nh, up, down) in [
        (7usize, 5usize, 3usize, 2usize),
        (100, 9, 1, 4),
        (1, 1, 1, 1),
    ] {
        let want = ricemath_conv::resample::upfirdn_len(nx, nh, up, down).unwrap();
        // SAFETY: out and detail are live and writable.
        let c = unsafe { rm_conv_upfirdn_len(nx, nh, up, down, &raw mut o, &raw mut det) };
        assert_eq!((c, o), (0, want));
        let want = ricemath_conv::resample::resample_poly_len(nx, up, down).unwrap();
        // SAFETY: as above.
        let c = unsafe { rm_conv_resample_poly_len(nx, up, down, &raw mut o, &raw mut det) };
        assert_eq!((c, o), (0, want));
        let want = ricemath_conv::resample::kaiser_filter_len(up, down, nh).unwrap();
        // SAFETY: as above.
        let c = unsafe { rm_conv_kaiser_filter_len(up, down, nh, &raw mut o, &raw mut det) };
        assert_eq!((c, o), (0, want));
        let want = ricemath_conv::smoothing::savgol_coeffs_work_len(nx.max(5) | 1, 2).unwrap();
        // SAFETY: as above.
        let c =
            unsafe { rm_conv_savgol_coeffs_work_len(nx.max(5) | 1, 2, &raw mut o, &raw mut det) };
        assert_eq!((c, o), (0, want));
        let want = ricemath_conv::smoothing::savgol_filter_work_len(nx.max(5) | 1, 2).unwrap();
        // SAFETY: as above.
        let c =
            unsafe { rm_conv_savgol_filter_work_len(nx.max(5) | 1, 2, &raw mut o, &raw mut det) };
        assert_eq!((c, o), (0, want));
        let want = ricemath_conv::peaks::find_peaks_work_len(nx).unwrap();
        // SAFETY: as above.
        let c = unsafe { rm_conv_find_peaks_work_len(nx, &raw mut o, &raw mut det) };
        assert_eq!((c, o), (0, want));
    }
    let want = ricemath_conv::smoothing::gaussian_kernel_len(1.7_f64, 4.0).unwrap();
    // SAFETY: as above.
    let c = unsafe { rm_conv_gaussian_kernel_len(1.7, 4.0, &raw mut o, &raw mut det) };
    assert_eq!((c, o), (0, want));
    let want = ricemath_conv::smoothing::gaussian_kernel_len(1.7_f32, 4.0).unwrap();
    // SAFETY: as above.
    let c = unsafe { rm_conv_gaussian_kernel_len_f32(1.7, 4.0, &raw mut o, &raw mut det) };
    assert_eq!((c, o), (0, want));
}

// Given two 3D shapes, when output_len_3d runs in each mode, then C equals core.
#[test]
fn output_len_3d_equals_core() {
    let (s, k) = ([5usize, 4, 3], [2usize, 3, 3]);
    let mut det = d();
    for (mode, code) in [(Mode::Full, 0), (Mode::Same, 1), (Mode::Valid, 2)] {
        let want = ricemath_conv::volume::output_len_3d(s, k, mode).unwrap();
        let mut o = 0usize;
        // SAFETY: shapes hold three words; out and detail are live.
        let c = unsafe {
            rm_conv_output_len_3d(s.as_ptr(), k.as_ptr(), code, &raw mut o, &raw mut det)
        };
        assert_eq!((c, o), (0, want));
    }
}

// Given a signal and filter, when upfirdn runs through C, then the bits equal core.
#[test]
fn upfirdn_equals_core() {
    let x = [0.3_f64, -1.25, 2.5, 0.75, -0.5, 1.5, 3.0];
    let h = [0.2_f64, 0.6, 0.2];
    let n = ricemath_conv::resample::upfirdn_len(7, 3, 3, 2).unwrap();
    let mut want = vec![0.0_f64; n];
    ricemath_conv::resample::upfirdn(&x, &h, 3, 2, &mut want).unwrap();
    let (mut got, mut w, mut det) = (vec![0.0_f64; n], 0usize, d());
    // SAFETY: buffers are live, disjoint and sized as stated.
    let c = unsafe {
        rm_conv_upfirdn(
            x.as_ptr(),
            7,
            h.as_ptr(),
            3,
            3,
            2,
            got.as_mut_ptr(),
            n,
            &raw mut w,
            &raw mut det,
        )
    };
    assert_eq!((c, w), (0, n));
    assert!(
        want.iter()
            .zip(&got)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    let x32 = [0.3_f32, -1.25, 2.5, 0.75, -0.5, 1.5, 3.0];
    let h32 = [0.2_f32, 0.6, 0.2];
    let mut want32 = vec![0.0_f32; n];
    ricemath_conv::resample::upfirdn(&x32, &h32, 3, 2, &mut want32).unwrap();
    let mut got32 = vec![0.0_f32; n];
    // SAFETY: as above.
    let c = unsafe {
        rm_conv_upfirdn_f32(
            x32.as_ptr(),
            7,
            h32.as_ptr(),
            3,
            3,
            2,
            got32.as_mut_ptr(),
            n,
            &raw mut w,
            &raw mut det,
        )
    };
    assert_eq!((c, w), (0, n));
    assert!(
        want32
            .iter()
            .zip(&got32)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
}

// Given kaiser parameters, when kaiser_lowpass runs, then the filter equals core.
#[test]
fn kaiser_lowpass_equals_core() {
    let n = ricemath_conv::resample::kaiser_filter_len(3, 2, 5).unwrap();
    let mut want = vec![0.0_f64; n];
    ricemath_conv::resample::kaiser_lowpass(3, 2, 5, 6.5_f64, &mut want).unwrap();
    let (mut got, mut w, mut det) = (vec![0.0_f64; n], 0usize, d());
    // SAFETY: buffers are live and sized as stated.
    let c = unsafe {
        rm_conv_kaiser_lowpass(3, 2, 5, 6.5, got.as_mut_ptr(), n, &raw mut w, &raw mut det)
    };
    assert_eq!((c, w), (0, n));
    assert!(
        want.iter()
            .zip(&got)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
}

// Given a window, when savgol_coeffs runs, then the coefficients equal core.
#[test]
fn savgol_coeffs_equals_core() {
    let (win, deg, der) = (9usize, 3usize, 1usize);
    let wl = ricemath_conv::smoothing::savgol_coeffs_work_len(win, deg).unwrap();
    let mut want = vec![0.0_f64; win];
    let mut work = vec![0.0_f64; wl];
    ricemath_conv::smoothing::savgol_coeffs(win, deg, der, 0.5_f64, &mut want, &mut work).unwrap();
    let (mut got, mut w, mut det) = (vec![0.0_f64; win], 0usize, d());
    let mut work2 = vec![0.0_f64; wl];
    // SAFETY: buffers are live, disjoint and sized as stated.
    let c = unsafe {
        rm_conv_savgol_coeffs(
            win,
            deg,
            der,
            0.5,
            got.as_mut_ptr(),
            win,
            work2.as_mut_ptr(),
            wl,
            &raw mut w,
            &raw mut det,
        )
    };
    assert_eq!((c, w), (0, win));
    assert!(
        want.iter()
            .zip(&got)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
}

// Given sigma and order, when gaussian_kernel and gaussian_filter_1d run, then C equals core.
#[test]
fn gaussian_kernel_and_filter_equal_core() {
    let nk = ricemath_conv::smoothing::gaussian_kernel_len(1.3_f64, 3.0).unwrap();
    let mut want = vec![0.0_f64; nk];
    ricemath_conv::smoothing::gaussian_kernel(1.3_f64, 1, 3.0, &mut want).unwrap();
    let (mut got, mut w, mut det) = (vec![0.0_f64; nk], 0usize, d());
    // SAFETY: buffers are live and sized as stated.
    let c = unsafe {
        rm_conv_gaussian_kernel(1.3, 1, 3.0, got.as_mut_ptr(), nk, &raw mut w, &raw mut det)
    };
    assert_eq!((c, w), (0, nk));
    assert!(
        want.iter()
            .zip(&got)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );

    let x = [1.0_f64, 4.0, -2.0, 0.5, 3.0, 2.5, -1.0, 0.0];
    for (edge, code) in [
        (Edge::Reflect, 0),
        (Edge::Nearest, 1),
        (Edge::Constant, 2),
        (Edge::Periodic, 3),
    ] {
        let (mut k1, mut o1) = (vec![0.0_f64; nk], vec![0.0_f64; 8]);
        let n = ricemath_conv::smoothing::gaussian_filter_1d(
            &x, 1.3, 0, 3.0, edge, 0.25, &mut k1, &mut o1,
        )
        .unwrap();
        let (mut k2, mut o2) = (vec![0.0_f64; nk], vec![0.0_f64; 8]);
        // SAFETY: buffers are live, disjoint and sized as stated.
        let c = unsafe {
            rm_conv_gaussian_filter_1d(
                x.as_ptr(),
                8,
                1.3,
                0,
                3.0,
                code,
                0.25,
                k2.as_mut_ptr(),
                nk,
                o2.as_mut_ptr(),
                8,
                &raw mut w,
                &raw mut det,
            )
        };
        assert_eq!((c, w), (0, n));
        assert!(o1.iter().zip(&o2).all(|(a, b)| a.to_bits() == b.to_bits()));
    }
}

// Given a noisy curve, when noise_std runs, then C equals core.
#[test]
fn noise_std_equals_core() {
    let y = [0.1_f64, -0.2, 0.15, 0.05, -0.1, 0.22, -0.18, 0.0, 0.07];
    let want = ricemath_conv::peaks::noise_std(&y).unwrap();
    let (mut v, mut det) = (0.0_f64, d());
    // SAFETY: input, value and detail are live.
    let c = unsafe { rm_conv_noise_std(y.as_ptr(), y.len(), &raw mut v, &raw mut det) };
    assert_eq!(c, 0);
    assert_eq!(v.to_bits(), want.to_bits());
}
