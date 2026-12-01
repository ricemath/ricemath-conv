//! Fixture replay (routes O and X) and overlap-add properties (route P).
mod common;

use ricemath_conv::mode::{fft_scratch_len, oa_block_len, oa_scratch_len, output_len};
use ricemath_conv::overlap_add::{oaconvolve, oacorrelate};
use ricemath_conv::{Complex, Error, Float, Mode, Sample};

fn scratch<S: Sample>(c: &common::Case<S>) -> Vec<Complex<S::Real>> {
    vec![Complex::ZERO; oa_scratch_len(c.x.len().max(1), c.k.len().max(1)).unwrap()]
}

struct Conv;
impl common::Run for Conv {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        oaconvolve(&c.x, &c.k, c.mode, &mut out, &mut scratch(c)).map(|n| {
            out.truncate(n);
            out
        })
    }
}

struct Corr;
impl common::Run for Corr {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        oacorrelate(&c.x, &c.k, c.mode, &mut out, &mut scratch(c)).map(|n| {
            out.truncate(n);
            out
        })
    }
}

#[test]
fn oaconvolve_replays_its_rows() {
    assert_eq!(
        common::replay::<f64, _>("oaconvolve", &Conv).counts(),
        (77, 5, 72)
    );
    assert_eq!(
        common::replay::<f32, _>("oaconvolve", &Conv).counts(),
        (77, 5, 72)
    );
}

#[test]
fn oacorrelate_replays_its_rows() {
    assert_eq!(
        common::replay::<f64, _>("oacorrelate", &Corr).counts(),
        (75, 5, 70)
    );
    assert_eq!(
        common::replay::<f32, _>("oacorrelate", &Corr).counts(),
        (75, 5, 70)
    );
}

fn signal<S: Sample>(n: usize, a: f64) -> Vec<S> {
    (0..n)
        .map(|i| {
            let v = libm::sin(a * f64::from(u32::try_from(i).unwrap()));
            S::from_complex(Complex::new(
                S::Real::from_f64(v + 0.25),
                S::Real::from_f64(v * 0.5),
            ))
        })
        .collect()
}

fn norm<S: Sample>(x: &[S]) -> f64 {
    x.iter()
        .map(|v| v.modulus().to_f64().powi(2))
        .sum::<f64>()
        .sqrt()
}

fn method_equality<S: Sample>() {
    let k = signal::<S>(9, 1.1);
    // Given one to five blocks, including exact boundaries and a short last block.
    for nx in [
        10, 119, 120, 121, 239, 240, 241, 359, 360, 361, 400, 480, 481,
    ] {
        let x = signal::<S>(nx, 0.37);
        let block = oa_block_len(nx, k.len()).unwrap();
        for mode in [Mode::Full, Mode::Same, Mode::Valid] {
            let n = output_len(nx, k.len(), mode).unwrap();
            let sentinel = S::from_complex(Complex::new(S::Real::from_f64(7.0), S::Real::ZERO));
            let mut oa = vec![sentinel; n + 1];
            let mut other = vec![S::ZERO; n];
            let mut scratch = vec![Complex::ZERO; oa_scratch_len(nx, k.len()).unwrap()];
            // When convolving, then only the mode window is written.
            assert_eq!(oaconvolve(&x, &k, mode, &mut oa, &mut scratch), Ok(n));
            assert_eq!(oa[n], sentinel);
            let bound = 8.0
                * S::Real::EPSILON.to_f64()
                * f64::from(block.trailing_zeros().max(1))
                * norm(&x)
                * norm(&k);
            let mut fs = vec![Complex::ZERO; fft_scratch_len(nx, k.len()).unwrap()];
            ricemath_conv::fftconv::fftconvolve(&x, &k, mode, &mut other, &mut fs).unwrap();
            let diff: Vec<S> = oa.iter().zip(&other).map(|(a, b)| *a - *b).collect();
            assert!(norm(&diff) <= bound, "FFT: nx={nx}, mode={mode:?}");
            ricemath_conv::direct::convolve(&x, &k, mode, &mut other).unwrap();
            let diff: Vec<S> = oa.iter().zip(&other).map(|(a, b)| *a - *b).collect();
            assert!(norm(&diff) <= bound, "direct: nx={nx}, mode={mode:?}");
        }
    }
}

#[test]
fn equals_fft_and_direct_for_one_to_five_blocks() {
    method_equality::<f64>();
    method_equality::<f32>();
    method_equality::<Complex<f64>>();
    method_equality::<Complex<f32>>();
}

#[test]
fn correlation_is_reversed_conjugate_convolution_bit_for_bit() {
    let x = signal::<Complex<f64>>(241, 0.37);
    let k = signal::<Complex<f64>>(9, 1.1);
    let kr: Vec<_> = k.iter().rev().map(|z| z.conj()).collect();
    for mode in [Mode::Full, Mode::Same, Mode::Valid] {
        let n = output_len(x.len(), k.len(), mode).unwrap();
        let mut a = vec![Complex::ZERO; n];
        let mut b = vec![Complex::ZERO; n];
        let mut s = vec![Complex::ZERO; oa_scratch_len(x.len(), k.len()).unwrap()];
        assert_eq!(oacorrelate(&x, &k, mode, &mut a, &mut s), Ok(n));
        assert_eq!(oaconvolve(&x, &kr, mode, &mut b, &mut s), Ok(n));
        for (a, b) in a.iter().zip(b) {
            assert_eq!(
                (a.re.to_bits(), a.im.to_bits()),
                (b.re.to_bits(), b.im.to_bits())
            );
        }
    }
}

#[test]
fn nonfinite_inputs_make_every_output_nan_and_scratch_is_checked_first() {
    for correlate in [false, true] {
        for kernel in [false, true] {
            for mode in [Mode::Full, Mode::Same, Mode::Valid] {
                let mut x = signal::<f64>(241, 0.5);
                let mut k = signal::<f64>(9, 1.1);
                if kernel {
                    k[4] = f64::INFINITY;
                } else {
                    x[120] = f64::INFINITY;
                }
                let n = output_len(x.len(), k.len(), mode).unwrap();
                let mut out = vec![7.0_f64; n + 1];
                let mut s = vec![Complex::ZERO; oa_scratch_len(x.len(), k.len()).unwrap()];
                let run = if correlate { oacorrelate } else { oaconvolve };
                // Given insufficient scratch, validation precedes the non-finite shortcut.
                let short = s.len() - 1;
                assert!(matches!(
                    run(&x, &k, mode, &mut out, &mut s[..short]),
                    Err(Error::InvalidInput {
                        name: "scratch",
                        ..
                    })
                ));
                // When either input contains infinity, then every mode output is NaN.
                assert_eq!(run(&x, &k, mode, &mut out, &mut s), Ok(n));
                assert!(out[..n].iter().all(|v| v.is_nan()));
                assert_eq!(out[n].to_bits(), 7.0_f64.to_bits());
            }
        }
    }
}
