//! Baseline correction: reference values from `tools/oracle/gen_baseline.py`, exact removal of a
//! line and of a polynomial, the penalized solve against a dense solve, non-convergence and
//! errors. Each test follows a Given / When / Then comment.
use ricemath_conv::baseline::{
    baseline_asls, baseline_asls_work_len, baseline_blank, baseline_blank_u, baseline_polynomial,
    baseline_two_ranges,
};
use ricemath_conv::{Error, Float};

fn list(text: &str) -> Vec<f64> {
    text.split(',').map(|v| v.parse().unwrap()).collect()
}

fn rows(name: &str) -> Vec<Vec<String>> {
    include_str!("data/baseline.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>())
        .filter(|c| c[0] == name)
        .collect()
}

fn param(r: &[String], i: usize) -> f64 {
    r[2 + i].parse().unwrap()
}

fn count(r: &[String], i: usize) -> usize {
    r[2 + i]
        .parse::<f64>()
        .unwrap()
        .to_string()
        .parse()
        .unwrap()
}

fn invalid<T: core::fmt::Debug>(r: Result<T, Error>, arg: &str) {
    match r {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, arg),
        other => panic!("expected InvalidInput {arg}, got {other:?}"),
    }
}

fn close(a: &[f64], b: &[f64], tol: f64, what: &str) {
    assert_eq!(a.len(), b.len(), "{what}");
    for (i, (p, q)) in a.iter().zip(b).enumerate() {
        assert!((p - q).abs() <= tol, "{what}[{i}]: {p} vs {q}");
    }
}

// Given exact reference baselines, when the two-range line is fitted, then it agrees within 1e-12.
#[test]
fn two_ranges_match_reference() {
    let found = rows("baseline_two_ranges");
    assert_ne!(found.len(), 0);
    for r in found {
        let (x, y, want) = (list(&r[6]), list(&r[7]), list(&r[8]));
        let (mut b, mut c) = (vec![0.0; x.len()], vec![0.0; x.len()]);
        let left = [param(&r, 0), param(&r, 1)];
        let right = [param(&r, 2), param(&r, 3)];
        assert_eq!(
            baseline_two_ranges(&x, &y, left, right, &mut b, &mut c),
            Ok(x.len())
        );
        close(&b, &want, 1e-12, &r[1]);
        let diff: Vec<f64> = y.iter().zip(&b).map(|(p, q)| p - q).collect();
        close(&c, &diff, 0.0, "corrected");
    }
}

// Given a straight line with a peak, when two peak-free ranges are used, then the line goes away.
#[test]
fn line_is_removed_exactly() {
    let x: Vec<f64> = (0..20).map(|i| 0.5 * f64::from(i)).collect();
    let mut y: Vec<f64> = x.iter().map(|v| 3.0 - 0.75 * v).collect();
    y[9] += 5.0;
    let (mut b, mut c) = (vec![0.0; 20], vec![0.0; 20]);
    baseline_two_ranges(&x, &y, [0.0, 2.0], [8.0, 9.5], &mut b, &mut c).unwrap();
    for (i, v) in c.iter().enumerate() {
        let want = if i == 9 { 5.0 } else { 0.0 };
        assert!((v - want).abs() < 1e-12, "{i}: {v}");
    }
}

// Given exact polynomial fits with clipping, when the crate fits, then it agrees within 1e-8.
#[test]
fn polynomial_matches_reference() {
    let found = rows("baseline_polynomial");
    assert_ne!(found.len(), 0);
    for r in found {
        let (x, y, want) = (list(&r[6]), list(&r[7]), list(&r[8]));
        let (degree, clips) = (count(&r, 0), count(&r, 1));
        let (mut b, mut c) = (vec![0.0; x.len()], vec![0.0; x.len()]);
        baseline_polynomial(&x, &y, degree, clips, &mut b, &mut c).unwrap();
        close(&b, &want, 1e-8, &r[1]);
    }
}

// Given a polynomial of degree p with no peak, when the polynomial method of degree p runs with
// clipping, then the polynomial is returned and the corrected curve is zero.
#[test]
fn polynomial_background_is_returned() {
    let x: Vec<f64> = (0..30).map(|i| 0.25 * f64::from(i) - 3.0).collect();
    for degree in 0..=5_usize {
        let y: Vec<f64> = x
            .iter()
            .map(|v| {
                let (mut p, mut s) = (1.0, 0.0);
                for k in 0..=degree {
                    s += f64::from(u32::try_from(k).unwrap() + 1) * p;
                    p *= v;
                }
                s
            })
            .collect();
        let (mut b, mut c) = (vec![0.0; 30], vec![0.0; 30]);
        baseline_polynomial(&x, &y, degree, 4, &mut b, &mut c).unwrap();
        close(&b, &y, 1e-8, "baseline");
        close(&c, &[0.0; 30], 1e-8, "corrected");
    }
}

// Given a peak on a polynomial, when clipping repeats, then the baseline is closer to the
// background than the plain fit.
#[test]
fn clipping_reduces_peak_pull() {
    let x: Vec<f64> = (0..40).map(f64::from).collect();
    let mut y: Vec<f64> = x.iter().map(|v| 1.0 + 0.1 * v).collect();
    for v in y.iter_mut().skip(18).take(4) {
        *v += 10.0;
    }
    let (mut b0, mut b1, mut c) = (vec![0.0; 40], vec![0.0; 40], vec![0.0; 40]);
    baseline_polynomial(&x, &y, 1, 0, &mut b0, &mut c).unwrap();
    baseline_polynomial(&x, &y, 1, 20, &mut b1, &mut c).unwrap();
    let err = |b: &[f64]| (b[20] - (1.0 + 2.0)).abs();
    assert!(err(&b1) < err(&b0) / 5.0);
}

// Given dense mpmath solves, when the penalized baseline runs, then it agrees within 1e-8.
#[test]
fn asls_matches_dense_solve() {
    let found = rows("baseline_asls");
    assert_ne!(found.len(), 0);
    for r in found {
        let (y, want) = (list(&r[7]), list(&r[8]));
        let n = y.len();
        let (mut b, mut c) = (vec![0.0; n], vec![0.0; n]);
        let mut w = vec![0.0; baseline_asls_work_len(n).unwrap()];
        let it = baseline_asls(
            &y,
            param(&r, 0),
            param(&r, 1),
            count(&r, 2),
            param(&r, 3),
            &mut b,
            &mut c,
            &mut w,
        )
        .unwrap();
        assert!((2..200).contains(&it), "{it}");
        close(&b, &want, 1e-8, &r[1]);
    }
}

// Given a limit of one solve, when the weights still change, then an error is returned and the
// last iterate is written.
#[test]
fn asls_without_convergence_is_an_error() {
    let mut y: Vec<f64> = (0..20).map(|i| 0.1 * f64::from(i)).collect();
    y[10] += 20.0;
    let (mut b, mut c, mut w) = (vec![0.0; 20], vec![0.0; 20], vec![0.0; 120]);
    let r = baseline_asls(&y, 100.0, 0.01, 1, 1e-12, &mut b, &mut c, &mut w);
    assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
    assert!(b.iter().any(|v| *v != 0.0));
    let r = baseline_asls(&y, 100.0, 0.01, 2, 0.0, &mut b, &mut c, &mut w);
    assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
}

// Given f32 samples, when the penalized baseline runs, then it follows the f64 result.
#[test]
fn asls_f32_follows_f64() {
    let y64: Vec<f64> = (0..30)
        .map(|i| 1.0 + 0.05 * f64::from(i) + if i == 15 { 8.0 } else { 0.0 })
        .collect();
    let y32: Vec<f32> = y64.iter().map(|v| <f32 as Float>::from_f64(*v)).collect();
    let (mut b64, mut c64, mut w) = (vec![0.0; 30], vec![0.0; 30], vec![0.0; 180]);
    baseline_asls(&y64, 100.0, 0.01, 100, 1e-9, &mut b64, &mut c64, &mut w).unwrap();
    let (mut b32, mut c32) = (vec![0.0_f32; 30], vec![0.0_f32; 30]);
    baseline_asls(&y32, 100.0, 0.01, 100, 1e-5, &mut b32, &mut c32, &mut w).unwrap();
    let got: Vec<f64> = b32.iter().map(|v| f64::from(*v)).collect();
    close(&got, &b64, 1e-3, "f32");
}

// Given a blank, when it is scaled and subtracted, then the corrected curve is exact and the
// uncertainty is the root of the sum of squares.
#[test]
fn blank_and_uncertainty() {
    let (y, blank) = ([5.0_f64, 7.0, 6.0], [1.0, 2.0, 1.0]);
    let (mut b, mut c, mut s) = ([0.0; 3], [0.0; 3], [0.0; 3]);
    assert_eq!(baseline_blank(&y, &blank, 2.0, &mut b, &mut c), Ok(3));
    assert_eq!((b, c), ([2.0, 4.0, 2.0], [3.0, 3.0, 4.0]));
    baseline_blank_u(&y, &blank, 3.0, &[4.0], &[1.0], &mut b, &mut c, &mut s).unwrap();
    close(&s, &[5.0; 3], 1e-15, "hypot");
    baseline_blank_u(
        &y,
        &blank,
        3.0,
        &[0.0],
        &[1.0, 2.0, 0.0],
        &mut b,
        &mut c,
        &mut s,
    )
    .unwrap();
    close(&s, &[3.0, 6.0, 0.0], 1e-15, "std");
}

// Given one invalid value for each limited argument, when called, then the error names it.
#[test]
fn invalid_inputs() {
    let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
    let y = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
    let (mut b, mut c) = ([0.0; 5], [0.0; 5]);
    let (mut bs, mut cs) = ([0.0; 4], [0.0; 4]);
    let r = |l: [f64; 2], rr: [f64; 2]| (l, rr);
    let (l, rr) = r([0.0, 1.0], [3.0, 4.0]);
    invalid(baseline_two_ranges(&[], &[], l, rr, &mut b, &mut c), "x");
    invalid(baseline_two_ranges(&x, &y[..4], l, rr, &mut b, &mut c), "y");
    invalid(
        baseline_two_ranges(&x, &y, [1.0, 0.0], rr, &mut b, &mut c),
        "left",
    );
    invalid(
        baseline_two_ranges(&x, &y, l, [f64::NAN, 4.0], &mut b, &mut c),
        "right",
    );
    invalid(
        baseline_two_ranges(&x, &y, [0.0, 0.5], [0.6, 0.7], &mut b, &mut c),
        "x",
    );
    invalid(
        baseline_two_ranges(&x, &y, l, rr, &mut bs, &mut c),
        "baseline",
    );
    invalid(
        baseline_two_ranges(&x, &y, l, rr, &mut b, &mut cs),
        "corrected",
    );
    invalid(baseline_polynomial(&x, &y, 9, 0, &mut b, &mut c), "degree");
    invalid(baseline_polynomial(&x, &y, 5, 0, &mut b, &mut c), "degree");
    invalid(
        baseline_polynomial(&[1.0; 5], &y, 1, 0, &mut b, &mut c),
        "x",
    );
    invalid(
        baseline_polynomial(&[0.0, 0.0, 1.0, 1.0, 1.0], &y, 2, 0, &mut b, &mut c),
        "x",
    );
    invalid(
        baseline_polynomial(&x, &y, 1, 0, &mut bs, &mut c),
        "baseline",
    );
    asls_invalid(&y);
}

fn asls_invalid(y: &[f64]) {
    let (mut b, mut c) = ([0.0; 5], [0.0; 5]);
    let (mut bs, mut cs) = ([0.0; 4], [0.0; 4]);
    let mut w = [0.0_f64; 30];
    let ok = |lam: f64, p: f64, it: usize, tol: f64| (lam, p, it, tol);
    for (args, name) in [
        (ok(0.0, 0.1, 5, 1e-6), "lambda"),
        (ok(f64::INFINITY, 0.1, 5, 1e-6), "lambda"),
        (ok(1.0, 0.0, 5, 1e-6), "p"),
        (ok(1.0, 1.0, 5, 1e-6), "p"),
        (ok(1.0, 0.1, 0, 1e-6), "max_iter"),
        (ok(1.0, 0.1, 5, -1.0), "tol"),
    ] {
        let got = baseline_asls(y, args.0, args.1, args.2, args.3, &mut b, &mut c, &mut w);
        invalid(got, name);
    }
    invalid(
        baseline_asls(&y[..2], 1.0, 0.1, 5, 1e-6, &mut b, &mut c, &mut w),
        "y",
    );
    invalid(
        baseline_asls(y, 1.0, 0.1, 5, 1e-6, &mut bs, &mut c, &mut w),
        "baseline",
    );
    invalid(
        baseline_asls(y, 1.0, 0.1, 5, 1e-6, &mut b, &mut cs, &mut w),
        "corrected",
    );
    invalid(
        baseline_asls(y, 1.0, 0.1, 5, 1e-6, &mut b, &mut c, &mut w[..29]),
        "work",
    );
    invalid(baseline_blank(y, &y[..4], 1.0, &mut b, &mut c), "blank");
    invalid(baseline_blank(y, y, f64::NAN, &mut b, &mut c), "scale");
    invalid(baseline_blank(&[], &[], 1.0, &mut b, &mut c), "y");
    let mut s = [0.0; 5];
    invalid(
        baseline_blank_u(y, y, 1.0, &[0.0; 2], &[0.0], &mut b, &mut c, &mut s),
        "std_y",
    );
    invalid(
        baseline_blank_u(y, y, 1.0, &[0.0], &[-1.0], &mut b, &mut c, &mut s),
        "std_blank",
    );
    invalid(
        baseline_blank_u(y, y, 1.0, &[0.0], &[0.0], &mut b, &mut c, &mut s[..4]),
        "out_std",
    );
}

// Given reference rows for the work length and the blank method, when the crate runs, then the
// values agree within 1e-12.
#[test]
fn blank_and_work_len_match_reference() {
    for r in rows("baseline_asls_work_len") {
        let want = count(&r, 0) * 6;
        assert_eq!(baseline_asls_work_len(count(&r, 0)), Ok(want));
        assert_eq!(list(&r[8])[0], f64::from(u32::try_from(want).unwrap()));
    }
    for r in rows("baseline_blank") {
        let (blank, y, want) = (list(&r[6]), list(&r[7]), list(&r[8]));
        let n = y.len();
        let (mut b, mut c) = (vec![0.0; n], vec![0.0; n]);
        baseline_blank(&y, &blank, param(&r, 0), &mut b, &mut c).unwrap();
        close(&c, &want, 1e-12, &r[1]);
    }
    for r in rows("baseline_blank_u") {
        let (blank, y, want) = (list(&r[6]), list(&r[7]), list(&r[8]));
        let n = y.len();
        let (mut b, mut c, mut s) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        let sds = [[param(&r, 1)], [param(&r, 2)]];
        baseline_blank_u(
            &y,
            &blank,
            param(&r, 0),
            &sds[0],
            &sds[1],
            &mut b,
            &mut c,
            &mut s,
        )
        .unwrap();
        close(&s, &want, 1e-12, &r[1]);
    }
}
