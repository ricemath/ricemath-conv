//! Jagged batch reference replay, atomic errors and per-signal bit equality.
use ricemath_conv::auto::{convolve_auto, convolve_batch, correlate_auto, correlate_batch};
use ricemath_conv::mode::{fft_scratch_len, output_len};
use ricemath_conv::{Complex, Error, Float, Mode, Sample};
fn numbers(s: &str) -> Vec<f64> {
    if s == "empty" || s == "-" {
        return Vec::new();
    }
    s.split(',').map(|v| v.parse().unwrap()).collect()
}
fn samples<S: Sample>(s: &str, complex: bool) -> Vec<S> {
    numbers(s)
        .chunks(if complex { 2 } else { 1 })
        .map(|v| {
            S::from_complex(Complex::new(
                S::Real::from_f64(v[0]),
                S::Real::from_f64(if complex { v[1] } else { 0.0 }),
            ))
        })
        .collect()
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
    let (kind, factor) = tol.split_once(':').unwrap();
    let factor: f64 = factor.parse().unwrap();
    let scales = numbers(scale);
    let mut norm = 0.0_f64;
    for (i, (y, o)) in y.iter().zip(oracle).enumerate() {
        let z = y.to_complex();
        let z = Complex::new(z.re.to_f64(), z.im.to_f64());
        if o.re.is_nan() {
            assert!(z.re.is_nan());
            continue;
        }
        assert!(z.re.is_finite() && z.im.is_finite());
        let error = (z - *o).abs();
        if kind == "elem" {
            assert!(
                error
                    <= multiple
                        * factor
                        * (S::Real::EPSILON.to_f64() * scales[i] + S::Real::MIN_POSITIVE.to_f64()),
                "{error}, {tol}, {i}"
            );
        } else {
            norm = norm.hypot(error);
        }
    }
    if kind == "norm" {
        assert!(
            norm <= multiple
                * factor
                * (S::Real::EPSILON.to_f64() * scales[0] + S::Real::MIN_POSITIVE.to_f64())
        );
    }
}
fn replay<S: Sample>(f: &[&str])
where
    Complex<S::Real>: Sample,
{
    let x = samples::<S>(f[5], S::IS_COMPLEX);
    let k = samples::<S>(f[6], S::IS_COMPLEX);
    let lens: Vec<usize> = if f[13] == "empty" {
        vec![]
    } else {
        f[13].split(',').map(|v| v.parse().unwrap()).collect()
    };
    let mode = match f[3] {
        "full" => Mode::Full,
        "same" => Mode::Same,
        _ => Mode::Valid,
    };
    let index = usize::from(f[0] == "correlate_batch");
    let call = [convolve_batch::<S>, correlate_batch::<S>][index];
    let sentinel = S::from_complex(Complex::new(S::Real::ONE, S::Real::ZERO));
    let n: usize = f[7].parse().unwrap();
    let mut out = vec![sentinel; n + 1];
    let need = fft_scratch_len(
        lens.iter().copied().max().unwrap_or(1).max(1),
        k.len().max(1),
    )
    .unwrap();
    let mut scratch =
        vec![Complex::new(S::Real::ONE, S::Real::ZERO); if f[4] == "0" { 0 } else { need }];
    let before = scratch.clone();
    let result = call(&x, &lens, &k, mode, &mut out[..n], &mut scratch);
    if f[8] != "-" {
        assert!(
            matches!(result, Err(Error::InvalidInput { name, .. }) if Some(name) == f[8].strip_prefix("InvalidInput:"))
        );
        bits(&out, &vec![sentinel; n + 1]);
        bits(&scratch, &before);
        return;
    }
    assert_eq!(result, Ok(n));
    bits(&out[n..], &[sentinel]);
    check_blocks(f, &x, &lens, &k, mode, &out[..n]);
    let mut split = vec![sentinel; n];
    let (mut xi, mut yi) = (0, 0);
    for part in [&lens[..1], &lens[1..]] {
        if part.is_empty() {
            continue;
        }
        let m: usize = part
            .iter()
            .map(|&n| output_len(n, k.len(), mode).unwrap())
            .sum();
        let len: usize = part.iter().sum();
        assert_eq!(
            call(
                &x[xi..xi + len],
                part,
                &k,
                mode,
                &mut split[yi..yi + m],
                &mut scratch
            ),
            Ok(m)
        );
        xi += len;
        yi += m;
    }
    bits(&out[..n], &split);
}
fn check_blocks<S: Sample>(f: &[&str], x: &[S], lens: &[usize], k: &[S], mode: Mode, out: &[S]) {
    let oracle = samples::<Complex<f64>>(f[9], S::IS_COMPLEX);
    let xr = samples::<Complex<f64>>(f[12], S::IS_COMPLEX);
    let n = out.len();
    assert_eq!((oracle.len(), xr.len()), (n, n));
    let single = [convolve_auto::<S>, correlate_auto::<S>][usize::from(f[0] == "correlate_batch")];
    let mut scratch =
        vec![Complex::ZERO; fft_scratch_len(*lens.iter().max().unwrap(), k.len()).unwrap()];
    let (mut xi, mut yi) = (0, 0);
    for ((&len, tol), scale) in lens.iter().zip(f[10].split(';')).zip(f[11].split(';')) {
        let m = output_len(len, k.len(), mode).unwrap();
        let mut separate = vec![S::ZERO; m];
        assert_eq!(
            single(&x[xi..xi + len], k, mode, &mut separate, &mut scratch),
            Ok(m)
        );
        bits(&out[yi..yi + m], &separate);
        bound(&out[yi..yi + m], &oracle[yi..yi + m], tol, scale, 1.0);
        let reference: Vec<S> = xr[yi..yi + m]
            .iter()
            .map(|v| {
                S::from_complex(Complex::new(
                    S::Real::from_f64(v.re),
                    S::Real::from_f64(v.im),
                ))
            })
            .collect();
        bound(&reference, &oracle[yi..yi + m], tol, scale, 4.0);
        xi += len;
        yi += m;
    }
    assert_eq!((xi, yi), (x.len(), n));
}
#[test]
fn reference_rows_and_batch_properties() {
    for (text, small) in [
        (include_str!("data/batch.tsv"), false),
        (include_str!("data/batch_f32.tsv"), true),
    ] {
        let mut count = 0;
        for line in text.lines().filter(|s| !s.starts_with('#')) {
            let f: Vec<_> = line.split('\t').collect();
            assert_eq!(f.len(), 14);
            match (small, f[2] == "c") {
                (false, false) => replay::<f64>(&f),
                (false, true) => replay::<Complex<f64>>(&f),
                (true, false) => replay::<f32>(&f),
                (true, true) => replay::<Complex<f32>>(&f),
            }
            count += 1;
        }
        assert_eq!(count, 28);
    }
}

#[test]
fn overflowing_lengths_and_one_short_scratch_preserve_buffers() {
    for call in [convolve_batch::<f64>, correlate_batch::<f64>] {
        let mut out = [7.0; 4];
        let need = fft_scratch_len(2, 2).unwrap();
        let mut scratch = vec![Complex::new(7.0, 0.0); need];
        for (lens, mode, supplied, name) in [
            (&[usize::MAX, 1][..], Mode::Full, need, "lens"),
            (&[1, 2][..], Mode::Same, need - 1, "scratch"),
        ] {
            assert!(matches!(call(&[1.0, 2.0, 3.0], lens, &[1.0, 2.0], mode,
                &mut out, &mut scratch[..supplied]),
                Err(Error::InvalidInput { name: actual, .. }) if actual == name));
            bits(&out, &[7.0; 4]);
            bits(&scratch, &vec![Complex::new(7.0, 0.0); need]);
        }
    }
}
