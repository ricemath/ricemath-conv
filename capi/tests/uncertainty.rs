//! C uncertainty values, direct variance and error detail contracts.
use ricemath_conv_capi::*;

#[test]
fn convolution_uncertainty_preserves_bits_and_direct_variance() {
    let x = [1.0_f64, -2.0, 3.0];
    let k = [2.0_f64, -0.5];
    let sx = [0.1_f64, 0.2, 0.3];
    let sk = [0.05_f64];
    let mut value = [0.0_f64; 4];
    let mut expected = [0.0_f64; 4];
    let mut std = [0.0_f64; 4];
    let mut work = [0.0_f64; 14];
    let mut written = 0;
    let mut detail = RmConvErrorDetail::default();
    ricemath_conv::convolve(&x, &k, ricemath_conv::Mode::Full, &mut expected).unwrap();
    // SAFETY: all buffers are live, disjoint and sized as stated.
    let code = unsafe {
        rm_conv_convolve_u(
            x.as_ptr(),
            3,
            k.as_ptr(),
            2,
            sx.as_ptr(),
            3,
            sk.as_ptr(),
            1,
            0,
            std.as_mut_ptr(),
            4,
            work.as_mut_ptr(),
            14,
            value.as_mut_ptr(),
            4,
            &raw mut written,
            &raw mut detail,
        )
    };
    assert_eq!(code, 0);
    assert_eq!(written, 4);
    for t in 0..4 {
        assert_eq!(value[t].to_bits(), expected[t].to_bits());
        let mut variance = 0.0;
        for (j, kj) in k.iter().enumerate() {
            if t >= j && t - j < 3 {
                let i = t - j;
                variance += (sx[i] * kj).powi(2) + (x[i] * sk[0]).powi(2) + (sx[i] * sk[0]).powi(2);
            }
        }
        assert!((std[t] * std[t] - variance).abs() < 1e-14);
    }
}

#[test]
fn invalid_uncertainty_names_std_dev_and_preserves_count() {
    for sd in [
        vec![-1.0],
        vec![f64::NAN],
        vec![f64::INFINITY],
        vec![],
        vec![0.1; 3],
    ] {
        let x = [1.0_f64; 2];
        let k = [1.0_f64];
        let sk = [0.0_f64];
        let mut out = [123.0_f64; 2];
        let mut std = [0.0_f64; 2];
        let mut work = [0.0_f64; 8];
        let mut written = usize::MAX;
        let mut detail = RmConvErrorDetail::default();
        // SAFETY: the pointers refer to disjoint, correctly sized live arrays.
        let code = unsafe {
            rm_conv_convolve_u(
                x.as_ptr(),
                2,
                k.as_ptr(),
                1,
                sd.as_ptr(),
                sd.len(),
                sk.as_ptr(),
                1,
                0,
                std.as_mut_ptr(),
                2,
                work.as_mut_ptr(),
                8,
                out.as_mut_ptr(),
                2,
                &raw mut written,
                &raw mut detail,
            )
        };
        assert_eq!(rm_conv_error_kind(code), RM_CONV_INVALID_INPUT);
        assert_eq!(written, usize::MAX);
        assert!(out.iter().all(|v| v.to_bits() == 123.0_f64.to_bits()));
        let field: Vec<_> = detail
            .field
            .into_iter()
            .take_while(|v| *v != 0)
            .map(|v| v.to_ne_bytes()[0])
            .collect();
        assert_eq!(field, b"std_dev");
    }
}

#[test]
fn volume_bindings_preserve_core_bits_in_all_modes() {
    let x = [1.0_f64, -2.0, 3.0, 0.5];
    let k = [0.25_f64, -0.5];
    let shape = [1_usize, 2, 2];
    let k_shape = [1_usize, 1, 2];
    for (code, mode) in [
        (0, ricemath_conv::Mode::Full),
        (1, ricemath_conv::Mode::Same),
        (2, ricemath_conv::Mode::Valid),
    ] {
        let n = ricemath_conv::volume::output_len_3d(shape, k_shape, mode).unwrap();
        let mut expected = vec![0.0_f64; n];
        ricemath_conv::volume::convolve_3d(&x, shape, &k, k_shape, mode, &mut expected).unwrap();
        let mut actual = vec![0.0_f64; n];
        let mut count = usize::MAX;
        // SAFETY: inputs and outputs are disjoint live arrays with the stated sizes.
        let status = unsafe {
            rm_conv_convolve_3d(
                x.as_ptr(),
                x.len(),
                shape.as_ptr(),
                k.as_ptr(),
                k.len(),
                k_shape.as_ptr(),
                code,
                actual.as_mut_ptr(),
                n,
                &raw mut count,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(count, n);
        assert_eq!(
            actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            expected.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
        );
    }
}

#[test]
fn exact_integer_limbs_match_core_without_float_conversion() {
    for n in [2_usize, 33, 40] {
        let x: Vec<_> = (0..n)
            .map(|i| {
                if i % 2 == 0 {
                    i64::MIN / 16
                } else {
                    i64::MAX / 16
                }
            })
            .collect();
        let k = vec![17_i64; n];
        let count = 2 * n - 1;
        let mut expected = vec![0_i128; count];
        let mut core_work = vec![0_u64; ricemath_conv::exact::exact_scratch_len(n, n).unwrap()];
        ricemath_conv::exact::convolve_exact(&x, &k, &mut expected, &mut core_work).unwrap();
        let mut need = 0;
        assert_eq!(
            // SAFETY: the scalar result pointer is valid and exclusive.
            unsafe { rm_conv_exact_scratch_len(n, n, &raw mut need, core::ptr::null_mut()) },
            0
        );
        let mut work = vec![0_u64; need];
        let mut lo = vec![0_u64; count];
        let mut hi = vec![0_i64; count];
        let mut written = 0;
        // SAFETY: arrays are live, disjoint and have the lengths supplied to C.
        let status = unsafe {
            rm_conv_convolve_exact(
                x.as_ptr(),
                n,
                k.as_ptr(),
                n,
                work.as_mut_ptr(),
                need,
                lo.as_mut_ptr(),
                hi.as_mut_ptr(),
                count,
                &raw mut written,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(written, count);
        for ((low, high), want) in lo.iter().zip(&hi).zip(expected) {
            assert_eq!(i128::from(*high) * (1_i128 << 64) + i128::from(*low), want);
        }
    }
}
