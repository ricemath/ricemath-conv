//! Peak finding and areas: reference values from `tools/oracle/gen_peaks.py` (exact tables, a
//! Gaussian with closed forms), the stated results of the edge cases, the first-order
//! uncertainties against a perturbation of each sample, and one invalid input for each limited
//! argument. Each test follows a Given / When / Then comment.
use ricemath_conv::peaks::{
    Peak, PeakLimits, find_peaks, find_peaks_work_len, noise_std, peak_area, peak_area_baseline,
    peak_area_baseline_u, peak_area_u, peak_resolution, peak_resolution_u, peak_snr, peak_snr_u,
};
use ricemath_conv::{Error, Float};

fn list(text: &str) -> Vec<f64> {
    if text.is_empty() {
        return Vec::new();
    }
    text.split(',').map(|v| v.parse().unwrap()).collect()
}

fn rows(name: &str) -> Vec<Vec<String>> {
    include_str!("data/peaks.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>())
        .filter(|c| c[0] == name)
        .collect()
}

fn param(r: &[String], i: usize) -> f64 {
    r[2 + i].parse().unwrap()
}

fn idx(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

fn some(v: f64) -> Option<f64> {
    if v.is_nan() { None } else { Some(v) }
}

fn invalid<T: core::fmt::Debug>(r: Result<T, Error>, arg: &str) {
    match r {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, arg),
        other => panic!("expected InvalidInput {arg}, got {other:?}"),
    }
}

fn near(a: f64, b: f64, tol: f64, what: &str) {
    assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{what}: {a} vs {b}");
}

fn find(x: &[f64], y: &[f64], lim: &PeakLimits<f64>) -> Result<Vec<Peak<f64>>, Error> {
    let mut peaks = vec![Peak::default(); x.len()];
    let mut work = vec![0_usize; find_peaks_work_len(x.len()).unwrap()];
    let n = find_peaks(x, y, lim, &mut peaks, &mut work)?;
    peaks.truncate(n);
    Ok(peaks)
}

fn limits(r: &[String]) -> PeakLimits<f64> {
    PeakLimits {
        min_height: some(param(r, 3)),
        min_prominence: some(param(r, 1)),
        min_distance: some(param(r, 2)),
        min_width: None,
        width_fraction: param(r, 0),
    }
}

// Given exact tables (triangle, parabola, a multi-peak curve on an uneven axis with a flat top,
// two equal peaks, a peak at the edge, a flat curve), when peaks are found, then index, bases and
// count are exact and position, heights, prominence, width within 1e-12.
#[test]
fn tables_agree_with_exact_references() {
    let all: Vec<_> = rows("find_peaks")
        .into_iter()
        .filter(|r| r[1] != "gauss")
        .collect();
    assert_eq!(all.len(), 11);
    for r in &all {
        let (x, y, want) = (list(&r[6]), list(&r[7]), list(&r[8]));
        let got = find(&x, &y, &limits(r)).unwrap();
        assert_eq!(got.len() * 10, want.len(), "{} count", r[1]);
        for (p, w) in got.iter().zip(want.chunks(10)) {
            let what = format!("{} peak {}", r[1], p.index);
            assert_eq!(idx(p.index), w[0], "{what}");
            assert_eq!(idx(p.left_base), w[5], "{what} left base");
            assert_eq!(idx(p.right_base), w[6], "{what} right base");
            let vals = [
                p.position,
                p.height,
                p.fit_height,
                p.prominence,
                p.width,
                p.left_x,
                p.right_x,
            ];
            for (v, e) in vals.iter().zip([w[1], w[2], w[3], w[4], w[7], w[8], w[9]]) {
                near(*v, e, 1e-12, &what);
            }
        }
    }
}

// Given a triangle and a parabola with the top on a sample, when measured, then the values are the
// exact ones (position 4, height 4, width 4 at half height).
#[test]
fn triangle_and_parabola_values() {
    let tri = rows("find_peaks")
        .into_iter()
        .find(|r| r[1] == "triangle")
        .unwrap();
    let (x, y) = (list(&tri[6]), list(&tri[7]));
    let p = find(&x, &y, &PeakLimits::default()).unwrap()[0];
    assert_eq!(
        (p.index, p.position, p.height, p.prominence, p.width),
        (4, 4.0, 4.0, 4.0, 4.0)
    );
    let area = peak_area(&x, &y, 0.0, 8.0).unwrap();
    near(area, 16.0, 1e-15, "triangle area");
    let par = rows("find_peaks")
        .into_iter()
        .find(|r| r[1] == "parabola")
        .unwrap();
    let q = find(&list(&par[6]), &list(&par[7]), &PeakLimits::default()).unwrap()[0];
    near(q.position, 3.0, 1e-14, "parabola position");
    near(q.fit_height, 10.0, 1e-14, "parabola height");
}

// Given a Gaussian sampled with step 0.1 and the top between samples, when measured, then position,
// height, width at half height and area agree with the closed forms within the stated sampling error.
#[test]
fn gaussian_agrees_with_closed_forms() {
    let r = &rows("find_peaks")
        .into_iter()
        .find(|r| r[1] == "gauss")
        .unwrap();
    let (x, y, want) = (list(&r[6]), list(&r[7]), list(&r[8]));
    let p = find(&x, &y, &PeakLimits::default()).unwrap()[0];
    assert!(
        (p.position - want[0]).abs() < 1e-4,
        "position {}",
        p.position
    );
    assert!(
        (p.fit_height - want[1]).abs() < 1e-5,
        "height {}",
        p.fit_height
    );
    assert!((p.width - want[2]).abs() < 3e-3, "width {}", p.width);
    let area = peak_area(&x, &y, x[0], x[x.len() - 1]).unwrap();
    assert!((area - want[3]).abs() < 1e-8, "area {area} vs {}", want[3]);
}

// Given the exact area rows with sample limits and with limits between samples, when the area is
// taken with and without the local baseline, then it agrees within 1e-12.
#[test]
fn areas_agree_with_exact_references() {
    for name in ["peak_area", "peak_area_baseline"] {
        let all = rows(name);
        assert_eq!(all.len(), 4);
        for r in &all {
            let (x, y, want) = (list(&r[6]), list(&r[7]), list(&r[8])[0]);
            let (lo, hi) = (param(r, 0), param(r, 1));
            let got = if name == "peak_area" {
                peak_area(&x, &y, lo, hi)
            } else {
                peak_area_baseline(&x, &y, lo, hi)
            };
            near(got.unwrap(), want, 1e-12, &r[1]);
        }
    }
    for name in ["peak_area_u", "peak_area_baseline_u"] {
        let all = rows(name);
        assert_eq!(all.len(), 4);
        for r in &all {
            let (x, y, want) = (list(&r[6]), list(&r[7]), list(&r[8]));
            let (lo, hi, sd) = (param(r, 0), param(r, 1), [param(r, 2)]);
            let (a, s) = if name == "peak_area_u" {
                peak_area_u(&x, &y, &sd, lo, hi)
            } else {
                peak_area_baseline_u(&x, &y, &sd, lo, hi)
            }
            .unwrap();
            near(a, want[0], 1e-12, &r[1]);
            near(s, want[1], 1e-12, &r[1]);
        }
    }
}

// Given the reference rows of the work length, resolution, noise and ratio, when the functions run,
// then they agree with the exact values within 1e-12.
#[test]
fn formula_rows_agree() {
    for r in rows("find_peaks_work_len") {
        assert_eq!(
            idx(find_peaks_work_len(r[2].split('.').next().unwrap().parse().unwrap()).unwrap()),
            list(&r[8])[0]
        );
    }
    let peak = |x: f64, w: f64| Peak {
        position: x,
        width: w,
        ..Peak::default()
    };
    for r in rows("peak_resolution") {
        let (a, b) = (
            peak(param(&r, 0), param(&r, 1)),
            peak(param(&r, 2), param(&r, 3)),
        );
        near(
            peak_resolution(&a, &b).unwrap(),
            list(&r[8])[0],
            1e-12,
            &r[1],
        );
    }
    for r in rows("peak_resolution_u") {
        let (a, b) = (
            peak(param(&r, 0), param(&r, 1)),
            peak(param(&r, 2), param(&r, 3)),
        );
        let (sp, sw) = (list(&r[6]), list(&r[7]));
        let (v, s) = peak_resolution_u(&a, &b, [sp[0], sp[1]], [sw[0], sw[1]]).unwrap();
        near(v, list(&r[8])[0], 1e-12, &r[1]);
        near(s, list(&r[8])[1], 1e-12, &r[1]);
    }
    for r in rows("noise_std") {
        near(
            noise_std(&list(&r[7])).unwrap(),
            list(&r[8])[0],
            1e-12,
            &r[1],
        );
    }
    for r in rows("peak_snr") {
        let p = Peak {
            prominence: param(&r, 0),
            ..Peak::default()
        };
        near(
            peak_snr(&p, param(&r, 1)).unwrap(),
            list(&r[8])[0],
            1e-12,
            &r[1],
        );
    }
    for r in rows("peak_snr_u") {
        let p = Peak {
            prominence: param(&r, 0),
            ..Peak::default()
        };
        let (v, s) = peak_snr_u(&p, param(&r, 1), param(&r, 2), param(&r, 3)).unwrap();
        near(v, list(&r[8])[0], 1e-12, &r[1]);
        near(s, list(&r[8])[1], 1e-12, &r[1]);
    }
}

// Given a flat curve, a curve with NaN, a peak at the edge and two equal peaks, when peaks are found,
// then: no peak; an error that writes nothing; the edge sample is not a peak; both equal peaks are kept.
#[test]
fn stated_edge_results() {
    let x: Vec<f64> = (0..6).map(f64::from).collect();
    assert_eq!(
        find(&x, &[2.0; 6], &PeakLimits::default()).unwrap().len(),
        0
    );
    let mut bad = [0.0, 1.0, 3.0, 1.0, 0.0, 0.0];
    bad[2] = f64::NAN;
    let mut peaks = [Peak::<f64>::default(); 6];
    let mut work = [0_usize; 12];
    invalid(
        find_peaks(&x, &bad, &PeakLimits::default(), &mut peaks, &mut work),
        "y",
    );
    assert_eq!(peaks[0], Peak::default());
    let edge = find(&x, &[5.0, 3.0, 1.0, 0.0, 1.0, 2.0], &PeakLimits::default()).unwrap();
    assert_eq!(edge.len(), 0);
    let twin: Vec<f64> = (0..9).map(f64::from).collect();
    let two = find(
        &twin,
        &[0.0, 2.0, 5.0, 2.0, 0.0, 2.0, 5.0, 2.0, 0.0],
        &PeakLimits::default(),
    )
    .unwrap();
    assert_eq!(two.iter().map(|p| p.index).collect::<Vec<_>>(), [2, 6]);
}

// Given a flat top of three samples, when found, then it is one peak at the lower middle sample and
// its position is the middle of the flat top.
#[test]
fn flat_top_is_one_peak() {
    let x = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0];
    let y = [0.0, 3.0, 3.0, 3.0, 3.0, 0.0];
    let p = find(&x, &y, &PeakLimits::default()).unwrap();
    assert_eq!(p.len(), 1);
    assert_eq!((p[0].index, p[0].position, p[0].fit_height), (2, 2.5, 3.0));
}

// Given the limits, when a peak is below one of them, then it is dropped (and a close pair keeps
// the higher peak).
#[test]
fn limits_drop_peaks() {
    let x: Vec<f64> = (0..9).map(f64::from).collect();
    let y = [0.0, 4.0, 0.0, 2.0, 0.0, 5.0, 0.0, 1.0, 0.0];
    let count = |lim: PeakLimits<f64>| find(&x, &y, &lim).unwrap().len();
    assert_eq!(count(PeakLimits::default()), 4);
    assert_eq!(
        count(PeakLimits {
            min_height: Some(2.0),
            ..PeakLimits::default()
        }),
        3
    );
    assert_eq!(
        count(PeakLimits {
            min_prominence: Some(4.5),
            ..PeakLimits::default()
        }),
        1
    );
    assert_eq!(
        count(PeakLimits {
            min_width: Some(1.0),
            ..PeakLimits::default()
        }),
        4
    );
    assert_eq!(
        count(PeakLimits {
            min_width: Some(1.5),
            ..PeakLimits::default()
        }),
        0
    );
    let near2 = find(
        &x,
        &y,
        &PeakLimits {
            min_distance: Some(3.0),
            ..PeakLimits::default()
        },
    )
    .unwrap();
    assert_eq!(near2.iter().map(|p| p.index).collect::<Vec<_>>(), [1, 5]);
}

// Given one invalid value for each limited argument, when the function runs, then the error names it.
#[test]
fn invalid_arguments() {
    let (x, y) = ([0.0_f64, 1.0, 2.0, 3.0], [0.0, 2.0, 0.0, 1.0]);
    let mut peaks = [Peak::<f64>::default(); 4];
    let mut work = [0_usize; 8];
    let mut run = |x: &[f64], y: &[f64], lim: &PeakLimits<f64>, w: usize| {
        find_peaks(x, y, lim, &mut peaks, &mut work[..w])
    };
    let ok = PeakLimits::<f64>::default();
    invalid(run(&[], &[], &ok, 8), "x");
    invalid(run(&[0.0, 0.0, 1.0, 2.0], &y, &ok, 8), "x");
    invalid(run(&x, &y[..3], &ok, 8), "y");
    invalid(
        run(
            &x,
            &y,
            &PeakLimits {
                min_height: Some(f64::NAN),
                ..ok
            },
            8,
        ),
        "min_height",
    );
    invalid(
        run(
            &x,
            &y,
            &PeakLimits {
                min_prominence: Some(-1.0),
                ..ok
            },
            8,
        ),
        "min_prominence",
    );
    invalid(
        run(
            &x,
            &y,
            &PeakLimits {
                min_distance: Some(-1.0),
                ..ok
            },
            8,
        ),
        "min_distance",
    );
    invalid(
        run(
            &x,
            &y,
            &PeakLimits {
                min_width: Some(f64::INFINITY),
                ..ok
            },
            8,
        ),
        "min_width",
    );
    for f in [0.0, 1.5, f64::NAN] {
        invalid(
            run(
                &x,
                &y,
                &PeakLimits {
                    width_fraction: f,
                    ..ok
                },
                8,
            ),
            "width_fraction",
        );
    }
    invalid(run(&x, &y, &ok, 7), "work");
    let mut none: [Peak<f64>; 0] = [];
    invalid(find_peaks(&x, &y, &ok, &mut none, &mut work), "peaks");
}

// Given one invalid value for each limited argument of the area, noise and ratio functions, when
// they run, then the error names the argument.
#[test]
fn invalid_area_and_noise_arguments() {
    assert!(matches!(
        find_peaks_work_len(usize::MAX),
        Err(Error::NoValue { .. })
    ));
    let (x, y) = ([0.0_f64, 1.0, 2.0], [0.0, 2.0, 0.0]);
    invalid(peak_area(&x, &y, -0.5, 1.0), "lo");
    invalid(peak_area(&x, &y, 1.0, 1.0), "lo");
    invalid(peak_area(&x, &y, 0.0, 2.5), "hi");
    invalid(peak_area(&x, &[0.0, f64::NAN, 0.0], 0.0, 2.0), "y");
    invalid(peak_area_baseline(&x, &y, f64::NAN, 2.0), "lo");
    invalid(peak_area_u(&x, &y, &[1.0, 1.0], 0.0, 2.0), "std_y");
    invalid(peak_area_u(&x, &y, &[-1.0], 0.0, 2.0), "std_y");
    invalid(peak_area_baseline_u(&x, &y, &[f64::NAN], 0.0, 2.0), "std_y");
    invalid(noise_std(&[1.0_f64]), "y");
    invalid(noise_std(&[1.0_f64, f64::NAN]), "y");
    let p = Peak::<f64> {
        prominence: 1.0,
        ..Peak::default()
    };
    for noise in [0.0, -1.0, f64::NAN] {
        invalid(peak_snr(&p, noise), "noise");
    }
    invalid(peak_snr_u(&p, 1.0, -1.0, 0.0), "std_prominence");
    invalid(peak_snr_u(&p, 1.0, 0.0, f64::NAN), "std_noise");
    invalid(peak_resolution(&p, &p), "a");
}

// Given two peaks with positions and widths, when the resolution and the signal-to-noise ratio are
// taken, then they equal the definitions and the uncertainties equal the first-order rule.
#[test]
fn resolution_and_snr() {
    let (mut a, mut b) = (Peak::<f64>::default(), Peak::<f64>::default());
    (a.position, a.width, b.position, b.width) = (1.0, 2.0, 7.0, 4.0);
    assert_eq!(peak_resolution(&a, &b), Ok(2.0));
    assert_eq!(peak_resolution(&b, &a), Ok(2.0));
    let (r, s) = peak_resolution_u(&a, &b, [0.1, 0.2], [0.3, 0.4]).unwrap();
    assert_eq!(r, 2.0);
    let w = 6.0_f64;
    let expect = ((2.0 / w).powi(2) * (0.01 + 0.04) + (r / w).powi(2) * (0.09 + 0.16)).sqrt();
    near(s, expect, 1e-14, "resolution std");
    a.prominence = 9.0;
    assert_eq!(peak_snr(&a, 3.0), Ok(3.0));
    let (q, sq) = peak_snr_u(&a, 3.0, 0.6, 0.3).unwrap();
    assert_eq!(q, 3.0);
    near(
        sq,
        (0.2_f64.powi(2) + 0.3_f64.powi(2)).sqrt(),
        1e-14,
        "snr std",
    );
    assert_eq!(
        noise_std(&[1.0_f64, 2.0, 3.0, 4.0]),
        Ok((5.0_f64 / 3.0).sqrt())
    );
}

// Given an area with limits between samples, when the standard deviation is taken, then it equals the
// root of the sum of squares of the change of the area for a unit change of each sample times its std.
#[test]
fn area_uncertainty_matches_perturbation() {
    let r = rows("peak_area")
        .into_iter()
        .find(|r| r[1] == "a1")
        .unwrap();
    let (x, y) = (list(&r[6]), list(&r[7]));
    let (lo, hi) = (param(&r, 0), param(&r, 1));
    let std: Vec<f64> = (0..x.len()).map(|i| 0.1 + 0.01 * idx(i)).collect();
    for base in [false, true] {
        let f = |y: &[f64]| {
            if base {
                peak_area_baseline(&x, y, lo, hi)
            } else {
                peak_area(&x, y, lo, hi)
            }
            .unwrap()
        };
        let mut var = 0.0;
        for k in 0..x.len() {
            let mut y2 = y.clone();
            y2[k] += 1.0;
            var += ((f(&y2) - f(&y)) * std[k]).powi(2);
        }
        let (a, s) = if base {
            peak_area_baseline_u(&x, &y, &std, lo, hi).unwrap()
        } else {
            peak_area_u(&x, &y, &std, lo, hi).unwrap()
        };
        near(a, f(&y), 1e-15, "area");
        near(s, var.sqrt(), 1e-9, "area std");
        let (_, one) = peak_area_u(&x, &y, &[0.5], lo, hi).unwrap();
        assert!(one > 0.0);
    }
}

// Given f32 samples, when peaks are found, then they follow the f64 result within 1e-4.
#[test]
fn f32_follows_f64() {
    let r = rows("find_peaks")
        .into_iter()
        .find(|r| r[1] == "all")
        .unwrap();
    let (x, y) = (list(&r[6]), list(&r[7]));
    let want = find(&x, &y, &PeakLimits::default()).unwrap();
    let (x32, y32): (Vec<f32>, Vec<f32>) = (
        x.iter().map(|v| <f32 as Float>::from_f64(*v)).collect(),
        y.iter().map(|v| <f32 as Float>::from_f64(*v)).collect(),
    );
    let mut peaks = vec![Peak::<f32>::default(); x.len()];
    let mut work = vec![0_usize; 2 * x.len()];
    let n = find_peaks(&x32, &y32, &PeakLimits::default(), &mut peaks, &mut work).unwrap();
    assert_eq!(n, want.len());
    for (p, q) in peaks.iter().zip(&want) {
        assert_eq!(p.index, q.index);
        near(f64::from(p.position), q.position, 1e-4, "position");
        near(f64::from(p.width), q.width, 1e-4, "width");
    }
}
