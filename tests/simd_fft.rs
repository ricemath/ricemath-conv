//! Timing of the FFT convolution (100,000 by 256 samples). Run by hand, with and without the
//! feature `simd`; the bit equality of the FFT is tested in `src/fft.rs` (`simd_*_bits_equal_*`).

use ricemath_conv::complex::Complex;
use ricemath_conv::fftconvolve;
use ricemath_conv::mode::Mode;
use ricemath_conv::mode::fft_scratch_len;
use std::time::Instant;

#[test]
#[ignore = "timing benchmark, run by hand"]
fn benchmark_fftconvolve_100000_by_256() {
    let x: Vec<f64> = (0..100_000)
        .map(|i| f64::from(i % 97) / 97.0 - 0.5)
        .collect();
    let k: Vec<f64> = (0..256).map(|i| f64::from(i % 13) / 13.0 - 0.5).collect();
    let len = fft_scratch_len(x.len(), k.len()).unwrap();
    let mut scratch = vec![Complex::<f64>::ZERO; len];
    let mut out = vec![0.0; x.len() + k.len() - 1];
    let mut best = f64::MAX;
    for round in 0..25 {
        let t0 = Instant::now();
        fftconvolve(&x, &k, Mode::Full, &mut out, &mut scratch).unwrap();
        let e = t0.elapsed().as_secs_f64();
        if round > 4 {
            best = best.min(e);
        }
    }
    println!("fftconvolve 100000 x 256: best {:.1} us", best * 1e6);
}
