//! Exact boundary cases supporting the equivalence analysis of six surviving mutants.
use ricemath_conv::auto::{convolve_axis, correlate_axis};
use ricemath_conv::mode::oa_scratch_len;
use ricemath_conv::overlap_add::{oaconvolve, oacorrelate};
use ricemath_conv::wiener::tikhonov_gcv;
use ricemath_conv::{Complex, Error, Mode};

#[test]
fn zero_axis_dimensions_reject_nonempty_input_before_writes() {
    // Given a nonempty signal, a zero dimension also makes the product inconsistent.
    for shape in [[0, 1], [1, 0], [0, 0], [0, usize::MAX], [usize::MAX, 0]] {
        for axis in [0, 1] {
            for run in [convolve_axis::<f64>, correlate_axis::<f64>] {
                let mut out = [7.0_f64];
                let mut scratch = [Complex::new(3.0, 4.0); 2];
                let mut lane = [5.0_f64; 2];
                // When either operation validates shape, then it reports shape first.
                assert!(matches!(
                    run(
                        &[1.0],
                        shape,
                        axis,
                        &[1.0],
                        Mode::Full,
                        &mut out,
                        &mut scratch,
                        &mut lane
                    ),
                    Err(Error::InvalidInput { name: "shape", .. })
                ));
                assert_eq!(out.map(f64::to_bits), [7.0_f64.to_bits()]);
                assert_eq!(scratch, [Complex::new(3.0, 4.0); 2]);
                assert_eq!(lane.map(f64::to_bits), [5.0_f64.to_bits(); 2]);
            }
        }
    }
}

#[test]
fn overlap_add_full_and_partial_blocks_preserve_the_output_tail() {
    // Given k = [1, 1], N = 16 and P = 15 for these signal lengths.
    // Convolving ones gives endpoints 1 and interior values 2, exactly in mathematics.
    for nx in [15, 16, 29, 30, 31] {
        let x = vec![1.0_f64; nx];
        for mode in [Mode::Full, Mode::Same, Mode::Valid] {
            let (start, n) = match mode {
                Mode::Full => (0, nx + 1),
                Mode::Same => (0, nx),
                Mode::Valid => (1, nx - 1),
                _ => unreachable!(),
            };
            for run in [oaconvolve::<f64>, oacorrelate::<f64>] {
                let mut out = vec![7.0_f64; n + 2];
                let mut scratch = vec![Complex::ZERO; oa_scratch_len(nx, 2).unwrap()];
                // When blocks are added, then the mode window and only it is written.
                assert_eq!(run(&x, &[1.0, 1.0], mode, &mut out, &mut scratch), Ok(n));
                for (i, &v) in out[..n].iter().enumerate() {
                    let expected = if i + start == 0 || i + start == nx {
                        1.0
                    } else {
                        2.0
                    };
                    assert!((v - expected).abs() <= 8.0 * f64::EPSILON);
                }
                assert_eq!(
                    out[n..].iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                    [7.0_f64.to_bits(); 2]
                );
            }
        }
    }
}

#[test]
fn gcv_identity_smoother_has_the_exact_mean_square_score() {
    // Given C = I and lambda = 1, A = I/2, so the GCV score is ||y||^2/n.
    // These signals all have mean square 1, independent of transform length.
    for n in [1, 2, 4, 8, 16] {
        let y = vec![1.0_f64; n];
        let mut scratch = vec![Complex::ZERO; 2 * n + n / 2];
        // When scoring, then the analytically known score is exactly 1.
        let score = tikhonov_gcv(&y, &[1.0], 1.0, &mut scratch).unwrap();
        assert_eq!(score.to_bits(), 1.0_f64.to_bits());
    }
}
