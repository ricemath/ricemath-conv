//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
// not here: error_kind: gives a code of the error, no calculation
// not here: error_kind_name: gives a text
// not here: version: gives a text

use core::fmt::Debug;
use ricemath_conv::auto::{convolve_axis, correlate_axis};
use ricemath_conv::baseline::{
    baseline_asls, baseline_asls_work_len, baseline_blank, baseline_polynomial, baseline_two_ranges,
};
use ricemath_conv::circular::{circular_convolve_2d, circular_correlate_2d};
use ricemath_conv::exact::exact_scratch_len;
use ricemath_conv::lcurve::tikhonov_lcurve;
use ricemath_conv::peaks::{Peak, PeakLimits, find_peaks, find_peaks_work_len};
use ricemath_conv::peaks::{noise_std, peak_area, peak_area_baseline, peak_resolution, peak_snr};
use ricemath_conv::resample::{
    kaiser_filter_len, kaiser_lowpass, resample_fourier, resample_poly, resample_poly_kaiser,
    resample_poly_len, upfirdn, upfirdn_len,
};
use ricemath_conv::smoothing::{Edge, GaussianSpec, SavgolSpec};
use ricemath_conv::smoothing::{
    gaussian_filter_1d, gaussian_filter_2d, gaussian_filter_3d, gaussian_kernel,
    gaussian_kernel_len, savgol_coeffs, savgol_coeffs_work_len, savgol_filter,
    savgol_filter_work_len,
};
use ricemath_conv::stream::{DirectFir, direct_fir};
use ricemath_conv::uncertainty::u_work_len;
use ricemath_conv::volume::{circular_convolve_3d, convolve_3d, output_len_3d, u3_work_len};
use ricemath_conv::wiener::{richardson_lucy, tikhonov_gcv, wiener_deconvolve_nsr};
use ricemath_conv::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

/// Runs a call that fills `out` and uses a scratch slice of `Complex<f64>`.
fn with_scratch<R>(
    out: usize,
    call: impl FnOnce(&mut [f64], &mut [Complex<f64>]) -> R,
) -> (R, Vec<f64>) {
    let mut out = vec![0.0; out];
    let mut scratch = vec![Complex::ZERO; 64];
    (call(&mut out, &mut scratch), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

const X: [f64; 8] = [
    0.3141, 1.7182, -2.2360, 0.5772, 1.4150, -0.6935, 2.7185, 0.1234,
];
const K: [f64; 3] = [0.2718, 0.5772, 0.1618];
const XS: [f64; 12] = [0.0, 0.4, 0.9, 1.3, 1.8, 2.2, 2.9, 3.1, 3.7, 4.2, 4.6, 5.1];
const YS: [f64; 12] = [
    0.11, 0.42, 1.37, 0.83, 0.29, 0.18, 0.95, 2.21, 1.12, 0.31, 0.13, 0.07,
];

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

/// The stream objects `OverlapSave` and `DirectFir`: `new`, `process` and `flush`.
fn streams() -> (Vec<Result<usize, Error>>, Vec<f64>) {
    let mut scratch = [Complex::ZERO; 64];
    let mut history = [0.0; 2];
    let mut out = [0.0; 16];
    let mut results = Vec::new();
    {
        let mut s = OverlapSave::new(&K, 4, &mut scratch, &mut history).unwrap();
        results.push(s.process(&X[..4], &mut out[..8]));
        results.push(s.flush(&mut out[8..]));
    }
    let mut history = [0.0; 2];
    let mut out2 = [0.0; 16];
    {
        let mut s = DirectFir::new(&K, &mut history).unwrap();
        results.push(s.process(&X[..5], &mut out2[..8]));
        results.push(s.flush(&mut out2[8..]));
    }
    out.iter_mut().zip(out2).for_each(|(a, b)| *a += b);
    (results, out.to_vec())
}

/// A blurred signal with a formula noise, as in the L-curve test file: the call has a corner.
fn lcurve_call() -> (Result<f64, Error>, Vec<f64>) {
    let k = [0.0674, 0.1244, 0.1646, 0.1244, 0.0674];
    let y: Vec<f64> = (0..64_u32)
        .map(|t| {
            let t = f64::from(t);
            0.5 * libm::sin(0.2 * t)
                + 0.02 * libm::sin(2.9 * t * t)
                + if (20.0..30.0).contains(&t) { 0.3 } else { 0.0 }
        })
        .collect();
    let mut out = vec![0.0; 64];
    let mut scratch = vec![Complex::ZERO; wiener_scratch_len(64).unwrap()];
    (tikhonov_lcurve(&y, &k, &mut out, &mut scratch), out)
}

fn first_calls() -> Vec<(&'static str, String)> {
    pins! {
        output_len(8, 3, Mode::Full);
        output_len(8, 3, Mode::Same);
        output_len(8, 3, Mode::Valid);
        fft_len(8, 3);
        fft_scratch_len(8, 3);
        oa_block_len(8, 3);
        oa_scratch_len(8, 3);
        stream_scratch_len(3, 4);
        wiener_scratch_len(8);
        method_cost(Method::Direct, 8, 3, false);
        method_cost(Method::Fft, 800, 30, true);
        method_cost(Method::OverlapAdd, 800, 30, false);
        choose_method(8, 3, false, true);
        choose_method(4000, 300, true, false);
        exact_scratch_len(8, 3);
        u_work_len(8, 3, Mode::Full);
        u3_work_len([2, 2, 2], [2, 1, 1], Mode::Full);
        output_len_3d([2, 3, 2], [2, 2, 1], Mode::Same);
        baseline_asls_work_len(12);
        find_peaks_work_len(12);
        kaiser_filter_len(3, 2, 4);
        upfirdn_len(8, 3, 3, 2);
        resample_poly_len(8, 3, 2);
        savgol_coeffs_work_len(5, 2);
        savgol_filter_work_len(5, 2);
        gaussian_kernel_len(1.3, 4.0);
        with(&[0.0; 10], |out| convolve(&X, &K, Mode::Full, out));
        with(&[0.0; 8], |out| convolve(&X, &K, Mode::Same, out));
        with(&[0.0; 6], |out| convolve(&X, &K, Mode::Valid, out));
        with(&[0.0; 10], |out| correlate(&X, &K, Mode::Full, out));
        with(&[0.0; 8], |out| correlate(&X, &K, Mode::Same, out));
        with_scratch(10, |out, s| fftconvolve(&X, &K, Mode::Full, out, s));
        with_scratch(8, |out, s| fftconvolve(&X, &K, Mode::Same, out, s));
        with_scratch(10, |out, s| fftcorrelate(&X, &K, Mode::Full, out, s));
        with_scratch(10, |out, s| oaconvolve(&X, &K, Mode::Full, out, s));
        with_scratch(6, |out, s| oacorrelate(&X, &K, Mode::Valid, out, s));
        with_scratch(10, |out, s| convolve_auto(&X, &K, Mode::Full, out, s));
        with_scratch(8, |out, s| correlate_auto(&X, &K, Mode::Same, out, s));
        with(&[0.0; 8], |out| circular_convolve(&X, &[0.2718, 0.5772, 0.1618, 0.0, 0.0, 0.0, 0.0, 0.0], out));
        with(&[0.0; 8], |out| circular_correlate(&X, &[0.2718, 0.5772, 0.1618, 0.0, 0.0, 0.0, 0.0, 0.0], out));
        with(&[0.0; 8], |out| circular_convolve_2d(&X, 2, &[0.2718, 0.5772, 0.1618, 0.0, 0.0, 0.0, 0.0, 0.0], 2, out));
        with(&[0.0; 8], |out| circular_correlate_2d(&X, 2, &[0.2718, 0.5772, 0.1618, 0.0, 0.0, 0.0, 0.0, 0.0], 2, out));
        with(&[0.0; 8], |out| circular_convolve_3d(&X, [2, 2, 2], &[0.2718, 0.5772, 0.1618, 0.0, 0.0, 0.0, 0.0, 0.0], [2, 2, 2], out));
        with(&[0.0; 8], |out| convolve_3d(&X, [2, 2, 2], &[0.2718, 0.5772], [2, 1, 1], Mode::Same, out));
        with(&[0.0; 16], |out| convolve_3d(&X, [2, 2, 2], &[0.2718, 0.5772], [2, 1, 1], Mode::Full, out));
    }
    .to_vec()
}

fn other_calls() -> Vec<(&'static str, String)> {
    pins! {
        {
            let mut scratch = [Complex::ZERO; 64];
            let mut lane = [0.0; 8];
            let mut out = [0.0; 16];
            (convolve_axis(&X, [2, 4], 1, &K, Mode::Same, &mut out[..8], &mut scratch, &mut lane), out)
        };
        {
            let mut scratch = [Complex::ZERO; 64];
            let mut lane = [0.0; 8];
            let mut out = [0.0; 16];
            (correlate_axis(&X, [2, 4], 0, &[0.2718, 0.5772], Mode::Full, &mut out[..12], &mut scratch, &mut lane), out)
        };
        {
            let mut scratch = [Complex::ZERO; 64];
            let mut history = [0.0; 2];
            let mut out = [0.0; 16];
            (overlap_save(&X, &K, 4, &mut out[..10], &mut scratch, &mut history), out)
        };
        {
            let mut history = [0.0; 2];
            let mut out = [0.0; 16];
            (direct_fir(&X, &K, &mut out[..10], &mut history), out)
        };
        streams();
        with_scratch(8, |out, s| wiener_deconvolve(&X, &[0.2718, 0.5772, 0.1618, 0.0, 0.0, 0.0, 0.0, 0.0], 31.7, out, s));
        with_scratch(8, |out, s| wiener_deconvolve_nsr(&X, &[0.2718, 0.5772, 0.1618, 0.0, 0.0, 0.0, 0.0, 0.0], &[0.031, 0.047, 0.052, 0.061, 0.023, 0.017, 0.011, 0.013], out, s));
        {
            let mut scratch = [Complex::ZERO; 64];
            tikhonov_gcv(&X, &[0.2718, 0.5772, 0.1618, 0.0, 0.0, 0.0, 0.0, 0.0], 0.0137, &mut scratch)
        };
        lcurve_call();
        with(&[0.0; 8], |out| {
            let mut scratch = [0.0; 64];
            richardson_lucy(&[0.31, 1.72, 2.24, 0.58, 1.41, 0.69, 2.72, 0.12], &[0.2718, 0.5772, 0.1618, 0.0, 0.0, 0.0, 0.0, 0.0], 7, out, &mut scratch)
        });
        {
            let mut b = [0.0; 12];
            let mut c = [0.0; 12];
            (baseline_two_ranges(&XS, &YS, [0.0, 0.9], [4.2, 5.1], &mut b, &mut c), b, c)
        };
        {
            let mut b = [0.0; 12];
            let mut c = [0.0; 12];
            (baseline_polynomial(&XS, &YS, 2, 2, &mut b, &mut c), b, c)
        };
        {
            let mut b = [0.0; 12];
            let mut c = [0.0; 12];
            let mut w = [0.0; 200];
            (baseline_asls(&YS, 105.0, 0.017, 30, 1e-9, &mut b, &mut c, &mut w), b, c)
        };
        {
            let mut b = [0.0; 12];
            let mut c = [0.0; 12];
            (baseline_blank(&YS, &[0.05, 0.11, 0.2, 0.17, 0.09, 0.04, 0.1, 0.3, 0.2, 0.08, 0.03, 0.02], 0.93, &mut b, &mut c), b, c)
        };
        {
            let mut peaks = [Peak::default(); 4];
            let mut work = [0; 64];
            (find_peaks(&XS, &YS, &PeakLimits::default(), &mut peaks, &mut work), peaks)
        };
        peak_area(&XS, &YS, 0.7, 3.3);
        peak_area_baseline(&XS, &YS, 0.7, 3.3);
        peak_resolution(&peak(1.3, 0.61), &peak(2.9, 0.47));
        noise_std(&YS);
        peak_snr(&peak(1.3, 0.61), 0.0371);
    }
    .to_vec()
}

fn resample_calls() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0.0; 16], |out| upfirdn(&X, &K, 3, 2, out));
        with(&[0.0; 16], |out| resample_poly(&X, 3, 2, &K, out));
        with(&[0.0; 9], |out| kaiser_lowpass(3, 2, 1, 5.3, out));
        {
            let mut out = [0.0; 16];
            let mut filter = [0.0; 32];
            (resample_poly_kaiser(&X, 3, 2, 2, 5.3, &mut out, &mut filter), out)
        };
        with(&[0.0; 12], |out| resample_fourier(&X, out));
        with(&[0.0; 8], |out| resample_fourier(&X, out));
        {
            let mut c = [0.0; 5];
            let mut w = [0.0; 200];
            (savgol_coeffs(5, 2, 0, 1.0, &mut c, &mut w), c)
        };
        {
            let mut c = [0.0; 5];
            let mut w = [0.0; 200];
            (savgol_coeffs(5, 2, 1, 0.37, &mut c, &mut w), c)
        };
        {
            let mut out = [0.0; 8];
            let mut w = [0.0; 200];
            let spec = SavgolSpec { window: 5, degree: 2, deriv: 0, delta: 1.0 };
            (savgol_filter(&X, &spec, Edge::Reflect, 0.0, &mut out, &mut w), out)
        };
        {
            let mut out = [0.0; 8];
            let mut w = [0.0; 200];
            let spec = SavgolSpec { window: 5, degree: 2, deriv: 1, delta: 0.37 };
            (savgol_filter(&X, &spec, Edge::Nearest, 0.0, &mut out, &mut w), out)
        };
        with(&[0.0; 16], |kernel| gaussian_kernel(1.3, 0, 4.0, kernel));
        with(&[0.0; 16], |kernel| gaussian_kernel(1.3, 1, 3.5, kernel));
        {
            let mut out = [0.0; 8];
            let mut kernel = [0.0; 16];
            (gaussian_filter_1d(&X, 1.3, 0, 4.0, Edge::Reflect, 0.0, &mut kernel, &mut out), out)
        };
        {
            let mut out = [0.0; 8];
            let mut kernel = [0.0; 16];
            let mut work = [0.0; 16];
            let spec = GaussianSpec { sigma: [0.7, 1.1], order: [0, 0], truncate: 3.0 };
            (gaussian_filter_2d(&X, [2, 4], &spec, Edge::Nearest, 0.0, &mut kernel, &mut work, &mut out), out)
        };
        {
            let mut out = [0.0; 8];
            let mut kernel = [0.0; 16];
            let mut work = [0.0; 16];
            let spec = GaussianSpec { sigma: [0.7, 1.1, 0.9], order: [0, 0, 0], truncate: 3.0 };
            (gaussian_filter_3d(&X, [2, 2, 2], &spec, Edge::Constant, 0.5, &mut kernel, &mut work, &mut out), out)
        };
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [first_calls(), other_calls(), resample_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
