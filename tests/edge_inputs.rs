//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

// not here: error_kind: C-header helper that gives a code of the error, no number to test
// not here: error_kind_name: C-header helper that gives a text
// not here: version: C-header helper that gives a text

use core::cell::RefCell;
use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_conv::auto::{convolve_axis, correlate_axis};
use ricemath_conv::baseline::{
    baseline_asls, baseline_asls_work_len, baseline_blank, baseline_polynomial, baseline_two_ranges,
};
use ricemath_conv::circular::{circular_convolve_2d, circular_correlate_2d};
use ricemath_conv::exact::exact_scratch_len;
use ricemath_conv::lcurve::tikhonov_lcurve;
use ricemath_conv::peaks::{
    Peak, PeakLimits, find_peaks, find_peaks_work_len, noise_std, peak_area, peak_area_baseline,
    peak_resolution, peak_snr,
};
use ricemath_conv::resample::{
    kaiser_filter_len, kaiser_lowpass, resample_fourier, resample_poly, resample_poly_kaiser,
    resample_poly_len, upfirdn, upfirdn_len,
};
use ricemath_conv::smoothing::{
    Edge, GaussianSpec, SavgolSpec, gaussian_filter_1d, gaussian_filter_2d, gaussian_filter_3d,
    gaussian_kernel, gaussian_kernel_len, savgol_coeffs, savgol_coeffs_work_len, savgol_filter,
    savgol_filter_work_len,
};
use ricemath_conv::stream::{DirectFir, direct_fir};
use ricemath_conv::uncertainty::u_work_len;
use ricemath_conv::volume::{circular_convolve_3d, convolve_3d, output_len_3d, u3_work_len};
use ricemath_conv::wiener::{richardson_lucy, tikhonov_gcv, wiener_deconvolve_nsr};
use ricemath_conv::*;
use std::collections::BTreeMap;
use std::panic::catch_unwind;

thread_local! {
    /// The first fault of each function in this test.
    static FAULTS: RefCell<BTreeMap<String, String>> = const { RefCell::new(BTreeMap::new()) };
}

fn fault(name: &str, message: String) {
    FAULTS.with(|f| {
        f.borrow_mut().entry(name.to_string()).or_insert(message);
    });
}

/// Ends a test: all faults of the test are in the message.
fn finish() {
    let all = FAULTS.with(|f| core::mem::take(&mut *f.borrow_mut()));
    assert!(all.is_empty(), "{all:#?}");
}

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Whole numbers: 0, 1, -1 (the largest), the smallest and the largest of the type, and a half of it.
const WHOLE: [usize; 7] = [
    0,
    1,
    2,
    usize::MAX,
    usize::MAX - 1,
    usize::MAX / 2 + 1,
    usize::MAX / 2,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let Ok(result) = result else {
        return fault(name, format!("panic in {name}{a:?}"));
    };
    if let Ok(value) = result {
        if a.iter().any(|x| x.is_nan()) {
            return fault(name, format!("{name}{a:?}: NaN was accepted"));
        }
        let text = format!("{value:?}");
        if text.contains("NaN") {
            fault(name, format!("{name}{a:?} gave {text}"));
        }
    }
}

/// The second form of `run`: the result may hold NaN. The documentation of the sample functions says that a
/// sample that is not finite gives NaN in the output, and that an overflow of the sums follows the IEEE rules
/// (see the module docs of `fftconv` and `auto`: "NaN stays local"). Only a panic fails.
fn run_nan<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    if result.is_err() {
        fault(name, format!("panic in {name}{a:?}"));
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
type Check<'a, R, E> = Box<dyn FnOnce() -> Result<R, E> + 'a>;

fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    check: fn(&str, &[f64], Check<'_, R, E>),
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    check(name, &a, Box::new(|| call(a)));
                }
            }
        }
    }
}

/// The same for whole numbers.
fn sweep_whole<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [usize; N],
    call: impl Fn([usize; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in WHOLE {
                for y in WHOLE {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    let result = catch_unwind(AssertUnwindSafe(|| call(a)));
                    if result.is_err() {
                        fault(name, format!("panic in {name}{a:?}"));
                    }
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |n, a, c| run(n, a, c), |[$($a),+]| $call);)+
    };
}

macro_rules! sweeps_nan {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |n, a, c| run_nan(n, a, c), |[$($a),+]| $call);)+
    };
}

macro_rules! whole {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(eprintln!("whole {}", stringify!($name)); sweep_whole(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

fn scratch() -> [Complex<f64>; 64] {
    [Complex::ZERO; 64]
}

#[test]
fn sample_functions_with_numbers_in_the_samples() {
    sweeps_nan! {
        convolve(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 4];
            convolve(&[a, b], &[c, 0.3, a], Mode::Full, &mut out).map(|_| out)
        };
        correlate(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 4];
            correlate(&[a, b], &[c, 0.3, a], Mode::Full, &mut out).map(|_| out)
        };
        fftconvolve(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 4];
            fftconvolve(&[a, b], &[c, 0.3, a], Mode::Full, &mut out, &mut scratch()).map(|_| out)
        };
        fftcorrelate(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 4];
            fftcorrelate(&[a, b], &[c, 0.3, a], Mode::Full, &mut out, &mut scratch()).map(|_| out)
        };
        oaconvolve(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 4];
            oaconvolve(&[a, b], &[c, 0.3, a], Mode::Full, &mut out, &mut scratch()).map(|_| out)
        };
        oacorrelate(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 4];
            oacorrelate(&[a, b], &[c, 0.3, a], Mode::Full, &mut out, &mut scratch()).map(|_| out)
        };
        convolve_auto(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 4];
            convolve_auto(&[a, b], &[c, 0.3, a], Mode::Full, &mut out, &mut scratch()).map(|_| out)
        };
        correlate_auto(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 4];
            correlate_auto(&[a, b], &[c, 0.3, a], Mode::Full, &mut out, &mut scratch()).map(|_| out)
        };
    }
    finish();
}

#[test]
fn circular_volume_and_stream_functions() {
    sweeps_nan! {
        circular_convolve(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 3];
            circular_convolve(&[a, b, 0.2], &[c, 0.3, a], &mut out).map(|_| out)
        };
        circular_correlate(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 3];
            circular_correlate(&[a, b, 0.2], &[c, 0.3, a], &mut out).map(|_| out)
        };
        circular_convolve_2d(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 4];
            circular_convolve_2d(&[a, b, 0.2, c], 2, &[c, 0.3, a, 0.1], 2, &mut out).map(|_| out)
        };
        circular_correlate_2d(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 4];
            circular_correlate_2d(&[a, b, 0.2, c], 2, &[c, 0.3, a, 0.1], 2, &mut out).map(|_| out)
        };
        circular_convolve_3d(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 8];
            circular_convolve_3d(&[a, b, 0.2, c, a, b, c, 0.1], [2, 2, 2], &[c, 0.3, a, 0.1, b, a, c, 0.4], [2, 2, 2], &mut out).map(|_| out)
        };
        convolve_3d(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 8];
            convolve_3d(&[a, b, 0.2, c], [2, 2, 1], &[c, 0.3], [1, 2, 1], Mode::Same, &mut out).map(|_| out)
        };
        convolve_axis(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 8];
            let mut lane = [0.0; 8];
            convolve_axis(&[a, b, 0.2, c], [2, 2], 1, &[c, 0.3], Mode::Full, &mut out, &mut scratch(), &mut lane).map(|_| out)
        };
        correlate_axis(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 8];
            let mut lane = [0.0; 8];
            correlate_axis(&[a, b, 0.2, c], [2, 2], 0, &[c, 0.3], Mode::Full, &mut out, &mut scratch(), &mut lane).map(|_| out)
        };
        overlap_save(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 6];
            let mut history = [0.0; 2];
            overlap_save(&[a, b, 0.2], &[c, 0.3, a], 4, &mut out, &mut scratch(), &mut history).map(|_| out)
        };
        direct_fir(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 6];
            let mut history = [0.0; 2];
            direct_fir(&[a, b, 0.2], &[c, 0.3, a], &mut out, &mut history).map(|_| out)
        };
        stream_objects(a = 1.5, b = -0.5, c = 0.7) => {
            let mut history = [0.0; 2];
            let mut out = [0.0; 6];
            let taps = [c, 0.3, a];
            let mut s = DirectFir::new(&taps, &mut history)?;
            let n = s.process(&[a, b, 0.2], &mut out)?;
            let m = s.flush(&mut out[n..])?;
            Ok::<_, Error>((n, m, out))
        };
        stream_overlap_save_object(a = 1.5, b = -0.5, c = 0.7) => {
            let mut history = [0.0; 2];
            let mut out = [0.0; 8];
            let mut work = scratch();
            let mut s = OverlapSave::new(&[c, 0.3, a], 4, &mut work, &mut history)?;
            let n = s.process(&[a, b, 0.2], &mut out)?;
            let m = s.flush(&mut out[n..])?;
            Ok::<_, Error>((n, m, out))
        };
    }
    finish();
}

#[test]
fn deconvolution_functions() {
    sweeps_nan! {
        wiener_deconvolve(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 4];
            wiener_deconvolve(&[a, b, 0.2, c], &[c, 0.3, a, 0.1], 30.0, &mut out, &mut scratch()).map(|_| out)
        };
    }
    sweeps! {
        wiener_deconvolve_snr(snr = 30.0) => {
            let mut out = [0.0; 4];
            wiener_deconvolve(&[1.5, -0.5, 0.2, 0.7], &[0.7, 0.3, 1.5, 0.1], snr, &mut out, &mut scratch()).map(|_| out)
        };
        wiener_deconvolve_nsr(a = 0.01, b = 0.02) => {
            let mut out = [0.0; 4];
            wiener_deconvolve_nsr(&[1.5, -0.5, 0.2, 0.7], &[0.7, 0.3, 1.5, 0.1], &[a, b, a, b], &mut out, &mut scratch()).map(|_| out)
        };
        tikhonov_gcv(lambda = 0.1) => {
            tikhonov_gcv(&[1.5, -0.5, 0.2, 0.7], &[0.7, 0.3, 1.5, 0.1], lambda, &mut scratch())
        };
        tikhonov_lcurve(a = 1.5, b = -0.5) => {
            let y: Vec<f64> = (0..64_u32).map(|t| { let t = f64::from(t); a * libm::sin(0.2 * t) + 0.02 * libm::sin(2.9 * t * t) + if (20.0..30.0).contains(&t) { b } else { 0.0 } }).collect();
            let mut out = vec![0.0; 64];
            let mut work = vec![Complex::ZERO; 256];
            tikhonov_lcurve(&y, &[0.0674, 0.1244, 0.1646, 0.1244, 0.0674], &mut out, &mut work)
        };
        richardson_lucy(a = 1.5, b = 0.5) => {
            let mut out = [0.0; 4];
            let mut work = [0.0; 64];
            richardson_lucy(&[a, b, 0.2, 0.7], &[0.7, 0.3, a, 0.1], 5, &mut out, &mut work).map(|_| out)
        };
    }
    finish();
}

#[test]
fn baseline_and_peaks() {
    const X: [f64; 6] = [0.0, 0.5, 1.1, 1.6, 2.2, 2.9];
    const Y: [f64; 6] = [0.1, 0.4, 1.3, 0.8, 0.3, 0.2];
    sweeps! {
        baseline_two_ranges(a = 0.0, b = 0.6, c = 2.2, d = 2.9) => {
            let (mut base, mut corr) = ([0.0; 6], [0.0; 6]);
            baseline_two_ranges(&X, &Y, [a, b], [c, d], &mut base, &mut corr).map(|_| (base, corr))
        };
        baseline_polynomial(a = 0.1, b = 1.3) => {
            let (mut base, mut corr) = ([0.0; 6], [0.0; 6]);
            baseline_polynomial(&[0.0, 0.5, 1.1, a, 2.2, 2.9], &[a, 0.4, b, 0.8, 0.3, 0.2], 1, 1, &mut base, &mut corr).map(|_| (base, corr))
        };
        baseline_asls(lambda = 100.0, p = 0.01, tol = 1e-6, a = 0.3) => {
            let (mut base, mut corr, mut work) = ([0.0; 6], [0.0; 6], [0.0; 200]);
            baseline_asls(&[0.1, a, 1.3, 0.8, 0.3, 0.2], lambda, p, 20, tol, &mut base, &mut corr, &mut work).map(|_| (base, corr))
        };
        baseline_blank(scale = 0.9, a = 0.1) => {
            let (mut base, mut corr) = ([0.0; 6], [0.0; 6]);
            baseline_blank(&[0.1, 0.4, 1.3, a, 0.3, 0.2], &[a, 0.1, 0.2, 0.1, 0.1, 0.1], scale, &mut base, &mut corr).map(|_| (base, corr))
        };
        find_peaks(a = 0.3, h = 0.1, d = 0.2, w = 0.1, f = 0.5) => {
            let mut peaks = [Peak::default(); 3];
            let mut work = [0; 64];
            let limits = PeakLimits { min_height: Some(h), min_prominence: Some(h), min_distance: Some(d), min_width: Some(w), width_fraction: f };
            find_peaks(&[0.0, 0.5, 1.1, 1.6, 2.2, 2.9], &[0.1, 0.4, 1.3, a, 0.9, 0.2], &limits, &mut peaks, &mut work).map(|_| peaks)
        };
        peak_area(a = 0.3, lo = 0.2, hi = 2.5) => peak_area(&X, &[0.1, a, 1.3, 0.8, 0.3, 0.2], lo, hi);
        peak_area_baseline(a = 0.3, lo = 0.2, hi = 2.5) => peak_area_baseline(&X, &[0.1, a, 1.3, 0.8, 0.3, 0.2], lo, hi);
        peak_resolution(p = 1.3, w = 0.6, q = 2.9, v = 0.5) => peak_resolution(&peak(p, w), &peak(q, v));
        noise_std(a = 0.3, b = 0.2) => noise_std(&[0.1, a, 0.3, b, 0.25, 0.2, 0.15]);
        peak_snr(p = 1.3, w = 0.6, noise = 0.04) => peak_snr(&peak(p, w), noise);
    }
    finish();
}

fn peak(position: f64, width: f64) -> Peak<f64> {
    Peak {
        index: 3,
        position,
        height: 1.37,
        fit_height: 1.41,
        prominence: 1.1,
        left_base: 0,
        right_base: 5,
        width,
        left_x: position - width / 2.0,
        right_x: position + width / 2.0,
    }
}

#[test]
fn resampling_and_smoothing() {
    sweeps! {
        upfirdn(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 16];
            upfirdn(&[a, b, 0.2], &[c, 0.3, a], 3, 2, &mut out).map(|_| out)
        };
        resample_poly(a = 1.5, b = -0.5, c = 0.7) => {
            let mut out = [0.0; 16];
            resample_poly(&[a, b, 0.2], 3, 2, &[c, 0.3, a], &mut out).map(|_| out)
        };
        kaiser_lowpass(beta = 5.0) => {
            let mut h = [0.0; 9];
            kaiser_lowpass(3, 2, 1, beta, &mut h).map(|_| h)
        };
        resample_poly_kaiser(beta = 5.0, a = 1.5) => {
            let (mut out, mut filter) = ([0.0; 16], [0.0; 32]);
            resample_poly_kaiser(&[a, 0.4, 0.2], 3, 2, 2, beta, &mut out, &mut filter).map(|_| out)
        };
        resample_fourier(a = 1.5, b = -0.5) => {
            let mut out = [0.0; 6];
            resample_fourier(&[a, b, 0.2, 0.3], &mut out).map(|_| out)
        };
        savgol_coeffs(delta = 0.5) => {
            let (mut c, mut w) = ([0.0; 5], [0.0; 200]);
            savgol_coeffs(5, 2, 1, delta, &mut c, &mut w).map(|_| c)
        };
        savgol_filter(a = 1.5, delta = 0.5, cval = 0.1) => {
            let (mut out, mut w) = ([0.0; 6], [0.0; 200]);
            let spec = SavgolSpec { window: 5, degree: 2, deriv: 0, delta };
            savgol_filter(&[a, 0.4, 0.2, 0.9, 1.1, 0.3], &spec, Edge::Constant, cval, &mut out, &mut w).map(|_| out)
        };
        gaussian_kernel_len(sigma = 1.3, truncate = 4.0) => gaussian_kernel_len(sigma, truncate);
        gaussian_kernel(sigma = 1.3, truncate = 4.0) => {
            let mut k = [0.0; 32];
            gaussian_kernel(sigma, 0, truncate, &mut k).map(|_| k)
        };
        gaussian_filter_1d(sigma = 1.3, truncate = 4.0, a = 1.5, cval = 0.2) => {
            let (mut k, mut out) = ([0.0; 32], [0.0; 4]);
            gaussian_filter_1d(&[a, 0.4, 0.2, 0.9], sigma, 0, truncate, Edge::Constant, cval, &mut k, &mut out).map(|_| out)
        };
        gaussian_filter_2d(s = 0.8, t = 1.1, truncate = 3.0, a = 1.5) => {
            let (mut k, mut w, mut out) = ([0.0; 32], [0.0; 32], [0.0; 4]);
            let spec = GaussianSpec { sigma: [s, t], order: [0, 0], truncate };
            gaussian_filter_2d(&[a, 0.4, 0.2, 0.9], [2, 2], &spec, Edge::Nearest, 0.0, &mut k, &mut w, &mut out).map(|_| out)
        };
        gaussian_filter_3d(s = 0.8, t = 1.1, truncate = 3.0, a = 1.5) => {
            let (mut k, mut w, mut out) = ([0.0; 32], [0.0; 32], [0.0; 8]);
            let spec = GaussianSpec { sigma: [s, t, s], order: [0, 0, 0], truncate };
            gaussian_filter_3d(&[a, 0.4, 0.2, 0.9, 0.1, 0.2, 0.3, 0.4], [2, 2, 2], &spec, Edge::Nearest, 0.0, &mut k, &mut w, &mut out).map(|_| out)
        };
    }
    finish();
}

#[test]
fn whole_number_functions() {
    whole! {
        output_len(nx = 8, nk = 3) => output_len(nx, nk, Mode::Same);
        fft_len(nx = 8, nk = 3) => fft_len(nx, nk);
        fft_scratch_len(nx = 8, nk = 3) => fft_scratch_len(nx, nk);
        oa_block_len(nx = 8, nk = 3) => oa_block_len(nx, nk);
        oa_scratch_len(nx = 8, nk = 3) => oa_scratch_len(nx, nk);
        stream_scratch_len(nk = 3, block = 4) => stream_scratch_len(nk, block);
        wiener_scratch_len(ny = 8) => wiener_scratch_len(ny);
        method_cost(nx = 8, nk = 3) => method_cost(Method::OverlapAdd, nx, nk, true);
        choose_method(nx = 8, nk = 3) => choose_method(nx, nk, false, true);
        exact_scratch_len(nx = 8, nk = 3) => exact_scratch_len(nx, nk);
        u_work_len(nx = 8, nk = 3) => u_work_len(nx, nk, Mode::Full);
        u3_work_len(a = 2, b = 3, c = 2) => u3_work_len([a, b, c], [a, 1, c], Mode::Full);
        output_len_3d(a = 2, b = 3, c = 2) => output_len_3d([a, b, c], [c, 1, b], Mode::Full);
        baseline_asls_work_len(n = 12) => baseline_asls_work_len(n);
        find_peaks_work_len(n = 12) => find_peaks_work_len(n);
        kaiser_filter_len(up = 3, down = 2, half = 4) => kaiser_filter_len(up, down, half);
        upfirdn_len(nx = 8, nh = 3, up = 3, down = 2) => upfirdn_len(nx, nh, up, down);
        resample_poly_len(nx = 8, up = 3, down = 2) => resample_poly_len(nx, up, down);
        savgol_coeffs_work_len(w = 5, d = 2) => savgol_coeffs_work_len(w, d);
        savgol_filter_work_len(w = 5, d = 2) => savgol_filter_work_len(w, d);
    }
    finish();
}

#[test]
fn whole_number_arguments_of_the_resampling_and_shape_functions() {
    whole! {
        kaiser_lowpass_sizes(up = 3, down = 2, half = 1) => {
            let mut h = [0.0; 9];
            kaiser_lowpass(up, down, half, 5.0, &mut h).map(|_| h)
        };
        resample_poly_sizes(up = 3, down = 2) => {
            let mut out = [0.0; 16];
            resample_poly(&[1.5, 0.4, 0.2], up, down, &[0.7, 0.3, 0.2], &mut out).map(|_| out)
        };
        upfirdn_sizes(up = 3, down = 2) => {
            let mut out = [0.0; 16];
            upfirdn(&[1.5, 0.4, 0.2], &[0.7, 0.3, 0.2], up, down, &mut out).map(|_| out)
        };
        savgol_sizes(window = 5, degree = 2, deriv = 1) => {
            let (mut c, mut w) = ([0.0; 5], [0.0; 200]);
            savgol_coeffs(window, degree, deriv, 1.0, &mut c, &mut w).map(|_| c)
        };
        savgol_filter_sizes(window = 5, degree = 2, deriv = 0) => {
            let (mut out, mut w) = ([0.0; 6], [0.0; 200]);
            let spec = SavgolSpec { window, degree, deriv, delta: 1.0 };
            savgol_filter(&[1.5, 0.4, 0.2, 0.9, 1.1, 0.3], &spec, Edge::Reflect, 0.0, &mut out, &mut w).map(|_| out)
        };
        gaussian_sizes(order = 0) => {
            let mut k = [0.0; 32];
            gaussian_kernel(1.2, order, 4.0, &mut k).map(|_| k)
        };
        baseline_polynomial_sizes(degree = 2, clips = 1) => {
            let (mut base, mut corr) = ([0.0; 6], [0.0; 6]);
            baseline_polynomial(&[0.0, 0.5, 1.1, 1.6, 2.2, 2.9], &[0.1, 0.4, 1.3, 0.8, 0.3, 0.2], degree, clips, &mut base, &mut corr).map(|_| (base, corr))
        };
        baseline_asls_sizes(iterations = 20) => {
            let (mut base, mut corr, mut work) = ([0.0; 6], [0.0; 6], [0.0; 200]);
            baseline_asls(&[0.1, 0.4, 1.3, 0.8, 0.3, 0.2], 100.0, 0.01, iterations, 1e-6, &mut base, &mut corr, &mut work).map(|_| (base, corr))
        };
        richardson_lucy_sizes(iterations = 5) => {
            let mut out = [0.0; 4];
            let mut work = [0.0; 64];
            richardson_lucy(&[1.5, 0.5, 0.2, 0.7], &[0.7, 0.3, 0.2, 0.1], iterations, &mut out, &mut work).map(|_| out)
        };
        axis_and_shapes(rows = 2, axis = 1) => {
            let (mut out, mut lane) = ([0.0; 8], [0.0; 8]);
            convolve_axis(&[1.5, 0.5, 0.2, 0.7], [rows, 2], axis, &[0.7, 0.3], Mode::Full, &mut out, &mut scratch(), &mut lane).map(|_| out)
        };
        circular_2d_shapes(rows = 2, k_rows = 2) => {
            let mut out = [0.0; 4];
            circular_convolve_2d(&[1.5, 0.5, 0.2, 0.7], rows, &[0.7, 0.3, 0.2, 0.1], k_rows, &mut out).map(|_| out)
        };
        shapes_3d(a = 2, b = 2, c = 1) => {
            let mut out = [0.0; 8];
            convolve_3d(&[1.5, 0.5, 0.2, 0.7], [a, b, c], &[0.7, 0.3], [1, 2, 1], Mode::Same, &mut out).map(|_| out)
        };
        circular_3d_shapes(a = 2, b = 2, c = 2) => {
            let mut out = [0.0; 8];
            circular_convolve_3d(&[1.5, 0.5, 0.2, 0.7, 0.1, 0.2, 0.3, 0.4], [a, b, c], &[0.7; 8], [2, 2, 2], &mut out).map(|_| out)
        };
        gaussian_filter_shapes(rows = 2, cols = 2) => {
            let (mut k, mut w, mut out) = ([0.0; 32], [0.0; 32], [0.0; 4]);
            let spec = GaussianSpec { sigma: [0.8, 0.9], order: [0, 0], truncate: 3.0 };
            gaussian_filter_2d(&[1.5, 0.4, 0.2, 0.9], [rows, cols], &spec, Edge::Nearest, 0.0, &mut k, &mut w, &mut out).map(|_| out)
        };
        overlap_save_block(block = 4) => {
            let mut out = [0.0; 6];
            let mut history = [0.0; 2];
            overlap_save(&[1.5, 0.4, 0.2], &[0.7, 0.3, 0.2], block, &mut out, &mut scratch(), &mut history).map(|_| out)
        };
    }
    finish();
}

#[test]
fn empty_lists_and_lists_of_a_wrong_length_give_an_error_or_a_value() {
    let mut out = [0.0; 4];
    let mut lane = [0.0; 4];
    let mut history = [0.0; 1];
    let lists: [&[f64]; 4] = [&[], &[1.0], &[1.0, 2.0, 3.0], &[0.5; 9]];
    for x in lists {
        for k in lists {
            let calls: [Result<usize, Error>; 14] = [
                convolve(x, k, Mode::Full, &mut out),
                correlate(x, k, Mode::Same, &mut out),
                fftconvolve(x, k, Mode::Valid, &mut out, &mut scratch()),
                fftcorrelate(x, k, Mode::Full, &mut out, &mut scratch()),
                oaconvolve(x, k, Mode::Full, &mut out, &mut scratch()),
                oacorrelate(x, k, Mode::Same, &mut out, &mut scratch()),
                convolve_auto(x, k, Mode::Full, &mut out, &mut scratch()),
                correlate_auto(x, k, Mode::Full, &mut out, &mut scratch()),
                circular_convolve(x, k, &mut out),
                circular_correlate(x, k, &mut out),
                wiener_deconvolve(x, k, 10.0, &mut out, &mut scratch()),
                wiener_deconvolve_nsr(x, k, x, &mut out, &mut scratch()),
                direct_fir(x, k, &mut out, &mut history),
                convolve_axis(
                    x,
                    [2, 2],
                    0,
                    k,
                    Mode::Full,
                    &mut out,
                    &mut scratch(),
                    &mut lane,
                ),
            ];
            assert_eq!(calls.len(), 14);
            let mut b = [0.0; 4];
            let mut c = [0.0; 4];
            let _ = baseline_polynomial(x, k, 1, 0, &mut b, &mut c);
            let _ = baseline_two_ranges(x, k, [0.0, 1.0], [2.0, 3.0], &mut b, &mut c);
            let _ = peak_area(x, k, 0.0, 1.0);
            let _ = peak_area_baseline(x, k, 0.0, 1.0);
            let _ = noise_std(x);
            let _ = resample_fourier(x, &mut out);
            let _ = upfirdn(x, k, 2, 1, &mut out);
            let _ = resample_poly(x, 2, 1, k, &mut out);
            let _ = tikhonov_gcv(x, k, 0.1, &mut scratch());
            let _ = richardson_lucy(x, k, 3, &mut out, &mut [0.0; 32]);
        }
    }
}
