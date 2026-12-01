//! Circular replay checks (routes O and X) and direct-sum properties (route P).
mod common;

use ricemath_conv::circular::{circular_convolve, circular_correlate};
use ricemath_conv::direct::convolve;
use ricemath_conv::{Complex, Error, Mode, Sample};

struct Conv;
impl common::Run for Conv {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        circular_convolve(&c.x, &c.k, &mut out).map(|n| {
            out.truncate(n);
            out
        })
    }
}

struct Corr;
impl common::Run for Corr {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        circular_correlate(&c.x, &c.k, &mut out).map(|n| {
            out.truncate(n);
            out
        })
    }
}

#[test]
fn convolve_replays_its_rows() {
    assert_eq!(
        common::replay::<f64, _>("circular_convolve", &Conv).counts(),
        (19, 4, 12)
    );
    assert_eq!(
        common::replay::<f32, _>("circular_convolve", &Conv).counts(),
        (19, 4, 13)
    );
}

#[test]
fn correlate_replays_its_rows() {
    assert_eq!(
        common::replay::<f64, _>("circular_correlate", &Corr).counts(),
        (19, 4, 12)
    );
    assert_eq!(
        common::replay::<f32, _>("circular_correlate", &Corr).counts(),
        (19, 4, 13)
    );
}

const X: [f64; 8] = [0.25, -1.5, 2.0, 0.75, -3.0, 1.25, 0.5, 4.0];
const K: [f64; 3] = [1.5, -0.25, 0.125];

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|a| a.to_bits()).collect()
}

#[test]
fn delta_kernel_is_the_identity_and_shift() {
    for correlate in [false, true] {
        let f = if correlate {
            circular_correlate
        } else {
            circular_convolve
        };
        let mut out = [0.0_f64; 8];
        assert_eq!(f(&X, &[1.0], &mut out), Ok(8));
        assert_eq!(bits(&out), bits(&X));
        assert_eq!(f(&X, &[0.0, 1.0], &mut out), Ok(8));
        let mut shifted = X;
        if correlate {
            shifted.rotate_left(1);
        } else {
            shifted.rotate_right(1);
        }
        assert_eq!(bits(&out), bits(&shifted));
    }
}

#[test]
fn equal_length_convolution_commutes() {
    // Dyadic test numbers keep all products and sums exact.
    let k = [1.0, 0.5, -0.25, 2.0, 0.125, -1.0, 0.75, 1.5];
    let mut a = [0.0; 8];
    let mut b = [0.0; 8];
    assert_eq!(circular_convolve(&X, &k, &mut a), Ok(8));
    assert_eq!(circular_convolve(&k, &X, &mut b), Ok(8));
    assert_eq!(bits(&a), bits(&b));
}

#[test]
fn linear_output_folded_modulo_n_equals_circular() {
    let signals = [X, [0.1, -0.7, 1.2, 3.4, -2.1, 0.9, 1.1, -0.3]];
    for x in signals {
        let mut linear = [0.0; 10];
        let mut folded = [0.0; 8];
        let mut circular = [0.0; 8];
        assert_eq!(convolve(&x, &K, Mode::Full, &mut linear), Ok(10));
        for (t, value) in linear.iter().enumerate() {
            folded[t % 8] += value;
        }
        assert_eq!(circular_convolve(&x, &K, &mut circular), Ok(8));
        for (a, b) in circular.iter().zip(folded) {
            assert!((a - b).abs() <= 1e-12);
        }
    }
}

#[test]
fn sum_of_outputs_is_the_product_of_sums() {
    for f in [circular_convolve, circular_correlate] {
        let mut out = [0.0_f64; 8];
        assert_eq!(f(&X, &K, &mut out), Ok(8));
        let expected = X.iter().sum::<f64>() * K.iter().sum::<f64>();
        assert!((out.iter().sum::<f64>() - expected).abs() <= 1e-12);
    }
}

#[test]
fn correlation_uses_the_circular_conjugate_kernel() {
    let x: Vec<_> = X.iter().map(|&a| Complex::new(a, 0.5 - a)).collect();
    let k = [
        Complex::new(0.5, 0.25),
        Complex::new(-1.0, 0.5),
        Complex::new(0.25, -0.5),
    ];
    let mut reversed = [Complex::ZERO; 8];
    reversed[0] = k[0].conj();
    for j in 1..k.len() {
        reversed[8 - j] = k[j].conj();
    }
    let mut a = [Complex::ZERO; 8];
    let mut b = [Complex::ZERO; 8];
    assert_eq!(circular_correlate(&x, &k, &mut a), Ok(8));
    assert_eq!(circular_convolve(&x, &reversed, &mut b), Ok(8));
    for (p, q) in a.iter().zip(b) {
        assert_eq!(p.re.to_bits(), q.re.to_bits());
        assert_eq!(p.im.to_bits(), q.im.to_bits());
    }
}

#[test]
fn nan_stays_local_across_the_wrap() {
    for index in 0..X.len() {
        let mut x = X;
        x[index] = f64::NAN;
        for correlate in [false, true] {
            let f = if correlate {
                circular_correlate
            } else {
                circular_convolve
            };
            let mut out = [0.0_f64; 8];
            assert_eq!(f(&x, &K, &mut out), Ok(8));
            assert_eq!(out.iter().filter(|v| v.is_nan()).count(), K.len());
            for (t, value) in out.iter().enumerate() {
                let uses = (0..K.len()).any(|j| {
                    if correlate {
                        (t + j) % 8 == index
                    } else {
                        (t + 8 - j) % 8 == index
                    }
                });
                assert_eq!(value.is_nan(), uses, "output {t}, input {index}");
            }
        }
    }
}

#[test]
fn input_rules_in_order_leave_output_untouched() {
    let name = |r: Result<usize, Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    for f in [circular_convolve, circular_correlate] {
        let mut out = [7.0; 9];
        assert_eq!(name(f(&[], &[], &mut out[..0])), "x");
        assert_eq!(name(f(&X, &[], &mut out[..0])), "k");
        assert_eq!(name(f(&K, &X, &mut out[..0])), "k");
        assert_eq!(name(f(&X, &K, &mut out[..7])), "out");
        assert_eq!(bits(&out), bits(&[7.0; 9]));
        assert_eq!(f(&X, &K, &mut out), Ok(8));
        assert_eq!(out[8].to_bits(), 7.0_f64.to_bits());
        let mut single = [0.0_f64];
        assert_eq!(f(&[2.0], &[0.5], &mut single), Ok(1));
        assert_eq!(single[0].to_bits(), 1.0_f64.to_bits());
    }
}
