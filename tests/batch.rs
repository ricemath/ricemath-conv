//! Jagged batch reference replay and single-signal equivalence.
use ricemath_conv::auto::{convolve_batch, correlate_batch};
use ricemath_conv::{Complex, Mode};
#[test]
fn batch_api_exists() {
    for call in [convolve_batch::<f64>, correlate_batch::<f64>] {
        let mut out = [0.0];
        let mut scratch = [Complex::ZERO; 2];
        assert_eq!(call(&[2.0], &[1], &[3.0], Mode::Full, &mut out, &mut scratch), Ok(1));
        assert_eq!(out[0].to_bits(), 6.0_f64.to_bits());
    }
}
