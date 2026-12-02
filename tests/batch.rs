//! Jagged batch reference replay, atomic errors and per-signal bit equality.
use ricemath_conv::auto::{convolve_auto, convolve_batch, correlate_auto, correlate_batch};
use ricemath_conv::mode::{fft_scratch_len, output_len};
use ricemath_conv::{Complex, Error, Float, Mode, Sample};
fn numbers(s: &str) -> Vec<f64> {
    s.split(',')
        .filter(|v| !["empty", "-"].contains(v))
        .map(|v| v.parse().unwrap())
        .collect()
}
fn samples<S: Sample>(s: &str, complex: bool) -> Vec<S> {
    numbers(s)
        .chunks(if complex { 2 } else { 1 })
        .map(|v| Complex::new(v[0], if complex { v[1] } else { 0.0 }))
        .map(|v| {
            S::from_complex(Complex::new(
                S::Real::from_f64(v.re),
                S::Real::from_f64(v.im),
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
    let (kind, k) = tol.split_once(':').unwrap();
    let k: f64 = k.parse().unwrap();
    let scales = numbers(scale);
    let mut norm = 0.0_f64;
    let budget =
        |s| multiple * k * (S::Real::EPSILON.to_f64() * s + S::Real::MIN_POSITIVE.to_f64());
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
            assert!(error <= budget(scales[i]));
        }
        norm = norm.hypot(error);
    }
    if kind == "norm" {
        assert!(norm <= budget(scales[0]));
    }
}
fn replay<S: Sample>(f: &[&str])
where
    Complex<S::Real>: Sample,
{
    let x = samples::<S>(f[5], S::IS_COMPLEX);
    let k = samples::<S>(f[6], S::IS_COMPLEX);
    let lens: Vec<usize> = f[13]
        .split(',')
        .filter(|v| *v != "empty")
        .map(|v| v.parse().unwrap())
        .collect();
    let mode = [Mode::Full, Mode::Same, Mode::Valid][["full", "same", "valid"]
        .iter()
        .position(|m| *m == f[3])
        .unwrap()];
    let index = usize::from(f[0] == "correlate_batch");
    let call = [convolve_batch::<S>, correlate_batch::<S>][index];
    let sentinel = S::ZERO;
    let n: usize = f[7].parse().unwrap();
    let mut out = vec![sentinel; n + 1];
    let max = lens.iter().copied().max().unwrap_or(1).max(1);
    let need = fft_scratch_len(max, k.len().max(1)).unwrap();
    let size = if f[4] == "0" { 0 } else { need };
    let mut scratch = vec![Complex::new(S::Real::ONE, S::Real::ZERO); size];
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
    if lens.len() > 1 {
        let cut = output_len(lens[0], k.len(), mode).unwrap();
        for (input, lengths, expected) in [
            (&x[..lens[0]], &lens[..1], &out[..cut]),
            (&x[lens[0]..], &lens[1..], &out[cut..n]),
        ] {
            let mut split = vec![sentinel; expected.len()];
            assert_eq!(
                call(input, lengths, &k, mode, &mut split, &mut scratch),
                Ok(expected.len())
            );
            bits(expected, &split);
        }
    }
    let oracle = samples::<Complex<f64>>(f[9], S::IS_COMPLEX);
    let xr = samples::<S>(f[12], S::IS_COMPLEX);
    assert_eq!((oracle.len(), xr.len()), (n, n));
    let single = [convolve_auto::<S>, correlate_auto::<S>][index];
    let (mut xi, mut yi) = (0, 0);
    for ((&len, tol), scale) in lens.iter().zip(f[10].split(';')).zip(f[11].split(';')) {
        let m = output_len(len, k.len(), mode).unwrap();
        let mut separate = vec![S::ZERO; m];
        assert_eq!(
            single(&x[xi..xi + len], &k, mode, &mut separate, &mut scratch),
            Ok(m)
        );
        bits(&out[yi..yi + m], &separate);
        bound(&out[yi..yi + m], &oracle[yi..yi + m], tol, scale, 1.0);
        bound(&xr[yi..yi + m], &oracle[yi..yi + m], tol, scale, 4.0);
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
        let n = fft_scratch_len(2, 2).unwrap();
        let mut scratch = vec![Complex::new(7.0, 0.0); n];
        for (lens, size, name) in [
            (&[usize::MAX, 1][..], n, "lens"),
            (&[1, 2][..], n - 1, "scratch"),
        ] {
            let result = call(
                &[1.0, 2.0, 3.0],
                lens,
                &[1.0, 2.0],
                Mode::Same,
                &mut out,
                &mut scratch[..size],
            );
            assert!(
                matches!(result, Err(Error::InvalidInput { name: actual, .. }) if actual == name)
            );
            bits(&out, &[7.0; 4]);
            bits(&scratch, &vec![Complex::new(7.0, 0.0); n]);
        }
    }
}
