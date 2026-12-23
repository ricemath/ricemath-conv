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
        for j in 0..2 {
            if t >= j && t - j < 3 {
                let i = t - j;
                variance +=
                    (sx[i] * k[j]).powi(2) + (x[i] * sk[0]).powi(2) + (sx[i] * sk[0]).powi(2);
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
        let mut out = [0.0_f64; 2];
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
        let field: Vec<_> = detail
            .field
            .into_iter()
            .take_while(|v| *v != 0)
            .map(|v| v.to_ne_bytes()[0])
            .collect();
        assert_eq!(field, b"std_dev");
    }
}
