//! Direct FIR oracle replay, bit equality, splits, reset and atomic errors.
use ricemath_conv::direct::convolve;
use ricemath_conv::stream::{DirectFir, direct_fir};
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
fn check<S: Sample>(x: &[S], k: &[S]) -> Vec<S> {
    let n = x.len() + k.len() - 1;
    let mut expected = vec![S::ZERO; n];
    convolve(x, k, Mode::Full, &mut expected).unwrap();
    let mut out = vec![S::ZERO; n];
    let mut h = vec![S::NAN; k.len() - 1];
    assert_eq!(direct_fir(x, k, &mut out, &mut h), Ok(n));
    bits(&out, &expected);
    bits(&h, &vec![S::ZERO; h.len()]);
    for split in 1..=x.len() {
        let mut fir = DirectFir::new(k, &mut h).unwrap();
        for _ in 0..2 {
            assert_eq!(fir.process(&x[..split], &mut out[..split]), Ok(split));
            if split < x.len() {
                fir.process(&x[split..], &mut out[split..x.len()]).unwrap();
            }
            assert_eq!(fir.flush(&mut out[x.len()..]), Ok(k.len() - 1));
            bits(&out, &expected);
        }
    }
    let mut fir = DirectFir::new(k, &mut h).unwrap();
    for (x, y) in x.iter().zip(out.iter_mut()) {
        fir.process(core::slice::from_ref(x), core::slice::from_mut(y))
            .unwrap();
    }
    fir.flush(&mut out[x.len()..]).unwrap();
    bits(&out, &expected);
    out.fill(S::NAN);
    fir.flush(&mut out).unwrap();
    bits(&out[..k.len() - 1], &vec![S::ZERO; k.len() - 1]);
    expected
}
fn replay<S: Sample>(f: &[&str]) {
    let x = samples::<S>(f[5], S::IS_COMPLEX);
    let k = samples::<S>(f[6], S::IS_COMPLEX);
    let n: usize = f[7].parse().unwrap();
    let sentinel = S::from_complex(Complex::new(S::Real::ONE, S::Real::ZERO));
    let mut out = vec![sentinel; n + 1];
    let mut h = vec![
        sentinel;
        if f[4] == "history" {
            0
        } else {
            k.len().saturating_sub(1)
        }
    ];
    let before = h.clone();
    let result = if ["input", "output"].contains(&f[4]) {
        let mut fir = DirectFir::new(&k, &mut h).unwrap();
        fir.process(if f[4] == "input" { &[] } else { &x }, &mut [])
    } else {
        direct_fir(&x, &k, &mut out[..n], &mut h)
    };
    if let Some(expected) = f[8].strip_prefix("InvalidInput:") {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
        bits(&out, &vec![sentinel; n + 1]);
        if !["input", "output"].contains(&f[4]) {
            bits(&h, &before);
        }
        return;
    }
    assert_eq!(result, Ok(n));
    bits(&out[n..], &[sentinel]);
    bits(&out[..n], &check(&x, &k));
    let oracle = samples::<Complex<f64>>(f[9], S::IS_COMPLEX);
    let factor: f64 = f[10].strip_prefix("elem:").unwrap().parse().unwrap();
    let scales = numbers(f[11]);
    let xr = samples::<S>(f[12], S::IS_COMPLEX);
    assert_eq!((oracle.len(), xr.len(), scales.len()), (n, n, n));
    for (values, multiple) in [(&out[..n], 1.0), (xr.as_slice(), 4.0)] {
        for ((y, o), scale) in values.iter().zip(&oracle).zip(&scales) {
            let y = y.to_complex();
            let error = (Complex::new(y.re.to_f64(), y.im.to_f64()) - *o).abs();
            assert!(
                error
                    <= multiple
                        * factor
                        * (S::Real::EPSILON.to_f64() * scale + S::Real::MIN_POSITIVE.to_f64())
            );
        }
    }
}
#[test]
fn reference_rows_and_split_equality() {
    for (text, small) in [
        (include_str!("data/direct_fir.tsv"), false),
        (include_str!("data/direct_fir_f32.tsv"), true),
    ] {
        let mut count = 0;
        for line in text.lines().filter(|s| !s.starts_with('#')) {
            let f: Vec<_> = line.split('\t').collect();
            assert_eq!(f.len(), 13);
            match (small, f[2] == "c") {
                (false, false) => replay::<f64>(&f),
                (false, true) => replay::<Complex<f64>>(&f),
                (true, false) => replay::<f32>(&f),
                (true, true) => replay::<Complex<f32>>(&f),
            }
            count += 1;
        }
        assert_eq!(count, 14);
    }
}
fn edges<S: Sample>() {
    let one = S::from_complex(Complex::new(S::Real::ONE, S::Real::ZERO));
    let k = [one; 3];
    let mut x = [one; 5];
    x[2] = S::NAN;
    let y = check(&x, &k);
    for (i, y) in y.iter().enumerate() {
        assert_eq!(!y.is_finite(), (2..=4).contains(&i));
    }
    check(&[one], &[S::NAN, one, one]);
    let mut h = [S::NAN; 2];
    let mut out = [one; 7];
    let mut fir = DirectFir::new(&k, &mut h).unwrap();
    fir.process(&[one], &mut out).unwrap();
    assert!(matches!(
        fir.process(&[], &mut out),
        Err(Error::InvalidInput { name: "input", .. })
    ));
    assert!(matches!(
        fir.process(&[one], &mut []),
        Err(Error::InvalidInput { name: "output", .. })
    ));
    assert!(matches!(
        fir.flush(&mut out[..1]),
        Err(Error::InvalidInput { name: "output", .. })
    ));
    bits(&out, &[one; 7]);
    fir.flush(&mut out).unwrap();
    bits(&out[..2], &[one; 2]);
    bits(&out[2..], &[one; 5]);
}
#[test]
fn nonfinite_locality_and_atomic_errors() {
    edges::<f32>();
    edges::<f64>();
    edges::<Complex<f32>>();
    edges::<Complex<f64>>();
}
