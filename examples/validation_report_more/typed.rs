//! Entries of the functions that have real and complex rows for `f64` and `f32`.

use ricemath_conv::auto::{convolve_axis, correlate_axis};
use ricemath_conv::circular::{circular_convolve_2d, circular_correlate_2d};
use ricemath_conv::mode::{fft_scratch_len, output_len};
use ricemath_conv::stream::{DirectFir, direct_fir};
use ricemath_conv::wiener::{richardson_lucy, tikhonov_gcv, wiener_deconvolve_nsr};
use ricemath_conv::{Complex, Error, Float, Mode, Sample};

use super::{Entry, Tally, both, by_type, col, list, num, ok, samples, unit, whole, wide};

const AXIS: [&str; 2] = [
    include_str!("../../tests/data/axis.tsv"),
    include_str!("../../tests/data/axis_f32.tsv"),
];
const CIRCULAR_2D: [&str; 2] = [
    include_str!("../../tests/data/circular_2d.tsv"),
    include_str!("../../tests/data/circular_2d_f32.tsv"),
];
const DIRECT_FIR: [&str; 2] = [
    include_str!("../../tests/data/direct_fir.tsv"),
    include_str!("../../tests/data/direct_fir_f32.tsv"),
];
const WIENER_NSR: [&str; 2] = [
    include_str!("../../tests/data/wiener_nsr.tsv"),
    include_str!("../../tests/data/wiener_nsr_f32.tsv"),
];

/// The sample with the value one.
fn one<S: Sample>() -> S {
    S::from_complex(Complex::new(S::Real::ONE, S::Real::ZERO))
}

/// The error name that a row expects, when the row expects an error.
fn expected_error(text: &str) -> Option<&str> {
    text.strip_prefix("InvalidInput:")
}

/// True when the result is an `InvalidInput` error of this argument.
fn names<V>(result: &Result<V, Error>, arg: &str) -> bool {
    matches!(result, Err(Error::InvalidInput { name, .. }) if *name == arg)
}

/// The lanes of a grid: for `axis` 0 the columns, for `axis` 1 the rows.
fn lanes<S: Copy>(x: &[S], dims: [usize; 2], axis: usize) -> Vec<Vec<S>> {
    let c = dims.get(1).copied().unwrap_or(0);
    let along = dims.get(axis).copied().unwrap_or(0);
    let across = dims.get(1 - axis).copied().unwrap_or(0);
    (0..across)
        .map(|j| {
            (0..along)
                .filter_map(|i| {
                    x.get(if axis == 0 { i * c + j } else { j * c + i })
                        .copied()
                })
                .collect()
        })
        .collect()
}

/// One lane against the route O values (`elem` or `norm` bound of the row).
fn lane_check<S: Sample>(t: &mut Tally, y: &[S], o: &[Complex<f64>], b: (&str, &str), at: &str) {
    let (multiple, track) = (b.0.parse::<f64>().unwrap_or(1.0), b.0 == "1");
    let (tol, scale) = b.1.split_once('|').unwrap_or(("-:0", "0"));
    let (kind, k) = tol.split_once(':').unwrap_or(("-", "0"));
    let (k, scales) = (num(k) * multiple, list(scale));
    assert_eq!(y.len(), o.len(), "{at}: length");
    let mut norm = 0.0_f64;
    for (i, (v, w)) in y.iter().zip(o).enumerate() {
        let z = wide(v);
        if w.re.is_nan() {
            assert!(z.re.is_nan(), "{at}: output {i} must be NaN");
            continue;
        }
        assert!(z.re.is_finite() && z.im.is_finite(), "{at}: output {i}");
        let err = (z - *w).abs();
        if kind == "elem" {
            let s = scales.get(i).copied().unwrap_or(0.0);
            t.bounded(err, unit::<S>(s), k, track, at);
        }
        norm = norm.hypot(err);
    }
    if kind == "norm" {
        let s = scales.first().copied().unwrap_or(0.0);
        t.bounded(norm, unit::<S>(s), k, track, at);
    }
}

fn axis_row<S: Sample>(f: &[&str], t: &mut Tally) {
    let at = format!("axis.tsv {}({})", col(f, 0), col(f, 1));
    let (x, k) = (
        samples::<S>(col(f, 5), S::IS_COMPLEX),
        samples::<S>(col(f, 6), S::IS_COMPLEX),
    );
    let d = [whole(col(f, 13)), whole(col(f, 14))];
    let a = whole(col(f, 15));
    let mode = match col(f, 3) {
        "same" => Mode::Same,
        "valid" => Mode::Valid,
        _ => Mode::Full,
    };
    let len = whole(col(f, 7));
    let mut out = vec![one::<S>(); len + 1];
    let n_scan = d.get(a.min(1)).copied().unwrap_or(1).clamp(1, 40);
    let need = ok(fft_scratch_len(n_scan, k.len().max(1)), &at);
    let mut s = vec![
        Complex::ZERO;
        if col(f, 4) == "scratch" {
            need.saturating_sub(1)
        } else {
            need
        }
    ];
    let mut lane = vec![one::<S>(); if col(f, 4) == "lane" { 1 } else { 128 }];
    let (head, _) = out.split_at_mut(len);
    let call = if col(f, 0) == "correlate_axis" {
        correlate_axis::<S>
    } else {
        convolve_axis::<S>
    };
    let result = call(&x, d, a, &k, mode, head, &mut s, &mut lane);
    if let Some(arg) = expected_error(col(f, 8)) {
        t.error_row();
        assert!(names(&result, arg), "{at}: expected {arg}, got {result:?}");
        return;
    }
    assert_eq!(result, Ok(len), "{at}");
    let (n, other) = (
        d.get(a).copied().unwrap_or(0),
        d.get(1 - a).copied().unwrap_or(0),
    );
    let m = ok(output_len(n, k.len(), mode), &at);
    let od = if a == 0 { [m, other] } else { [other, m] };
    let oracle = samples::<Complex<f64>>(col(f, 9), S::IS_COMPLEX);
    let xr = samples::<S>(col(f, 12), S::IS_COMPLEX);
    let (outs, want, ext) = (lanes(head, od, a), lanes(&oracle, od, a), lanes(&xr, od, a));
    let (tols, scales): (Vec<_>, Vec<_>) = (
        col(f, 10).split(';').collect(),
        col(f, 11).split(';').collect(),
    );
    for (j, (v, w)) in outs.iter().zip(&want).enumerate() {
        let bound = format!(
            "{}|{}",
            tols.get(j).unwrap_or(&"-:0"),
            scales.get(j).unwrap_or(&"0")
        );
        lane_check(t, v, w, ("1", &bound), &at);
        if let Some(e) = ext.get(j).filter(|e| !e.is_empty()) {
            lane_check(t, e, w, ("4", &bound), &at);
        }
    }
    if !xr.is_empty() {
        t.x_row();
    }
}

fn axis_run(f: &[&str], small: bool, t: &mut Tally) {
    by_type!(small, col(f, 2) == "c", axis_row(f, t));
}

/// The entries of `convolve_axis` and `correlate_axis`.
pub(super) fn axis() -> Vec<Entry> {
    let mut v = both("convolve_axis", AXIS, axis_run);
    v.extend(both("correlate_axis", AXIS, axis_run));
    v
}

fn circular_row<S: Sample>(f: &[&str], t: &mut Tally) {
    let at = format!("circular_2d.tsv {}({})", col(f, 0), col(f, 1));
    let (x, k) = (
        samples::<S>(col(f, 5), S::IS_COMPLEX),
        samples::<S>(col(f, 6), S::IS_COMPLEX),
    );
    let mut out = vec![one::<S>(); whole(col(f, 7)) + 1];
    let (head, _) = out.split_at_mut(whole(col(f, 7)));
    let call = if col(f, 0) == "circular_correlate_2d" {
        circular_correlate_2d::<S>
    } else {
        circular_convolve_2d::<S>
    };
    let result = call(&x, whole(col(f, 3)), &k, whole(col(f, 4)), head);
    if col(f, 8) != "-" {
        t.error_row();
        assert!(names(&result, col(f, 8)), "{at}: got {result:?}");
        return;
    }
    assert_eq!(result, Ok(x.len()), "{at}");
    let o = samples::<Complex<f64>>(col(f, 9), S::IS_COMPLEX);
    let scale = list(col(f, 10));
    let xr = samples::<Complex<f64>>(col(f, 11), S::IS_COMPLEX);
    let terms = ok(u32::try_from(2 * (k.len() + 2)), &at);
    let factor = f64::from(terms.next_power_of_two());
    assert_eq!((o.len(), scale.len()), (x.len(), x.len()), "{at}");
    for (i, ((v, w), s)) in head.iter().zip(&o).zip(&scale).enumerate() {
        let y = wide(v);
        let u = unit::<S>(*s);
        t.seen((y - *w).abs(), u, factor, &at);
        if let Some(e) = xr.get(i) {
            assert!(
                (y - *e).abs() <= factor * u + (*e - *w).abs(),
                "{at}: route X {i}"
            );
        }
    }
    if !xr.is_empty() {
        t.x_row();
    }
}

fn circular_run(f: &[&str], small: bool, t: &mut Tally) {
    by_type!(small, col(f, 2) == "c", circular_row(f, t));
}

/// The entries of `circular_convolve_2d` and `circular_correlate_2d`.
pub(super) fn circular_2d() -> Vec<Entry> {
    let mut v = both("circular_convolve_2d", CIRCULAR_2D, circular_run);
    v.extend(both("circular_correlate_2d", CIRCULAR_2D, circular_run));
    v
}

fn fir_row<S: Sample>(f: &[&str], t: &mut Tally) {
    let at = format!("direct_fir.tsv {}({})", col(f, 0), col(f, 1));
    let (x, k) = (
        samples::<S>(col(f, 5), S::IS_COMPLEX),
        samples::<S>(col(f, 6), S::IS_COMPLEX),
    );
    let n = whole(col(f, 7));
    let mut out = vec![one::<S>(); n + 1];
    let nh = if col(f, 4) == "history" {
        0
    } else {
        k.len().saturating_sub(1)
    };
    let mut h = vec![one::<S>(); nh];
    let (head, _) = out.split_at_mut(n);
    let result = if ["input", "output"].contains(&col(f, 4)) {
        let made = DirectFir::new(&k, &mut h);
        assert!(made.is_ok(), "{at}: {:?}", made.as_ref().err());
        let Ok(mut fir) = made else { return };
        fir.process(if col(f, 4) == "input" { &[] } else { &x }, &mut [])
    } else {
        direct_fir(&x, &k, head, &mut h)
    };
    if let Some(arg) = expected_error(col(f, 8)) {
        t.error_row();
        assert!(names(&result, arg), "{at}: got {result:?}");
        return;
    }
    assert_eq!(result, Ok(n), "{at}");
    let oracle = samples::<Complex<f64>>(col(f, 9), S::IS_COMPLEX);
    let factor = num(col(f, 10).strip_prefix("elem:").unwrap_or("0"));
    let scales = list(col(f, 11));
    let xr = samples::<S>(col(f, 12), S::IS_COMPLEX);
    assert_eq!((oracle.len(), xr.len(), scales.len()), (n, n, n), "{at}");
    for (values, track) in [(&*head, true), (xr.as_slice(), false)] {
        for ((y, o), s) in values.iter().zip(&oracle).zip(&scales) {
            let limit = if track { factor } else { 4.0 * factor };
            t.bounded((wide(y) - *o).abs(), unit::<S>(*s), limit, track, &at);
        }
    }
    t.x_row();
}

fn fir_run(f: &[&str], small: bool, t: &mut Tally) {
    by_type!(small, col(f, 2) == "c", fir_row(f, t));
}

/// The entry of `direct_fir`.
pub(super) fn stream() -> Vec<Entry> {
    both("direct_fir", DIRECT_FIR, fir_run)
}

fn nsr_row<S: Sample>(c: &[&str], t: &mut Tally) {
    let at = format!("wiener_nsr.tsv {}({})", col(c, 0), col(c, 1));
    let (y, k) = (
        samples::<S>(col(c, 4), S::IS_COMPLEX),
        samples::<S>(col(c, 5), S::IS_COMPLEX),
    );
    let param: Vec<S::Real> = list(col(c, 3)).into_iter().map(S::Real::from_f64).collect();
    let mut out = vec![S::ZERO; whole(col(c, 6))];
    let mut scratch = vec![Complex::ZERO; whole(col(c, 7))];
    let result: Result<Vec<f64>, Error> = if col(c, 0) == "wiener_deconvolve_nsr" {
        wiener_deconvolve_nsr(&y, &k, &param, &mut out, &mut scratch).map(|n| {
            assert_eq!(n, y.len());
            out.iter()
                .take(n)
                .flat_map(|s| {
                    let z = wide(s);
                    if S::IS_COMPLEX {
                        vec![z.re, z.im]
                    } else {
                        vec![z.re]
                    }
                })
                .collect()
        })
    } else {
        let snr = param.first().copied().unwrap_or(S::Real::ZERO);
        tikhonov_gcv(&y, &k, snr, &mut scratch).map(|v| vec![v.to_f64()])
    };
    if col(c, 8) != "-" {
        t.error_row();
        assert!(names(&result, col(c, 8)), "{at}: got {result:?}");
        return;
    }
    let actual = ok(result, &at);
    let (u, limit) = (unit::<S>(num(col(c, 11))), num(col(c, 10)));
    for (reference, factor) in [(col(c, 9), 1.0), (col(c, 12), 4.0)] {
        let expected = list(reference);
        assert_eq!(actual.len(), expected.len(), "{at}");
        let sq: f64 = actual
            .iter()
            .zip(&expected)
            .map(|(a, b)| (a - b).powi(2))
            .sum();
        t.bounded(sq.sqrt(), u, limit * factor, factor <= 1.0, &at);
    }
    if !list(col(c, 12)).is_empty() {
        t.x_row();
    }
}

fn nsr_run(f: &[&str], small: bool, t: &mut Tally) {
    by_type!(small, col(f, 2) == "c", nsr_row(f, t));
}

fn floats<S: Float>(text: &str) -> Vec<S> {
    list(text).into_iter().map(S::from_f64).collect()
}

fn rl_row<S: Float + Sample<Real = S>>(c: &[&str], t: &mut Tally) {
    let at = format!("richardson_lucy.tsv {}({})", col(c, 0), col(c, 1));
    let (y, k) = (floats::<S>(col(c, 3)), floats::<S>(col(c, 4)));
    let mut out = vec![<S as Float>::ZERO; whole(col(c, 5))];
    let mut scratch = vec![<S as Float>::ZERO; whole(col(c, 6))];
    let result = richardson_lucy(&y, &k, whole(col(c, 2)), &mut out, &mut scratch);
    if col(c, 7) != "-" {
        t.error_row();
        assert!(names(&result, col(c, 7)), "{at}: got {result:?}");
        return;
    }
    assert_eq!(result, Ok(y.len()), "{at}");
    let (u, limit) = (num(col(c, 10)), num(col(c, 9)));
    for (reference, factor) in [(col(c, 8), 1.0), (col(c, 11), 4.0)] {
        let expected = list(reference);
        let err = out
            .iter()
            .zip(&expected)
            .map(|(a, b)| (a.to_f64() - b).abs())
            .fold(0.0, f64::max);
        t.bounded(err, u, limit * factor, factor <= 1.0, &at);
    }
    if !list(col(c, 11)).is_empty() {
        t.x_row();
    }
}

fn rl_run(f: &[&str], small: bool, t: &mut Tally) {
    if small {
        rl_row::<f32>(f, t);
    } else {
        rl_row::<f64>(f, t);
    }
}

/// The entries of `wiener_deconvolve_nsr`, `tikhonov_gcv` and `richardson_lucy`.
pub(super) fn wiener() -> Vec<Entry> {
    let mut v = both("wiener_deconvolve_nsr", WIENER_NSR, nsr_run);
    v.extend(both("tikhonov_gcv", WIENER_NSR, nsr_run));
    let rl = [
        include_str!("../../tests/data/richardson_lucy.tsv"),
        include_str!("../../tests/data/richardson_lucy_f32.tsv"),
    ];
    v.extend(both("richardson_lucy", rl, rl_run));
    v
}
