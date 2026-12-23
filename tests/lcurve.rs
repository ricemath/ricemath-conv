//! L-curve choice (route P: a naive DFT and closed-form curvature written in this file).
use ricemath_conv::lcurve::{tikhonov_lcurve, tikhonov_lcurve_u};
use ricemath_conv::mode::wiener_scratch_len;
use ricemath_conv::wiener::wiener_deconvolve;
use ricemath_conv::{Complex, Error};

const N: usize = 64;

fn kernel() -> Vec<f64> {
    let mut k = vec![0.0; 5];
    for (i, v) in k.iter_mut().enumerate() {
        let d = f64::from(u32::try_from(i).unwrap()) - 2.0;
        *v = libm::exp(-d * d / 2.0);
    }
    let sum: f64 = k.iter().sum();
    k.iter().map(|v| v / sum).collect()
}

/// A blurred test signal with a formula noise.
fn data() -> (Vec<f64>, Vec<f64>) {
    let k = kernel();
    let x: Vec<f64> = (0..N)
        .map(|i| {
            let t = f64::from(u32::try_from(i).unwrap());
            (if (20..30).contains(&i) { 1.0 } else { 0.0 }) + 0.5 * libm::sin(0.2 * t)
        })
        .collect();
    let y = (0..N)
        .map(|t| {
            let blur: f64 = (0..k.len()).map(|j| k[j] * x[(t + N - j) % N]).sum();
            let tt = f64::from(u32::try_from(t).unwrap());
            blur + 0.02 * libm::sin(2.9 * tt * tt)
        })
        .collect();
    (y, k)
}

/// `|DFT|^2` of a real sequence by the definition.
fn power(v: &[f64]) -> Vec<f64> {
    let pi = core::f64::consts::PI;
    (0..N)
        .map(|f| {
            let (mut re, mut im) = (0.0, 0.0);
            for (t, a) in v.iter().enumerate() {
                let ang = -2.0 * pi * f64::from(u32::try_from(f * t % N).unwrap())
                    / f64::from(u32::try_from(N).unwrap());
                re += a * libm::cos(ang);
                im += a * libm::sin(ang);
            }
            re * re + im * im
        })
        .collect()
}

/// Curvature of the L-curve at `t = ln lambda` by the closed-form derivatives.
fn kappa(w: &[f64], s: &[f64], t: f64) -> f64 {
    let lam = libm::exp(t);
    let (mut p, mut p1, mut p2) = (0.0, 0.0, 0.0);
    let (mut q, mut q1, mut q2) = (0.0, 0.0, 0.0);
    for (w, s) in w.iter().zip(s) {
        let u = lam / (s + lam);
        let v = 1.0 - u;
        p += w * u * u;
        p1 += w * 2.0 * u * u * v;
        p2 += w * (4.0 * u - 6.0 * u * u) * u * v;
        if *s > 0.0 {
            q += w * v * v / s;
            q1 += w / s * (-2.0 * u * v * v);
            q2 += w / s * (-2.0) * (u * v * v * v - 2.0 * u * u * v * v);
        }
    }
    let (r1, r2) = (p1 / (2.0 * p), (p2 * p - p1 * p1) / (2.0 * p * p));
    let (e1, e2) = (q1 / (2.0 * q), (q2 * q - q1 * q1) / (2.0 * q * q));
    (r1 * e2 - r2 * e1) / (r1 * r1 + e1 * e1).powf(1.5)
}

fn reference_corner(y: &[f64], k: &[f64]) -> f64 {
    let (w, s) = (power(y), power(k));
    let smax = s.iter().copied().fold(0.0, f64::max);
    let mut best = (f64::NEG_INFINITY, 0.0);
    for i in 0..4000 {
        let t = libm::log(smax) + (-12.0 + 12.0 * f64::from(i) / 4000.0) * libm::log(10.0);
        let c = kappa(&w, &s, t);
        if c > best.0 {
            best = (c, libm::exp(t));
        }
    }
    best.1
}

#[test]
fn corner_agrees_with_the_closed_form_curvature() {
    let (y, k) = data();
    let mut out = vec![0.0; N];
    let mut scratch = vec![Complex::ZERO; wiener_scratch_len(N).unwrap()];
    let lambda = tikhonov_lcurve(&y, &k, &mut out, &mut scratch).unwrap();
    let want = reference_corner(&y, &k);
    assert!((libm::log(lambda / want)).abs() < 0.3, "{lambda} {want}");
    let mut same = vec![0.0; N];
    wiener_deconvolve(&y, &k, 1.0 / lambda, &mut same, &mut scratch).unwrap();
    assert!(
        out.iter()
            .zip(&same)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
}

#[test]
fn no_corner_is_an_error() {
    let mut out = vec![0.0; N];
    let mut scratch = vec![Complex::ZERO; wiener_scratch_len(N).unwrap()];
    let (y, k) = data();
    let r = tikhonov_lcurve(&vec![0.0; N], &k, &mut out, &mut scratch);
    assert!(matches!(r, Err(Error::InvalidInput { name: "y", .. })));
    let r = tikhonov_lcurve(&y, &[0.0], &mut out, &mut scratch);
    assert!(matches!(r, Err(Error::InvalidInput { name: "y", .. })));
    let r = tikhonov_lcurve(&y[..3], &k, &mut out, &mut scratch);
    assert!(matches!(r, Err(Error::InvalidInput { name: "y", .. })));
    let r = tikhonov_lcurve(&y, &vec![1.0; N + 1], &mut out, &mut scratch);
    assert!(matches!(r, Err(Error::InvalidInput { name: "k", .. })));
}

#[test]
fn uncertainty_forms() {
    let (y, k) = data();
    let mut scratch = vec![Complex::ZERO; wiener_scratch_len(N).unwrap()];
    let mut plain = vec![0.0; N];
    let lambda = tikhonov_lcurve(&y, &k, &mut plain, &mut scratch).unwrap();
    let sd: Vec<f64> = (0..N)
        .map(|i| 0.01 + 0.001 * f64::from(u32::try_from(i).unwrap()))
        .collect();
    let (mut out, mut std, mut work) = (vec![0.0; N], vec![0.0; N], vec![0.0; 2 * N]);
    let l = tikhonov_lcurve_u(&y, &k, &sd, &mut out, &mut std, &mut work, &mut scratch).unwrap();
    assert_eq!(l.to_bits(), lambda.to_bits());
    assert!(
        out.iter()
            .zip(&plain)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    // The map is linear: column j is the estimate for the unit signal at j.
    let mut var = vec![0.0; N];
    for j in 0..N {
        let mut e = vec![0.0; N];
        e[j] = 1.0;
        let mut col = vec![0.0; N];
        wiener_deconvolve(&e, &k, 1.0 / lambda, &mut col, &mut scratch).unwrap();
        for (v, c) in var.iter_mut().zip(&col) {
            *v += (c * sd[j]) * (c * sd[j]);
        }
    }
    for (a, b) in std.iter().zip(&var) {
        assert!((a - b.sqrt()).abs() < 1e-9 * (1.0 + a.abs()));
    }
    tikhonov_lcurve_u(&y, &k, &[0.0], &mut out, &mut std, &mut work, &mut scratch).unwrap();
    assert!(std.iter().all(|v| *v == 0.0));
    for bad in [vec![-1.0], vec![f64::NAN], vec![0.1; 3]] {
        let r = tikhonov_lcurve_u(&y, &k, &bad, &mut out, &mut std, &mut work, &mut scratch);
        assert!(
            matches!(
                r,
                Err(Error::InvalidInput {
                    name: "std_dev",
                    ..
                })
            ),
            "{bad:?}"
        );
    }
}
