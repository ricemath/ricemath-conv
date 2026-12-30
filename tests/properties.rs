//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_conv::baseline::baseline_polynomial;
use ricemath_conv::circular::circular_convolve;
use ricemath_conv::exact::{convolve_exact, exact_scratch_len};
use ricemath_conv::peaks::{noise_std, peak_area};
use ricemath_conv::resample::upfirdn;
use ricemath_conv::smoothing::{gaussian_kernel, gaussian_kernel_len, savgol_coeffs};
use ricemath_conv::uncertainty::{StdDevs, convolve_u, u_work_len};
use ricemath_conv::volume::convolve_3d;
use ricemath_conv::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// `got` and `want` agree to `tolerance` times `scale`.
fn near(what: &str, got: &[f64], want: &[f64], scale: f64, tolerance: f64) {
    assert_eq!(got.len(), want.len(), "{what}: length");
    for (g, w) in got.iter().zip(want) {
        assert!(
            (g - w).abs() <= tolerance * scale,
            "{what}: {g:e}, not {w:e}"
        );
    }
}

const LIMIT: (f64, f64) = (-4.0, 4.0);

#[test]
fn convolution_commutes_and_the_fast_methods_agree_with_the_direct_sum() {
    law(13, [LIMIT; 7], |[a, b, c, d, e, f, g]| {
        let (x, k) = ([a, b, c, d, e], [f, g, a]);
        let scale = 5.0 * 4.0 * 4.0 * 3.0;
        let (mut p, mut q) = ([0.0; 7], [0.0; 7]);
        convolve(&x, &k, Mode::Full, &mut p).unwrap();
        convolve(&k, &x, Mode::Full, &mut q).unwrap();
        near("commutes", &p, &q, scale, 1e-13);
        let mut scratch = [Complex::ZERO; 64];
        for method in [fftconvolve, oaconvolve, convolve_auto] {
            let mut r = [0.0; 7];
            method(&x, &k, Mode::Full, &mut r, &mut scratch).unwrap();
            near("fast method", &r, &p, scale, 1e-13);
        }
    });
}

#[test]
fn the_output_lengths_follow_the_modes() {
    for nx in 1..=60 {
        for nk in 1..=60 {
            assert_eq!(output_len(nx, nk, Mode::Full), Ok(nx + nk - 1));
            assert_eq!(output_len(nx, nk, Mode::Same), Ok(nx));
            if nx >= nk {
                assert_eq!(output_len(nx, nk, Mode::Valid), Ok(nx - nk + 1));
            }
        }
    }
}

#[test]
fn a_unit_impulse_is_the_identity_of_circular_convolution() {
    law(19, [LIMIT; 5], |x| {
        let mut out = [0.0; 5];
        circular_convolve(&x, &[1.0, 0.0, 0.0, 0.0, 0.0], &mut out).unwrap();
        assert_eq!(out, x);
    });
}

#[test]
fn whole_number_convolution_is_exact() {
    let mut random = Random(23);
    for _ in 0..CASES {
        let w: [i64; 6] = core::array::from_fn(|_| {
            random.0 ^= random.0 << 13;
            random.0 ^= random.0 >> 7;
            random.0 ^= random.0 << 17;
            i64::from(u32::try_from(random.0 >> 32).unwrap() % 2_000_001) - 1_000_000
        });
        let (x, k) = ([w[0], w[1], w[2], w[3]], [w[4], w[5]]);
        let mut want = [0_i128; 5];
        for (i, a) in x.iter().enumerate() {
            for (j, b) in k.iter().enumerate() {
                want[i + j] += i128::from(*a) * i128::from(*b);
            }
        }
        let mut out = [0_i128; 5];
        let mut scratch = vec![0_u64; exact_scratch_len(4, 2).unwrap()];
        convolve_exact(&x, &k, &mut out, &mut scratch).unwrap();
        assert_eq!(out, want);
    }
}

#[test]
fn the_result_with_uncertainty_has_the_bits_of_the_plain_result() {
    law(29, [LIMIT; 4], |[a, b, c, d]| {
        let (x, k) = ([a, b, c], [d, a]);
        let mut plain = [0.0; 4];
        convolve(&x, &k, Mode::Full, &mut plain).unwrap();
        let (mut out, mut std, mut work) = (
            [0.0; 4],
            [0.0; 4],
            vec![0.0; u_work_len(3, 2, Mode::Full).unwrap()],
        );
        let sd = StdDevs {
            std_dev: &[0.1],
            std_dev_k: &[0.2],
        };
        convolve_u(&x, &k, sd, Mode::Full, &mut out, &mut std, &mut work).unwrap();
        assert_eq!(out, plain);
    });
}

#[test]
fn a_volume_with_one_axis_is_a_convolution() {
    law(31, [LIMIT; 4], |[a, b, c, d]| {
        let (x, k) = ([a, b, c], [d, a]);
        let mut plain = [0.0; 4];
        convolve(&x, &k, Mode::Full, &mut plain).unwrap();
        let mut out = [0.0; 4];
        convolve_3d(&x, [3, 1, 1], &k, [2, 1, 1], Mode::Full, &mut out).unwrap();
        near("volume", &out, &plain, 48.0, 1e-13);
    });
}

#[test]
fn a_polynomial_baseline_removes_a_polynomial() {
    law(37, [(-2.0, 2.0), (-2.0, 2.0), (-2.0, 2.0)], |[p, q, r]| {
        let x = [0.0, 0.5, 1.1, 1.6, 2.2, 2.9, 3.4];
        let y = x.map(|v| p + q * v + r * v * v);
        let (mut b, mut c) = ([0.0; 7], [0.0; 7]);
        baseline_polynomial(&x, &y, 2, 0, &mut b, &mut c).unwrap();
        near("corrected", &c, &[0.0; 7], 1.0, 1e-9);
    });
}

#[test]
fn the_area_of_a_constant_curve_is_height_times_width() {
    law(41, [(0.1, 5.0), (0.2, 1.0)], |[height, hi]| {
        let x = [0.0, 0.5, 1.1, 1.6, 2.2, 2.9];
        let y = [height; 6];
        let area = peak_area(&x, &y, 0.0, 2.2).unwrap();
        let _ = hi;
        close("area", area, height * 2.2, 1e-12);
    });
}

#[test]
fn noise_scales_with_the_signal() {
    law(
        43,
        [(0.5, 8.0), (-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0)],
        |[s, a, b, c]| {
            let y = [a, b, c, a + b, b - c, c * a];
            let scaled = y.map(|v| v * s);
            close(
                "noise",
                noise_std(&scaled).unwrap(),
                s * noise_std(&y).unwrap(),
                1e-9,
            );
        },
    );
}

#[test]
fn resampling_with_a_unit_filter_changes_nothing() {
    law(47, [LIMIT; 4], |x| {
        let mut out = [0.0; 4];
        upfirdn(&x, &[1.0], 1, 1, &mut out).unwrap();
        assert_eq!(out, x);
    });
}

#[test]
fn smoothing_coefficients_and_kernels_sum_to_one() {
    law(53, [(0.5, 3.0)], |[sigma]| {
        let mut k = [0.0; 64];
        let n = gaussian_kernel_len(sigma, 4.0).unwrap();
        gaussian_kernel(sigma, 0, 4.0, &mut k).unwrap();
        close("kernel", k.iter().take(n).sum::<f64>(), 1.0, 1e-12);
    });
    let (mut c, mut w) = ([0.0; 7], [0.0; 400]);
    savgol_coeffs(7, 2, 0, 1.0, &mut c, &mut w).unwrap();
    close("savgol", c.iter().sum::<f64>(), 1.0, 1e-12);
}

#[test]
fn the_deconvolution_with_a_unit_impulse_scales_by_snr_over_snr_plus_one() {
    law(59, [LIMIT; 4], |[a, b, c, d]| {
        let y = [a, b, c, d];
        let (mut out, mut scratch) = ([0.0; 4], [Complex::ZERO; 64]);
        wiener_deconvolve(&y, &[1.0, 0.0, 0.0, 0.0], 50.0, &mut out, &mut scratch).unwrap();
        near("wiener", &out, &y.map(|v| v * 50.0 / 51.0), 4.0, 1e-12);
    });
}
