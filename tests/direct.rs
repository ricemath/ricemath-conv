//! Replay of the fixture rows of `convolve` and `correlate` (routes O and X), and the route P
//! properties of the direct sums.

mod common;

use ricemath_conv::direct::{convolve, correlate};
use ricemath_conv::{Complex, Error, Mode, Sample};

struct Conv;
impl common::Run for Conv {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        convolve(&c.x, &c.k, c.mode, &mut out).map(|n| {
            out.truncate(n);
            out
        })
    }
}

struct Corr;
impl common::Run for Corr {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        correlate(&c.x, &c.k, c.mode, &mut out).map(|n| {
            out.truncate(n);
            out
        })
    }
}

#[test]
fn convolve_replays_its_rows() {
    assert_eq!(
        common::replay::<f64, _>("convolve", &Conv).counts(),
        (82, 5, 77)
    );
    assert_eq!(
        common::replay::<f32, _>("convolve", &Conv).counts(),
        (82, 5, 77)
    );
}

#[test]
fn correlate_replays_its_rows() {
    assert_eq!(
        common::replay::<f64, _>("correlate", &Corr).counts(),
        (78, 5, 73)
    );
    assert_eq!(
        common::replay::<f32, _>("correlate", &Corr).counts(),
        (78, 5, 73)
    );
}

fn full<S: Sample>(x: &[S], k: &[S]) -> Vec<S> {
    let mut out = vec![S::ZERO; x.len() + k.len() - 1];
    convolve(x, k, Mode::Full, &mut out).unwrap();
    out
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|a| a.to_bits()).collect()
}

const X: [f64; 7] = [0.5, -1.25, 2.0, 0.75, -3.5, 1.0, 0.25];
const K: [f64; 3] = [1.5, -0.5, 0.125];

#[test]
fn delta_kernel_is_the_identity_and_shift() {
    assert_eq!(bits(&full(&X, &[1.0])), bits(&X));
    let shifted = full(&X, &[0.0, 0.0, 1.0]);
    assert_eq!(bits(&shifted[2..]), bits(&X));
    assert_eq!(bits(&shifted[..2]), bits(&[0.0, 0.0]));
}

#[test]
fn convolution_commutes_and_is_linear() {
    // Dyadic test numbers: every sum is exact, so the results are equal bit for bit.
    assert_eq!(bits(&full(&X, &K)), bits(&full(&K, &X)));
    let x2: Vec<f64> = X.iter().map(|v| 2.0 * v + 0.5).collect();
    let sum: Vec<f64> = X.iter().zip(&x2).map(|(a, b)| a + b).collect();
    let lhs = full(&sum, &K);
    let rhs: Vec<f64> = full(&X, &K)
        .iter()
        .zip(full(&x2, &K))
        .map(|(a, b)| a + b)
        .collect();
    assert_eq!(bits(&lhs), bits(&rhs));
}

#[test]
fn sum_of_outputs_is_the_product_of_sums() {
    let y = full(&X, &K);
    let total: f64 = y.iter().sum();
    let expect = X.iter().sum::<f64>() * K.iter().sum::<f64>();
    assert!((total - expect).abs() <= 1e-15 * 64.0);
}

#[test]
fn correlate_is_convolve_with_the_reversed_conjugate_kernel() {
    let x: Vec<Complex<f64>> = X.iter().map(|&a| Complex::new(a, 0.5 - a)).collect();
    let k: Vec<Complex<f64>> = K.iter().map(|&a| Complex::new(a, a * 0.25)).collect();
    let kr: Vec<Complex<f64>> = k.iter().rev().map(|z| z.conj()).collect();
    for mode in [Mode::Full, Mode::Same, Mode::Valid] {
        let mut a = vec![Complex::ZERO; 9];
        let mut b = vec![Complex::ZERO; 9];
        let n = correlate(&x, &k, mode, &mut a).unwrap();
        assert_eq!(convolve(&x, &kr, mode, &mut b), Ok(n));
        assert_eq!(a, b);
    }
}

#[test]
fn nan_stays_local() {
    let mut x = X;
    x[3] = f64::NAN;
    let y = full(&x, &K);
    for (i, v) in y.iter().enumerate() {
        assert_eq!(v.is_nan(), (3..6).contains(&i), "output {i}");
    }
}

#[test]
fn input_rules_in_order() {
    let mut out = [0.0_f64; 9];
    let name = |r: Result<usize, Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(name(convolve(&[], &[], Mode::Full, &mut out)), "x");
    assert_eq!(name(convolve(&X, &[], Mode::Full, &mut out)), "k");
    assert_eq!(name(correlate(&K, &X, Mode::Valid, &mut out)), "k");
    assert_eq!(name(convolve(&X, &K, Mode::Full, &mut out[..8])), "out");
    assert_eq!(convolve(&X, &K, Mode::Full, &mut out), Ok(9));
    assert_eq!(convolve(&K, &X, Mode::Same, &mut out), Ok(3));
}
