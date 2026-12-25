//! Entries of the functions with real `f64` rows (and `f32` where the test replays them).

use ricemath_conv::Float;
use ricemath_conv::baseline::{
    baseline_asls, baseline_asls_work_len, baseline_blank, baseline_polynomial, baseline_two_ranges,
};
use ricemath_conv::peaks::{
    Peak, PeakLimits, find_peaks, find_peaks_work_len, noise_std, peak_area, peak_area_baseline,
    peak_resolution, peak_snr,
};
use ricemath_conv::resample::{
    kaiser_filter_len, kaiser_lowpass, resample_fourier, resample_poly, resample_poly_kaiser,
    upfirdn,
};
use ricemath_conv::smoothing::{
    Edge, GaussianSpec, SavgolSpec, gaussian_filter_1d, gaussian_filter_2d, gaussian_filter_3d,
    gaussian_kernel_len, savgol_coeffs, savgol_coeffs_work_len, savgol_filter,
    savgol_filter_work_len,
};

use super::{Entry, Tally, col, list, named, num, ok, whole};

const BASELINE: &str = include_str!("../../tests/data/baseline.tsv");
const PEAKS: &str = include_str!("../../tests/data/peaks.tsv");
const RESAMPLE: &str = include_str!("../../tests/data/resample.tsv");
const SMOOTHING: &str = include_str!("../../tests/data/smoothing.tsv");

/// Runs `body` on each row of `name` in `text`; the entry is `f64`.
fn run(text: &'static str, name: &'static str, body: impl Fn(&[&str], &mut Tally)) -> Entry {
    let mut t = Tally::default();
    for r in named(text, name) {
        t.row();
        body(&r, &mut t);
    }
    assert!(t.0.rows > 0, "no rows of {name}");
    (name, "f64", t.0)
}

fn at(r: &[&str]) -> String {
    format!("{}({})", col(r, 0), col(r, 1))
}

fn param(r: &[&str], i: usize) -> f64 {
    num(col(r, 2 + i))
}

/// The entries of the baseline functions.
pub(super) fn baseline() -> Vec<Entry> {
    let two = run(BASELINE, "baseline_two_ranges", |r, t| {
        let (x, y, want) = (list(col(r, 6)), list(col(r, 7)), list(col(r, 8)));
        let (mut b, mut c) = (vec![0.0; x.len()], vec![0.0; x.len()]);
        let (left, right) = ([param(r, 0), param(r, 1)], [param(r, 2), param(r, 3)]);
        let n = baseline_two_ranges(&x, &y, left, right, &mut b, &mut c);
        assert_eq!(n, Ok(x.len()), "{}", at(r));
        t.close(&b, &want, 1e-12, &at(r));
    });
    let poly = run(BASELINE, "baseline_polynomial", |r, t| {
        let (x, y, want) = (list(col(r, 6)), list(col(r, 7)), list(col(r, 8)));
        let (mut b, mut c) = (vec![0.0; x.len()], vec![0.0; x.len()]);
        let n = baseline_polynomial(&x, &y, whole(col(r, 2)), whole(col(r, 3)), &mut b, &mut c);
        assert_eq!(n, Ok(x.len()), "{}", at(r));
        t.close(&b, &want, 1e-8, &at(r));
    });
    let asls = run(BASELINE, "baseline_asls", |r, t| {
        let (y, want) = (list(col(r, 7)), list(col(r, 8)));
        let (mut b, mut c) = (vec![0.0; y.len()], vec![0.0; y.len()]);
        let mut w = vec![0.0; ok(baseline_asls_work_len(y.len()), &at(r))];
        let (lambda, p, tol) = (param(r, 0), param(r, 1), param(r, 3));
        let it = baseline_asls(&y, lambda, p, whole(col(r, 4)), tol, &mut b, &mut c, &mut w);
        assert!((2..200).contains(&ok(it, &at(r))), "{}: iterations", at(r));
        t.close(&b, &want, 1e-8, &at(r));
    });
    let blank = run(BASELINE, "baseline_blank", |r, t| {
        let (blank, y, want) = (list(col(r, 6)), list(col(r, 7)), list(col(r, 8)));
        let (mut b, mut c) = (vec![0.0; y.len()], vec![0.0; y.len()]);
        ok(
            baseline_blank(&y, &blank, param(r, 0), &mut b, &mut c),
            &at(r),
        );
        t.close(&c, &want, 1e-12, &at(r));
    });
    vec![two, poly, asls, blank]
}

fn limits(r: &[&str]) -> PeakLimits<f64> {
    let some = |v: f64| if v.is_nan() { None } else { Some(v) };
    PeakLimits {
        min_height: some(param(r, 3)),
        min_prominence: some(param(r, 1)),
        min_distance: some(param(r, 2)),
        min_width: None,
        width_fraction: param(r, 0),
    }
}

fn index_value(i: usize) -> f64 {
    f64::from(ok(u32::try_from(i), "index"))
}

/// The table rows: index, bases and count are exact, the values are near.
fn peak_table(r: &[&str], found: &[Peak<f64>], want: &[f64], t: &mut Tally) {
    assert_eq!(found.len() * 10, want.len(), "{} count", at(r));
    for (p, w) in found.iter().zip(want.chunks(10)) {
        let g = |i: usize| w.get(i).copied().unwrap_or(f64::NAN);
        let exact = [(p.index, 0), (p.left_base, 5), (p.right_base, 6)];
        for (got, i) in exact {
            assert!((index_value(got) - g(i)).abs() < 0.5, "{} index", at(r));
        }
        let vals = [
            p.position,
            p.height,
            p.fit_height,
            p.prominence,
            p.width,
            p.left_x,
            p.right_x,
        ];
        for (v, i) in vals.iter().zip([1, 2, 3, 4, 7, 8, 9]) {
            t.near(*v, g(i), 1e-12, &at(r));
        }
    }
}

fn peak_row(r: &[&str], t: &mut Tally) {
    let (x, y, want) = (list(col(r, 6)), list(col(r, 7)), list(col(r, 8)));
    let mut peaks = vec![Peak::default(); x.len()];
    let mut work = vec![0_usize; ok(find_peaks_work_len(x.len()), &at(r))];
    let lim = if col(r, 1) == "gauss" {
        PeakLimits::default()
    } else {
        limits(r)
    };
    let n = ok(find_peaks(&x, &y, &lim, &mut peaks, &mut work), &at(r));
    peaks.truncate(n);
    if col(r, 1) != "gauss" {
        peak_table(r, &peaks, &want, t);
        return;
    }
    let (p, g) = (peaks.first().copied().unwrap_or_default(), |i: usize| {
        want.get(i).copied().unwrap_or(f64::NAN)
    });
    t.seen((p.position - g(0)).abs(), 1e-4, 1.0, &at(r));
    t.seen((p.fit_height - g(1)).abs(), 1e-5, 1.0, &at(r));
    t.seen((p.width - g(2)).abs(), 3e-3, 1.0, &at(r));
    let (lo, hi) = (
        x.first().copied().unwrap_or(0.0),
        x.last().copied().unwrap_or(0.0),
    );
    t.seen(
        (ok(peak_area(&x, &y, lo, hi), &at(r)) - g(3)).abs(),
        1e-8,
        1.0,
        &at(r),
    );
}

/// The entries of the peak functions.
pub(super) fn peaks() -> Vec<Entry> {
    let find = run(PEAKS, "find_peaks", peak_row);
    let area = run(PEAKS, "peak_area", |r, t| {
        let (x, y) = (list(col(r, 6)), list(col(r, 7)));
        let got = ok(peak_area(&x, &y, param(r, 0), param(r, 1)), &at(r));
        t.near(
            got,
            list(col(r, 8)).first().copied().unwrap_or(f64::NAN),
            1e-12,
            &at(r),
        );
    });
    let base = run(PEAKS, "peak_area_baseline", |r, t| {
        let (x, y) = (list(col(r, 6)), list(col(r, 7)));
        let got = ok(peak_area_baseline(&x, &y, param(r, 0), param(r, 1)), &at(r));
        t.near(
            got,
            list(col(r, 8)).first().copied().unwrap_or(f64::NAN),
            1e-12,
            &at(r),
        );
    });
    let res = run(PEAKS, "peak_resolution", |r, t| {
        let peak = |x: f64, w: f64| Peak {
            position: x,
            width: w,
            ..Peak::default()
        };
        let got = peak_resolution(
            &peak(param(r, 0), param(r, 1)),
            &peak(param(r, 2), param(r, 3)),
        );
        t.near(
            ok(got, &at(r)),
            list(col(r, 8)).first().copied().unwrap_or(f64::NAN),
            1e-12,
            &at(r),
        );
    });
    let noise = run(PEAKS, "noise_std", |r, t| {
        let got = ok(noise_std(&list(col(r, 7))), &at(r));
        t.near(
            got,
            list(col(r, 8)).first().copied().unwrap_or(f64::NAN),
            1e-12,
            &at(r),
        );
    });
    let snr = run(PEAKS, "peak_snr", |r, t| {
        let p = Peak {
            prominence: param(r, 0),
            ..Peak::default()
        };
        let got = ok(peak_snr(&p, param(r, 1)), &at(r));
        t.near(
            got,
            list(col(r, 8)).first().copied().unwrap_or(f64::NAN),
            1e-12,
            &at(r),
        );
    });
    vec![find, noise, area, base, res, snr]
}

fn pair(r: &[&str]) -> (usize, usize) {
    (whole(col(r, 2)), whole(col(r, 3)))
}

/// The entries of the resampling functions.
pub(super) fn resample() -> Vec<Entry> {
    let kaiser = run(RESAMPLE, "kaiser_lowpass", |r, t| {
        let (half, beta) = col(r, 4).split_once(',').unwrap_or(("1", "0"));
        let e = list(col(r, 7));
        let mut h = vec![0.0; e.len()];
        let (up, down) = pair(r);
        let n = kaiser_lowpass(up, down, whole(half), num(beta), &mut h);
        assert_eq!(n, Ok(e.len()), "{}", at(r));
        t.close(&h, &e, 1e-14, &at(r));
    });
    let fourier = run(RESAMPLE, "resample_fourier", |r, t| {
        let (x, e, scale) = (list(col(r, 5)), list(col(r, 7)), num(col(r, 8)));
        let mut out = vec![0.0; e.len()];
        assert_eq!(resample_fourier(&x, &mut out), Ok(e.len()), "{}", at(r));
        t.close(&out, &e, 1e-13 * scale.max(1.0), &at(r));
    });
    let poly = run(RESAMPLE, "resample_poly", |r, t| {
        let (x, h, e) = (list(col(r, 5)), list(col(r, 6)), list(col(r, 7)));
        let mut out = vec![0.0; e.len()];
        let (up, down) = pair(r);
        ok(resample_poly(&x, up, down, &h, &mut out), &at(r));
        t.close(&out, &e, 1e-13 * num(col(r, 8)), &at(r));
    });
    let poly_k = run(RESAMPLE, "resample_poly_kaiser", |r, t| {
        let (half, beta) = col(r, 4).split_once(',').unwrap_or(("1", "0"));
        let (x, e, scale) = (list(col(r, 5)), list(col(r, 7)), num(col(r, 8)));
        let (up, down) = pair(r);
        let mut out = vec![0.0; e.len()];
        let mut filter = vec![0.0; ok(kaiser_filter_len(up, down, whole(half)), &at(r))];
        let n = resample_poly_kaiser(&x, up, down, whole(half), num(beta), &mut out, &mut filter);
        assert_eq!(n, Ok(e.len()), "{}", at(r));
        t.close(&out, &e, 1e-13 * scale, &at(r));
    });
    let mut v = vec![kaiser, fourier, poly, poly_k];
    v.extend(upfirdn_entries());
    v
}

/// `upfirdn` equals the exact long way, bit for bit, in `f64` and in `f32`.
fn upfirdn_entries() -> Vec<Entry> {
    let mut t64 = Tally::default();
    let mut t32 = Tally::default();
    for r in named(RESAMPLE, "upfirdn") {
        let (up, down) = pair(&r);
        let (x, h, e) = (list(col(&r, 5)), list(col(&r, 6)), list(col(&r, 7)));
        let mut out = vec![0.0; e.len()];
        assert_eq!(
            upfirdn(&x, &h, up, down, &mut out),
            Ok(e.len()),
            "{}",
            at(&r)
        );
        assert!(
            out.iter().zip(&e).all(|(a, b)| a.to_bits() == b.to_bits()),
            "{}",
            at(&r)
        );
        let narrow = |v: &[f64]| v.iter().map(|a| f32::from_f64(*a)).collect::<Vec<f32>>();
        let mut o32 = vec![0.0_f32; e.len()];
        ok(
            upfirdn(&narrow(&x), &narrow(&h), up, down, &mut o32),
            &at(&r),
        );
        assert!(
            o32.iter()
                .zip(&e)
                .all(|(a, b)| f64::from(*a).to_bits() == b.to_bits()),
            "{}",
            at(&r)
        );
        t64.row();
        t32.row();
    }
    vec![("upfirdn", "f64", t64.0), ("upfirdn", "f32", t32.0)]
}

fn edge(name: &str) -> Edge {
    match name {
        "reflect" => Edge::Reflect,
        "nearest" => Edge::Nearest,
        "constant" => Edge::Constant,
        _ => Edge::Periodic,
    }
}

fn savgol_spec(r: &[&str]) -> SavgolSpec<f64> {
    SavgolSpec {
        window: whole(col(r, 2)),
        degree: whole(col(r, 3)),
        deriv: whole(col(r, 4)),
        delta: num(col(r, 5)),
    }
}

fn savgol_filter_row(r: &[&str], t64: &mut Tally, t32: &mut Tally) {
    let spec = savgol_spec(r);
    let (x, e) = (list(col(r, 7)), list(col(r, 9)));
    let mut out = vec![0.0; x.len()];
    let mut work = vec![0.0; ok(savgol_filter_work_len(spec.window, spec.degree), &at(r))];
    let n = savgol_filter(&x, &spec, edge(col(r, 6)), 0.0, &mut out, &mut work);
    assert_eq!(n, Ok(x.len()), "{}", at(r));
    t64.close(&out, &e, 1e-12, &at(r));
    let x32: Vec<f32> = x.iter().map(|v| f32::from_f64(*v)).collect();
    let s32 = SavgolSpec {
        window: spec.window,
        degree: spec.degree,
        deriv: spec.deriv,
        delta: f32::from_f64(spec.delta),
    };
    let (mut o32, mut work) = (vec![0.0_f32; x.len()], vec![0.0; 64]);
    ok(
        savgol_filter(&x32, &s32, edge(col(r, 6)), 0.0, &mut o32, &mut work),
        &at(r),
    );
    let wide: Vec<f64> = o32.iter().map(|v| f64::from(*v)).collect();
    t32.close(&wide, &e, 1e-4, &at(r));
}

fn savgol_entries() -> Vec<Entry> {
    let (mut c64, mut c32) = (Tally::default(), Tally::default());
    for r in named(SMOOTHING, "savgol_coeffs") {
        let spec = savgol_spec(&r);
        let e = list(col(&r, 9));
        let mut work = vec![0.0; ok(savgol_coeffs_work_len(spec.window, spec.degree), &at(&r))];
        let mut got = vec![0.0; spec.window];
        let n = savgol_coeffs(
            spec.window,
            spec.degree,
            spec.deriv,
            spec.delta,
            &mut got,
            &mut work,
        );
        assert_eq!(n, Ok(spec.window), "{}", at(&r));
        c64.row();
        c64.close(&got, &e, 1e-13, &at(&r));
        let mut g32 = vec![0.0_f32; spec.window];
        let d32 = f32::from_f64(spec.delta);
        ok(
            savgol_coeffs(
                spec.window,
                spec.degree,
                spec.deriv,
                d32,
                &mut g32,
                &mut work,
            ),
            &at(&r),
        );
        let wide: Vec<f64> = g32.iter().map(|v| f64::from(*v)).collect();
        c32.row();
        c32.close(&wide, &e, 1e-5, &at(&r));
    }
    let (mut f64t, mut f32t) = (Tally::default(), Tally::default());
    for r in named(SMOOTHING, "savgol_filter") {
        f64t.row();
        f32t.row();
        savgol_filter_row(&r, &mut f64t, &mut f32t);
    }
    vec![
        ("savgol_coeffs", "f64", c64.0),
        ("savgol_coeffs", "f32", c32.0),
        ("savgol_filter", "f64", f64t.0),
        ("savgol_filter", "f32", f32t.0),
    ]
}

fn nd_row(r: &[&str], t: &mut Tally) {
    let parts: Vec<&str> = col(r, 8).split('|').collect();
    let part = |i: usize| parts.get(i).copied().unwrap_or("-");
    let shape: Vec<usize> = part(0).split(',').map(whole).collect();
    let (sigma, order) = (
        list(part(1)),
        part(2).split(',').map(whole).collect::<Vec<_>>(),
    );
    let truncate = num(part(3));
    let x = list(col(r, 7));
    let (mut k, mut work, mut out) = (vec![0.0; 32], vec![0.0; x.len()], vec![0.0; x.len()]);
    let e = edge(col(r, 6));
    let result = if let ([s0, s1], [o0, o1], [a, b]) =
        (sigma.as_slice(), order.as_slice(), shape.as_slice())
    {
        let spec = GaussianSpec {
            sigma: [*s0, *s1],
            order: [*o0, *o1],
            truncate,
        };
        gaussian_filter_2d(&x, [*a, *b], &spec, e, 0.0, &mut k, &mut work, &mut out)
    } else if let ([s0, s1, s2], [o0, o1, o2], [a, b, c]) =
        (sigma.as_slice(), order.as_slice(), shape.as_slice())
    {
        let spec = GaussianSpec {
            sigma: [*s0, *s1, *s2],
            order: [*o0, *o1, *o2],
            truncate,
        };
        gaussian_filter_3d(&x, [*a, *b, *c], &spec, e, 0.0, &mut k, &mut work, &mut out)
    } else {
        panic_free_stop(&at(r))
    };
    ok(result, &at(r));
    t.close(&out, &list(col(r, 9)), 1e-13, &at(r));
}

/// Stops the run for a row with an unknown shape.
fn panic_free_stop(_at: &str) -> Result<usize, ricemath_conv::Error> {
    Err(ricemath_conv::Error::InvalidInput {
        name: "shape",
        reason: "the row must have 2 or 3 axes",
    })
}

/// The entries of the smoothing functions.
pub(super) fn smoothing() -> Vec<Entry> {
    let mut v = savgol_entries();
    v.push(run(SMOOTHING, "gaussian_filter_1d", |r, t| {
        let (sigma, truncate) = (param(r, 0), param(r, 2));
        let x = list(col(r, 7));
        let mut k = vec![0.0; ok(gaussian_kernel_len(sigma, truncate), &at(r))];
        let mut out = vec![0.0; x.len()];
        let n = gaussian_filter_1d(
            &x,
            sigma,
            whole(col(r, 3)),
            truncate,
            edge(col(r, 6)),
            0.0,
            &mut k,
            &mut out,
        );
        assert_eq!(n, Ok(x.len()), "{}", at(r));
        t.close(&out, &list(col(r, 9)), 1e-13, &at(r));
    }));
    v.push(run(SMOOTHING, "gaussian_filter_2d", nd_row));
    v.push(run(SMOOTHING, "gaussian_filter_3d", nd_row));
    v
}
