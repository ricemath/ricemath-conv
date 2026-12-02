//! Jagged batch reference replay, atomic errors and per-signal bit equality.
use ricemath_conv::auto::{convolve_auto, convolve_batch, correlate_auto, correlate_batch};
use ricemath_conv::mode::{fft_scratch_len, output_len};
use ricemath_conv::{Complex, Error, Float, Mode, Sample};
fn numbers(s: &str) -> Vec<f64> {
    if s == "empty" || s == "-" { return Vec::new(); }
    s.split(,).map(|v| v.parse().unwrap()).collect()
}
fn samples<S: Sample>(s: &str) -> Vec<S> {
    numbers(s).chunks(if S::IS_COMPLEX { 2 } else { 1 }).map(|v| {
        S::from_complex(Complex::new(S::Real::from_f64(v[0]),
            S::Real::from_f64(if S::IS_COMPLEX { v[1] } else { 0.0 })))
    }).collect()
}
fn bits<S: Sample>(a: &[S], b: &[S]) {
    assert_eq!(a.len(), b.len());
    for (a, b) in a.iter().zip(b) {
        let (a, b) = (a.to_complex(), b.to_complex());
        for (a, b) in [(a.re, b.re), (a.im, b.im)] {
            assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        }
    }
}
fn bound<S: Sample>(y: &[S], oracle: &[Complex<f64>], tol: &str, scale: &str, multiple: f64) {
    assert_eq!(y.len(), oracle.len());
    let (kind, factor) = tol.split_once(:).unwrap();
    let factor: f64 = factor.parse().unwrap();
    let scales = numbers(scale);
    let mut norm = 0.0_f64;
    for (i, (y, o)) in y.iter().zip(oracle).enumerate() {
        let z = y.to_complex();
        let z = Complex::new(z.re.to_f64(), z.im.to_f64());
        if o.re.is_nan() { assert!(z.re.is_nan()); continue; }
        assert!(z.re.is_finite() && z.im.is_finite());
        let error = (z - *o).abs();
        if kind == "elem" {
            assert!(error <= multiple * factor * (S::Real::EPSILON.to_f64() * scales[i]
                + S::Real::MIN_POSITIVE.to_f64()), "{error}, {tol}, {i}");
        } else { norm = norm.hypot(error); }
    }
    if kind == "norm" {
        assert!(norm <= multiple * factor * (S::Real::EPSILON.to_f64() * scales[0]
            + S::Real::MIN_POSITIVE.to_f64()));
    }
}
fn replay<S: Sample>(f: &[&str]) {
    let x = samples::<S>(f[5]);
    let k = samples::<S>(f[6]);
    let lens: Vec<usize> = if f[13] == "empty" { vec![] } else {
        f[13].split(,).map(|v| v.parse().unwrap()).collect()
    };
    let mode = match f[3] { "full" => Mode::Full, "same" => Mode::Same, _ => Mode::Valid };
    let index = usize::from(f[0] == "correlate_batch");
    let call = [convolve_batch::<S>, correlate_batch::<S>][index];
    let single = [convolve_auto::<S>, correlate_auto::<S>][index];
    let sentinel = S::from_complex(Complex::new(S::Real::ONE, S::Real::ZERO));
    let n: usize = f[7].parse().unwrap();
    let mut out = vec![sentinel; n + 1];
    let need = fft_scratch_len(lens.iter().copied().max().unwrap_or(1).max(1), k.len().max(1)).unwrap();
    let mut scratch = vec![Complex::new(S::Real::ONE, S::Real::ZERO); if f[4] == "0" { 0 } else { need }];
    let before = scratch.clone();
    let result = call(&x, &lens, &k, mode, &mut out[..n], &mut scratch);
    if f[8] != "-" {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if Some(name) == f[8].strip_prefix("InvalidInput:")));
        bits(&out, &vec![sentinel; n + 1]);
        bits(&scratch, &before);
        return;
    }
    assert_eq!(result, Ok(n));
    bits(&out[n..], &[sentinel]);
    let oracle = if S::IS_COMPLEX { samples::<Complex<f64>>(f[9]) } else {
        numbers(f[9]).into_iter().map(|v| Complex::new(v, 0.0)).collect()
    };
    let xr = if S::IS_COMPLEX { samples::<Complex<f64>>(f[12]) } else {
        numbers(f[12]).into_iter().map(|v| Complex::new(v, 0.0)).collect()
    };
    assert_eq!((oracle.len(), xr.len()), (n, n));
    let (mut xi, mut yi) = (0, 0);
    for ((&len, tol), scale) in lens.iter().zip(f[10].split(
