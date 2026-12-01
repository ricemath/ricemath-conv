//! Fixture replay and dispatch properties of automatic convolution and correlation.
mod common;

use ricemath_conv::auto::{convolve_auto, correlate_auto};
use ricemath_conv::direct::{convolve, correlate};
use ricemath_conv::fftconv::{fftconvolve, fftcorrelate};
use ricemath_conv::method::choose_method;
use ricemath_conv::mode::fft_scratch_len;
use ricemath_conv::overlap_add::{oaconvolve, oacorrelate};
use ricemath_conv::{Complex, Error, Float, Method, Mode, Sample};

struct Conv;
impl common::Run for Conv {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        let mut scratch =
            vec![Complex::ZERO; fft_scratch_len(c.x.len().max(1), c.k.len().max(1)).unwrap()];
        convolve_auto(&c.x, &c.k, c.mode, &mut out, &mut scratch).map(|n| {
            out.truncate(n);
            out
        })
    }
}

struct Corr;
impl common::Run for Corr {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        let mut scratch =
            vec![Complex::ZERO; fft_scratch_len(c.x.len().max(1), c.k.len().max(1)).unwrap()];
        correlate_auto(&c.x, &c.k, c.mode, &mut out, &mut scratch).map(|n| {
            out.truncate(n);
            out
        })
    }
}

#[test]
fn convolve_auto_replays_its_rows() {
    assert_eq!(
        common::replay::<f64, _>("convolve_auto", &Conv).counts(),
        (81, 5, 76)
    );
    assert_eq!(
        common::replay::<f32, _>("convolve_auto", &Conv).counts(),
        (81, 5, 76)
    );
}

#[test]
fn correlate_auto_replays_its_rows() {
    assert_eq!(
        common::replay::<f64, _>("correlate_auto", &Corr).counts(),
        (77, 5, 72)
    );
    assert_eq!(
        common::replay::<f32, _>("correlate_auto", &Corr).counts(),
        (77, 5, 72)
    );
}

fn equal_bits<S: Sample>(a: &[S], b: &[S]) {
    assert_eq!(a.len(), b.len());
    for (a, b) in a.iter().zip(b) {
        let a = a.to_complex();
        let b = b.to_complex();
        assert_eq!(a.re.to_f64().to_bits(), b.re.to_f64().to_bits());
        assert_eq!(a.im.to_f64().to_bits(), b.im.to_f64().to_bits());
    }
}

fn check_dispatch<S: Sample>(x: &[S], k: &[S], expected: Method) {
    let finite = x.iter().chain(k).all(|s| s.is_finite());
    assert_eq!(
        choose_method(x.len(), k.len(), S::IS_COMPLEX, finite),
        Ok(expected)
    );
    for mode in [Mode::Full, Mode::Same, Mode::Valid] {
        for correlation in [false, true] {
            let sentinel = S::from_complex(Complex::new(
                S::Real::from_f64(7.0),
                S::Real::from_f64(-2.0),
            ));
            let mut a = vec![sentinel; x.len() + k.len() + 2];
            let mut b = a.clone();
            let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len(), k.len()).unwrap()];
            let n = if correlation {
                correlate_auto(x, k, mode, &mut a, &mut scratch)
            } else {
                convolve_auto(x, k, mode, &mut a, &mut scratch)
            }
            .unwrap();
            let result = match (expected, correlation) {
                (Method::Direct, false) => convolve(x, k, mode, &mut b),
                (Method::Direct, true) => correlate(x, k, mode, &mut b),
                (Method::Fft, false) => fftconvolve(x, k, mode, &mut b, &mut scratch),
                (Method::Fft, true) => fftcorrelate(x, k, mode, &mut b, &mut scratch),
                (Method::OverlapAdd, false) => oaconvolve(x, k, mode, &mut b, &mut scratch),
                (Method::OverlapAdd, true) => oacorrelate(x, k, mode, &mut b, &mut scratch),
            };
            assert_eq!(result, Ok(n));
            equal_bits(&a, &b);
            equal_bits(&a[n..], &vec![sentinel; a.len() - n]);
        }
    }
}

fn dispatch_types<T: Float + Sample>()
where
    Complex<T>: Sample,
{
    for (nx, nk, method) in [
        (9, 3, Method::Direct),
        (1024, 256, Method::Fft),
        (1500, 100, Method::OverlapAdd),
    ] {
        let x: Vec<T> = (0..nx)
            .map(|i| T::from_f64(libm::sin(f64::from(i) * 0.37)))
            .collect();
        let k: Vec<T> = (0..nk)
            .map(|i| T::from_f64(libm::cos(f64::from(i) * 0.21)))
            .collect();
        check_dispatch(&x, &k, method);
        let x: Vec<_> = x
            .iter()
            .map(|&v| Complex::new(v, T::from_f64(0.5)))
            .collect();
        let k: Vec<_> = k
            .iter()
            .map(|&v| Complex::new(v, T::from_f64(-0.25)))
            .collect();
        check_dispatch(&x, &k, method);
    }
}

#[test]
fn equals_chosen_method_bit_for_bit() {
    dispatch_types::<f64>();
    dispatch_types::<f32>();
}

#[test]
fn nonfinite_inputs_use_direct_and_stay_local() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for in_kernel in [false, true] {
            let mut x = vec![1.0; 1024];
            let mut k = vec![0.5; 256];
            if in_kernel {
                k[128] = value;
            } else {
                x[512] = value;
            }
            check_dispatch(&x, &k, Method::Direct);
            let mut out = vec![0.0; 1279];
            let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len(), k.len()).unwrap()];
            convolve_auto(&x, &k, Mode::Full, &mut out, &mut scratch).unwrap();
            assert!(f64::is_finite(out[0]));
            assert!(out.iter().any(|v| !f64::is_finite(*v)));
        }
    }
}

#[test]
fn input_checks_precede_dispatch_and_leave_output_unchanged() {
    for correlation in [false, true] {
        let function = if correlation {
            correlate_auto::<f64>
        } else {
            convolve_auto::<f64>
        };
        for (x, k, mode, out_len, expected) in [
            (&[][..], &[][..], Mode::Full, 0, "x"),
            (&[1.0][..], &[][..], Mode::Full, 0, "k"),
            (&[1.0][..], &[1.0, 2.0][..], Mode::Valid, 0, "k"),
            (&[1.0][..], &[1.0][..], Mode::Full, 0, "out"),
            (&[1.0][..], &[1.0][..], Mode::Full, 1, "scratch"),
            (&[f64::NAN][..], &[1.0][..], Mode::Full, 1, "scratch"),
        ] {
            let mut out = vec![7.0; out_len];
            let result = function(x, k, mode, &mut out, &mut []);
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
            equal_bits(&out, &vec![7.0; out_len]);
        }
        let required = fft_scratch_len(1, 1).unwrap();
        let mut out = [7.0];
        let mut scratch = vec![Complex::ZERO; required];
        assert!(matches!(
            function(
                &[2.0],
                &[3.0],
                Mode::Full,
                &mut out,
                &mut scratch[..required - 1]
            ),
            Err(Error::InvalidInput {
                name: "scratch",
                ..
            })
        ));
        assert_eq!(
            function(&[2.0], &[3.0], Mode::Full, &mut out, &mut scratch),
            Ok(1)
        );
    }
}
