//! Replay of the fixture rows of `fftconvolve` and `fftcorrelate` (routes O and X), and the
//! route P properties of the FFT method.

mod common;

use ricemath_conv::direct::convolve;
use ricemath_conv::fftconv::{fftconvolve, fftcorrelate};
use ricemath_conv::mode::fft_scratch_len;
use ricemath_conv::{Complex, Error, Mode, Sample};

fn scratch<S: Sample>(c: &common::Case<S>) -> Vec<Complex<S::Real>> {
    let n = fft_scratch_len(c.x.len().max(1), c.k.len().max(1)).unwrap();
    vec![Complex::ZERO; n]
}

struct Conv;
impl common::Run for Conv {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        fftconvolve(&c.x, &c.k, c.mode, &mut out, &mut scratch(c)).map(|n| {
            out.truncate(n);
            out
        })
    }
}

struct Corr;
impl common::Run for Corr {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        fftcorrelate(&c.x, &c.k, c.mode, &mut out, &mut scratch(c)).map(|n| {
            out.truncate(n);
            out
        })
    }
}

#[test]
fn fftconvolve_replays_its_rows() {
    assert_eq!(
        common::replay::<f64, _>("fftconvolve", &Conv).counts(),
        (81, 5, 76)
    );
    assert_eq!(
        common::replay::<f32, _>("fftconvolve", &Conv).counts(),
        (81, 5, 76)
    );
}

#[test]
fn fftcorrelate_replays_its_rows() {
    assert_eq!(
        common::replay::<f64, _>("fftcorrelate", &Corr).counts(),
        (75, 5, 70)
    );
    assert_eq!(
        common::replay::<f32, _>("fftcorrelate", &Corr).counts(),
        (75, 5, 70)
    );
}

/// Test numbers: a smooth signal and kernel of lengths 2^k - 1, 2^k and 2^k + 1.
fn signal(n: usize, a: f64) -> Vec<f64> {
    (0..n)
        .map(|i| libm::sin(a * f64::from(u32::try_from(i).unwrap())) + 0.25)
        .collect()
}

#[test]
fn equals_the_direct_method_within_the_norm_bound() {
    for (nx, nk) in [(31, 7), (32, 8), (33, 9), (63, 64), (64, 1), (65, 17)] {
        let x = signal(nx, 0.37);
        let k = signal(nk, 1.1);
        for mode in [Mode::Full, Mode::Same] {
            let mut a = vec![0.0; nx + nk];
            let mut b = vec![0.0; nx + nk];
            let n = convolve(&x, &k, mode, &mut a).unwrap();
            let mut s = vec![Complex::ZERO; fft_scratch_len(nx, nk).unwrap()];
            assert_eq!(fftconvolve(&x, &k, mode, &mut b, &mut s), Ok(n));
            let e: f64 = a.iter().zip(&b).map(|(p, q)| (p - q) * (p - q)).sum();
            let nx2: f64 = x.iter().map(|v| v * v).sum();
            let nk2: f64 = k.iter().map(|v| v * v).sum();
            let lg = f64::from(n.next_power_of_two().trailing_zeros().max(1));
            assert!(
                e.sqrt() <= 8.0 * f64::EPSILON * lg * (nx2 * nk2).sqrt(),
                "{nx} {nk}"
            );
        }
    }
}

#[test]
fn nan_spreads_to_every_output() {
    let mut x = signal(9, 0.5);
    x[4] = f64::INFINITY;
    let mut out = [0.0; 11];
    let mut s = vec![Complex::ZERO; fft_scratch_len(9, 3).unwrap()];
    assert_eq!(
        fftconvolve(&x, &[1.0, 0.0, 1.0], Mode::Full, &mut out, &mut s),
        Ok(11)
    );
    assert!(out.iter().all(|v| v.is_nan()));
}

#[test]
fn scratch_rule() {
    let x = signal(9, 0.5);
    let mut out = [0.0_f64; 11];
    let mut s = vec![Complex::ZERO; fft_scratch_len(9, 3).unwrap() - 1];
    assert!(matches!(
        fftconvolve(&x, &[1.0, 2.0, 3.0], Mode::Full, &mut out, &mut s),
        Err(Error::InvalidInput {
            name: "scratch",
            ..
        })
    ));
}
