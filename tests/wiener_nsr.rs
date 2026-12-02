//! Spectrum deconvolution and GCV: independent oracle replay and algebraic properties.
use ricemath_conv::wiener::{tikhonov_gcv, wiener_deconvolve, wiener_deconvolve_nsr};
use ricemath_conv::{Complex, Float, Sample};

#[test]
fn flat_spectrum_and_gcv_properties() {
    let y = [1.0_f64, -2.0, 0.5, 3.0];
    let mut scratch = [Complex::ZERO; 10];
    let mut a = [0.0; 5];
    let mut b = [0.0; 5];
    wiener_deconvolve(&y, &[1.0, 0.25], 8.0, &mut a, &mut scratch).unwrap();
    wiener_deconvolve_nsr(&y, &[1.0, 0.25], &[0.125; 4], &mut b, &mut scratch).unwrap();
    assert_eq!(a.map(f64::to_bits), b.map(f64::to_bits));
    let g = tikhonov_gcv(&y, &[1.0], 0.25, &mut scratch).unwrap();
    assert!((g - 3.5625).abs() <= 16.0 * f64::EPSILON * 3.5625);
    let doubled = y.map(|v| 2.0 * v);
    let scaled = tikhonov_gcv(&doubled, &[1.0], 0.25, &mut scratch).unwrap();
    assert_eq!(scaled.to_bits(), (4.0 * g).to_bits());
}
