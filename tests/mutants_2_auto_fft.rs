//! Boundary regressions for the automatic and FFT convolution mutation audit.
use ricemath_conv::auto::{convolve_axis, correlate_axis};
use ricemath_conv::fftconv::{fftconvolve, fftcorrelate};
use ricemath_conv::{Complex, Mode};

#[test]
fn valid_axis_accepts_a_kernel_exactly_as_long_as_the_axis() {
    // Given two length-two lanes and an equal-length kernel, when valid mode
    // runs on either axis, then each lane produces its one exact inner sum.
    for axis in [0, 1] {
        let x = if axis == 0 {
            [1.0_f64, 3.0, 2.0, 4.0]
        } else {
            [1.0_f64, 2.0, 3.0, 4.0]
        };
        for correlation in [false, true] {
            let mut out = [99.0_f64; 3];
            let mut scratch = [Complex::ZERO; 10];
            let mut lane = [0.0; 3];
            let run = if correlation {
                correlate_axis
            } else {
                convolve_axis
            };
            assert_eq!(
                run(
                    &x,
                    [2, 2],
                    axis,
                    &[1.0, 2.0],
                    Mode::Valid,
                    &mut out,
                    &mut scratch,
                    &mut lane,
                ),
                Ok(2)
            );
            // Convolution reverses the kernel; correlation keeps its order.
            let expected = if correlation {
                [5.0_f64, 11.0, 99.0]
            } else {
                [4.0_f64, 10.0, 99.0]
            };
            assert_eq!(out.map(f64::to_bits), expected.map(f64::to_bits));
        }
    }
}

#[test]
fn singleton_fft_poisoning_checks_each_input_independently() {
    // Given exactly one non-finite input, when either FFT operation runs at
    // length one, then the output is NaN even without any FFT butterflies.
    for bad in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        for (x, k) in [([bad], [1.0]), ([1.0], [bad])] {
            for run in [fftconvolve, fftcorrelate] {
                let mut out = [99.0_f64; 2];
                let mut scratch = [Complex::ZERO; 2];
                assert_eq!(run(&x, &k, Mode::Full, &mut out, &mut scratch), Ok(1));
                assert!(out[0].is_nan());
                assert_eq!(out[1].to_bits(), 99.0_f64.to_bits());
            }
        }
    }
}
