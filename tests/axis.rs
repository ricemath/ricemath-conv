//! Axis reference replay and layout properties for all sample types.
use ricemath_conv::auto::{convolve_axis, convolve_batch, correlate_axis, correlate_batch};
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
fn replay<S: Sample>(f: &[&str]) {
    let (x, k) = (
        samples::<S>(f[5], S::IS_COMPLEX),
        samples::<S>(f[6], S::IS_COMPLEX),
    );
    let shape = [f[13].parse::<usize>().unwrap(), f[14].parse().unwrap()];
    let axis = f[15].parse::<usize>().unwrap();
    let mode = match f[3] {
        "full" => Mode::Full,
        "same" => Mode::Same,
        _ => Mode::Valid,
    };
    let call = if f[0] == "convolve_axis" {
        convolve_axis::<S>
    } else {
        correlate_axis::<S>
    };
    let one = S::from_complex(Complex::new(S::Real::ONE, S::Real::ZERO));
    let total = f[7].parse::<usize>().unwrap();
    let mut out = vec![one; total + 1];
    let need = fft_scratch_len(shape[axis.min(1)].clamp(1, 40), k.len().max(1)).unwrap();
    let mut scratch = vec![Complex::ZERO; if f[4] == "scratch" { 0 } else { need }];
    let mut lane = vec![one; if f[4] == "lane" { 0 } else { 128 }];
    let before = (out.clone(), scratch.clone(), lane.clone());
    let result = call(
        &x,
        shape,
        axis,
        &k,
        mode,
        &mut out[..total],
        &mut scratch,
        &mut lane,
    );
    if let Some(expected) = f[8].strip_prefix("InvalidInput:") {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
        bits(&out, &before.0);
        assert_eq!(scratch, before.1);
        bits(&lane, &before.2);
        return;
    }
    assert_eq!(result, Ok(total));
    bits(&out[total..], &[one]);
    let (n, other) = (shape[axis], shape[1 - axis]);
    let m = output_len(n, k.len(), mode).unwrap();
    let oracle = samples::<Complex<f64>>(f[9], S::IS_COMPLEX);
    let xr = samples::<S>(f[12], S::IS_COMPLEX);
    let mut transposed = Vec::new();
    for j in 0..other {
        let ids: Vec<_> = (0..m)
            .map(|i| if axis == 0 { i * other + j } else { j * m + i })
            .collect();
        let y: Vec<_> = ids.iter().map(|&i| out[i]).collect();
        let o: Vec<_> = ids.iter().map(|&i| oracle[i]).collect();
        let external: Vec<_> = ids.iter().map(|&i| xr[i]).collect();
        let tol = f[10].split(';').nth(j).unwrap();
        let scale = f[11].split(';').nth(j).unwrap();
        bound(&y, &o, tol, scale, 1.0);
        bound(&external, &o, tol, scale, 4.0);
        transposed.extend((0..n).map(|i| x[if axis == 0 { i * other + j } else { j * n + i }]));
    }
    let mut reference = vec![S::ZERO; total];
    let batch = if f[0] == "convolve_axis" {
        convolve_batch::<S>
    } else {
        correlate_batch::<S>
    };
    assert_eq!(
        batch(
            &transposed,
            &vec![n; other],
            &k,
            mode,
            &mut reference,
            &mut scratch
        ),
        Ok(total)
    );
    let mut horizontal = vec![S::ZERO; total];
    assert_eq!(
        call(
            &transposed,
            [other, n],
            1,
            &k,
            mode,
            &mut horizontal,
            &mut scratch,
            &mut []
        ),
        Ok(total)
    );
    bits(&horizontal, &reference);
    for j in 0..other {
        for i in 0..m {
            bits(
                &out[if axis == 0 { i * other + j } else { j * m + i }..][..1],
                &reference[j * m + i..][..1],
            );
        }
    }
}
#[test]
fn reference_rows_and_axis_properties() {
    for (text, small) in [
        (include_str!("data/axis.tsv"), false),
        (include_str!("data/axis_f32.tsv"), true),
    ] {
        let mut count = 0;
        for line in text.lines().filter(|s| !s.starts_with('#')) {
            let f: Vec<_> = line.split('\t').collect();
            assert_eq!(f.len(), 16);
            match (small, f[2] == "c") {
                (false, false) => replay::<f64>(&f),
                (false, true) => replay::<Complex<f64>>(&f),
                (true, false) => replay::<f32>(&f),
                (true, true) => replay::<Complex<f32>>(&f),
            }
            count += 1;
        }
        assert_eq!(count, 17);
    }
}
