//! Tests that pin behaviour of `fftconv` and `overlap_add` at their edges.

use ricemath_conv::Complex;
use ricemath_conv::fftconv::fftconvolve;
use ricemath_conv::mode::{Mode, fft_scratch_len, oa_scratch_len};
use ricemath_conv::overlap_add::oaconvolve;

fn direct(x: &[f64], k: &[f64]) -> Vec<f64> {
    let mut y = vec![0.0; x.len() + k.len() - 1];
    for (i, a) in x.iter().enumerate() {
        for (j, b) in k.iter().enumerate() {
            y[i + j] += a * b;
        }
    }
    y
}

#[test]
fn overlap_add_keeps_the_tail_of_every_block() {
    for nk in [2_usize, 3, 5] {
        let x: Vec<f64> = (0..100).map(|i| f64::from(i % 7) + 1.0).collect();
        let k: Vec<f64> = (0..nk).map(|i| f64::from(i as u32) + 1.0).collect();
        let want = direct(&x, &k);
        let mut out = vec![0.0; want.len()];
        let mut scratch = vec![Complex::ZERO; oa_scratch_len(x.len(), k.len()).unwrap()];
        let n = oaconvolve(&x, &k, Mode::Full, &mut out, &mut scratch).unwrap();
        assert_eq!(n, want.len());
        for (y, e) in out.iter().zip(&want) {
            assert!((y - e).abs() < 1e-9, "nk {nk}: {y} vs {e}");
        }
    }
}

#[test]
fn one_non_finite_input_makes_every_output_nan() {
    let cases: [(&[f64], &[f64]); 4] = [
        (&[f64::NAN, 1.0, 2.0], &[1.0, 2.0]),
        (&[1.0, 2.0, 3.0], &[f64::INFINITY, 1.0]),
        (&[1.0, f64::INFINITY, 3.0], &[0.0, 1.0]),
        (&[1.0, 2.0, 3.0], &[0.0, f64::NEG_INFINITY]),
    ];
    for (x, k) in cases {
        let mut out = [0.0; 4];
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len(), k.len()).unwrap()];
        fftconvolve(x, k, Mode::Full, &mut out, &mut scratch).unwrap();
        assert!(out.iter().all(|v| v.is_nan()));
        let mut scratch = vec![Complex::ZERO; oa_scratch_len(x.len(), k.len()).unwrap()];
        oaconvolve(x, k, Mode::Full, &mut out, &mut scratch).unwrap();
        assert!(out.iter().all(|v| v.is_nan()));
    }
}
