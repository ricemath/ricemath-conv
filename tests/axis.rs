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
    let cast = S::Real::from_f64;
    numbers(s)
        .chunks(if complex { 2 } else { 1 })
        .map(|v| {
            S::from_complex(Complex::new(
                cast(v[0]),
                cast(if complex { v[1] } else { 0.0 }),
            ))
        })
        .collect()
}
fn bits<S: Sample>(a: &[S], b: &[S]) {
    assert_eq!(a.len(), b.len());
    for (a, b) in a
        .iter()
        .zip(b)
        .map(|(a, b)| (a.to_complex(), b.to_complex()))
    {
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
fn lanes<S: Copy>(x: &[S], dims: [usize; 2], axis: usize) -> Vec<Vec<S>> {
    let c = dims[1];
    (0..dims[1 - axis])
        .map(|j| {
            (0..dims[axis])
                .map(|i| x[if axis == 0 { i * c + j } else { j * c + i }])
                .collect()
        })
        .collect()
}
fn replay<S: Sample>(f: &[&str]) {
    let x = samples::<S>(f[5], S::IS_COMPLEX);
    let k = samples::<S>(f[6], S::IS_COMPLEX);
    let d = [f[13].parse::<usize>().unwrap(), f[14].parse().unwrap()];
    let a = f[15].parse::<usize>().unwrap();
    let mode = [Mode::Full, Mode::Same, Mode::Valid][["full", "same", "valid"]
        .iter()
        .position(|m| *m == f[3])
        .unwrap()];
    let call = [convolve_axis::<S>, correlate_axis::<S>][usize::from(f[0] == "correlate_axis")];
    let one = S::from_complex(Complex::new(S::Real::ONE, S::Real::ZERO));
    let len = f[7].parse::<usize>().unwrap();
    let mut out = vec![one; len + 1];
    let need = fft_scratch_len(d[a.min(1)].clamp(1, 40), k.len().max(1)).unwrap();
    let mut s = vec![Complex::ZERO; if f[4] == "scratch" { need - 1 } else { need }];
    let mut lane = vec![one; if f[4] == "lane" { 1 } else { 128 }];
    let before = (out.clone(), s.clone(), lane.clone());
    let result = call(&x, d, a, &k, mode, &mut out[..len], &mut s, &mut lane);
    if let Some(expected) = f[8].strip_prefix("InvalidInput:") {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
        bits(&out, &before.0);
        assert_eq!(s, before.1);
        bits(&lane, &before.2);
        return;
    }
    assert_eq!(result, Ok(len));
    bits(&out[len..], &[one]);
    let (n, other) = (d[a], d[1 - a]);
    let m = output_len(n, k.len(), mode).unwrap();
    let oracle = samples::<Complex<f64>>(f[9], S::IS_COMPLEX);
    let xr = samples::<S>(f[12], S::IS_COMPLEX);
    let xt = lanes(&x, d, a).concat();
    let output_d = if a == 0 { [m, other] } else { [other, m] };
    let outputs = lanes(&out[..len], output_d, a);
    let expected = lanes(&oracle, output_d, a);
    let external = lanes(&xr, output_d, a);
    for (j, ((values, o), xr)) in outputs.iter().zip(expected).zip(external).enumerate() {
        let tol = f[10].split(';').nth(j).unwrap();
        let scale = f[11].split(';').nth(j).unwrap();
        bound(values, &o, tol, scale, 1.0);
        bound(&xr, &o, tol, scale, 4.0);
    }
    let mut y = vec![S::ZERO; len];
    let batch = [convolve_batch::<S>, correlate_batch::<S>][usize::from(f[0] == "correlate_axis")];
    let lens = vec![n; other];
    assert_eq!(batch(&xt, &lens, &k, mode, &mut y, &mut s), Ok(len));
    let mut t = vec![S::ZERO; len];
    assert_eq!(
        call(&xt, [other, n], 1, &k, mode, &mut t, &mut s, &mut []),
        Ok(len)
    );
    bits(&t, &y);
    bits(&outputs.concat(), &y);
}
#[test]
fn reference_rows_and_axis_properties() {
    for (text, small) in [
        (include_str!("data/axis.tsv"), false),
        (include_str!("data/axis_f32.tsv"), true),
    ] {
        for line in text.lines().filter(|s| !s.starts_with('#')) {
            let f: Vec<_> = line.split('\t').collect();
            assert_eq!(f.len(), 16);
            match (small, f[2] == "c") {
                (false, false) => replay::<f64>(&f),
                (false, true) => replay::<Complex<f64>>(&f),
                (true, false) => replay::<f32>(&f),
                (true, true) => replay::<Complex<f32>>(&f),
            }
        }
        assert_eq!(text.lines().filter(|s| !s.starts_with('#')).count(), 16);
    }
}
