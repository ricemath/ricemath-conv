//! Wiener fixture replay (routes O and X) and signal recovery properties (route P).
mod common;

use ricemath_conv::mode::wiener_scratch_len;
use ricemath_conv::wiener::wiener_deconvolve;
use ricemath_conv::{Complex, Error, Sample};

struct Runner;
impl common::Run for Runner {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let n = wiener_scratch_len(c.x.len()).or_else(|_| wiener_scratch_len(1))?;
        let mut scratch = vec![Complex::ZERO; n];
        let mut out = vec![S::ZERO; c.out];
        wiener_deconvolve(&c.x, &c.k, c.snr(), &mut out, &mut scratch).map(|n| {
            out.truncate(n);
            out
        })
    }
}

#[test]
fn wiener_deconvolve_replays_its_rows() {
    assert_eq!(
        common::replay::<f64, _>("wiener_deconvolve", &Runner).counts(),
        (18, 9, 9)
    );
    assert_eq!(
        common::replay::<f32, _>("wiener_deconvolve", &Runner).counts(),
        (18, 9, 9)
    );
}

/// Test numbers; the observation uses independent, direct circular sums.
fn observation() -> (Vec<f64>, Vec<f64>, [f64; 3]) {
    let x: Vec<_> = (0..64)
        .map(|i| libm::sin(0.31 * f64::from(i)) + 0.25 * libm::cos(1.7 * f64::from(i)))
        .collect();
    let k = [1.0, 0.5, 0.25];
    let y = (0..x.len())
        .map(|i| {
            k.iter()
                .enumerate()
                .map(|(j, v)| v * x[(i + x.len() - j) % x.len()])
                .sum()
        })
        .collect();
    (x, y, k)
}

fn distance_squared(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(p, q)| (p - q) * (p - q)).sum()
}

#[test]
fn recovers_a_known_signal() {
    let (x, y, k) = observation();
    let mut out = vec![0.0; x.len()];
    let mut scratch = vec![Complex::ZERO; wiener_scratch_len(y.len()).unwrap()];
    assert_eq!(
        wiener_deconvolve(&y, &k, 1e12, &mut out, &mut scratch),
        Ok(x.len())
    );
    let norm_squared: f64 = x.iter().map(|v| v * v).sum();
    assert!(distance_squared(&out, &x).sqrt() <= 1e-6 * norm_squared.sqrt());
}

#[test]
fn larger_snr_does_not_increase_recovery_error() {
    let (x, y, k) = observation();
    let mut out = vec![0.0; x.len()];
    let mut scratch = vec![Complex::ZERO; wiener_scratch_len(y.len()).unwrap()];
    let mut previous = f64::INFINITY;
    for snr in [1.0, 10.0, 100.0, 1e4] {
        wiener_deconvolve(&y, &k, snr, &mut out, &mut scratch).unwrap();
        let error = distance_squared(&out, &x);
        assert!(error <= previous, "snr {snr}: {error} > {previous}");
        previous = error;
    }
}

#[test]
fn zero_kernel_gives_zero_and_preserves_output_tail() {
    let (_, y, _) = observation();
    let mut out = vec![7.0_f64; y.len() + 1];
    let mut scratch = vec![Complex::ZERO; wiener_scratch_len(y.len()).unwrap()];
    assert_eq!(
        wiener_deconvolve(&y, &[0.0; 3], 100.0, &mut out, &mut scratch),
        Ok(y.len())
    );
    assert!(out[..y.len()].iter().all(|v| v.abs() <= 0.0));
    assert_eq!(out[y.len()].to_bits(), 7.0_f64.to_bits());
}

#[test]
fn input_rules_are_checked_in_order_before_writing() {
    type Rule<'a> = (&'a [f64], &'a [f64], f64, usize, usize, &'a str);
    let valid = [1.0_f64; 4];
    let cases: &[Rule<'_>] = &[
        (&[], &[], 0.0, 0, 0, "y"),
        (&valid[..3], &[], 0.0, 0, 0, "y"),
        (&valid, &[], 0.0, 0, 0, "k"),
        (&valid[..1], &valid, 0.0, 0, 0, "k"),
        (&valid, &valid, 0.0, 0, 0, "snr"),
        (&valid, &valid, -1.0, 0, 0, "snr"),
        (&valid, &valid, f64::NAN, 0, 0, "snr"),
        (&valid, &valid, f64::INFINITY, 0, 0, "snr"),
        (&valid, &valid, f64::NEG_INFINITY, 0, 0, "snr"),
        (&valid, &valid, 1.0, 3, 0, "out"),
        (&valid, &valid, 1.0, 4, 9, "scratch"),
    ];
    for &(y, k, snr, out_len, scratch_len, expected) in cases {
        let mut out = vec![7.0_f64; out_len];
        let sentinel = Complex::new(9.0_f64, -2.0);
        let mut scratch = vec![sentinel; scratch_len];
        let result = wiener_deconvolve(y, k, snr, &mut out, &mut scratch);
        assert!(
            matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected),
            "expected {expected}, got {result:?}"
        );
        assert!(out.iter().all(|v| v.to_bits() == 7.0_f64.to_bits()));
        assert!(scratch.iter().all(|v| *v == sentinel));
    }
}
