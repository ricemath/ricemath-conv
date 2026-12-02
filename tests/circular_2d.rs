//! Independent reference replay and properties for two-dimensional circular sums.
use ricemath_conv::circular::{
    circular_convolve as conv, circular_convolve_2d as conv2, circular_correlate as corr,
    circular_correlate_2d as corr2,
};
use ricemath_conv::{Complex, Error, Float, Sample};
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
            let re = S::Real::from_f64(v[0]);
            let im = S::Real::from_f64(if complex { v[1] } else { 0.0 });
            S::from_complex(Complex::new(re, im))
        })
        .collect()
}
fn replay<S: Sample>(f: &[&str]) -> usize {
    let x = samples::<S>(f[5], S::IS_COMPLEX);
    let k = samples::<S>(f[6], S::IS_COMPLEX);
    let sentinel = S::from_complex(Complex::new(S::Real::ONE, S::Real::ZERO));
    let n: usize = f[7].parse().unwrap();
    let mut out = vec![sentinel; n + 1];
    let call = if f[0] == "circular_convolve_2d" {
        conv2
    } else {
        corr2
    };
    let r = f[3].parse().unwrap();
    let kr = f[4].parse().unwrap();
    let result = call(&x, r, &k, kr, &mut out[..n]);
    assert_eq!(out[n], sentinel);
    if f[8] != "-" {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == f[8]));
        assert!(out.iter().all(|v| *v == sentinel));
        return 0;
    }
    assert_eq!(result, Ok(x.len()));
    assert!(out[x.len()..].iter().all(|v| *v == sentinel));
    let o = samples::<Complex<f64>>(f[9], S::IS_COMPLEX);
    let scale = numbers(f[10]);
    let xr = samples::<Complex<f64>>(f[11], S::IS_COMPLEX);
    let factor = f64::from(u32::try_from((2 * (k.len() + 2)).next_power_of_two()).unwrap());
    assert_eq!((o.len(), scale.len()), (x.len(), x.len()));
    assert!(xr.is_empty() || xr.len() == x.len());
    for (i, value) in out.iter().take(x.len()).enumerate() {
        let z = value.to_complex();
        let y = Complex::new(z.re.to_f64(), z.im.to_f64());
        let b = factor * (S::Real::EPSILON.to_f64() * scale[i] + S::Real::MIN_POSITIVE.to_f64());
        assert!((y - o[i]).abs() <= b, "{f:?}, output {i}: {y:?}");
        if !xr.is_empty() {
            assert!((y - xr[i]).abs() <= b + (xr[i] - o[i]).abs());
        }
    }
    usize::from(!xr.is_empty())
}
#[test]
fn reference_rows() {
    for (text, small) in [
        (include_str!("data/circular_2d.tsv"), false),
        (include_str!("data/circular_2d_f32.tsv"), true),
    ] {
        let mut counts = [0; 3];
        for line in text.lines().filter(|s| !s.starts_with('#')) {
            let f: Vec<_> = line.split('\t').collect();
            assert_eq!(f.len(), 12);
            counts[2] += match (small, f[2] == "c") {
                (false, false) => replay::<f64>(&f),
                (false, true) => replay::<Complex<f64>>(&f),
                (true, false) => replay::<f32>(&f),
                (true, true) => replay::<Complex<f32>>(&f),
            };
            counts[0] += 1;
            counts[1] += usize::from(f[8] != "-");
        }
        assert_eq!((counts[0], counts[1]), (34, 14));
        assert!(counts[2] >= 16);
    }
}
#[test]
fn one_row_shift_sum_and_nan_locality() {
    let x = [0.25_f64, -1.5, 2.0, 0.75, -3.0, 1.25];
    let k = [0.3, -0.2, 0.7, 0.5];
    for ((f, g), (dr, dc)) in [conv2, corr2]
        .into_iter()
        .zip([conv, corr])
        .zip([(1, 2), (1, 1)])
    {
        let mut y = [0.0; 6];
        let mut z = y;
        assert_eq!(f(&x, 1, &k, 1, &mut y), Ok(6));
        assert_eq!(g(&x, &k, &mut z), Ok(6));
        assert_eq!(y.map(f64::to_bits), z.map(f64::to_bits));
        assert_eq!(f(&x, 2, &[0.0, 0.0, 0.0, 1.0], 2, &mut y), Ok(6));
        for (t, v) in y.iter().enumerate() {
            let source = ((t / 3 + dr) % 2) * 3 + (t % 3 + dc) % 3;
            assert_eq!(v.to_bits(), x[source].to_bits());
        }
        assert_eq!(f(&x, 2, &k, 2, &mut y), Ok(6));
        let scale = x.iter().map(|v| v.abs()).sum::<f64>() * k.iter().map(|v| v.abs()).sum::<f64>();
        let expected = x.iter().sum::<f64>() * k.iter().sum::<f64>();
        assert!((y.iter().sum::<f64>() - expected).abs() <= 16.0 * f64::EPSILON * scale);
        let mut bad = x;
        bad[0] = f64::NAN;
        assert_eq!(f(&bad, 2, &k, 2, &mut y), Ok(6));
        for (t, v) in y.iter().enumerate() {
            assert_eq!(!v.is_finite(), t % 3 == 0 || t % 3 == 3 - dc);
        }
    }
}
#[test]
fn nondividing_shapes_fail_before_output_checks() {
    for f in [conv2, corr2] {
        for (r, kr, name) in [
            (3, 1, "rows"),
            (usize::MAX, 1, "rows"),
            (1, 3, "k_rows"),
            (1, usize::MAX, "k_rows"),
        ] {
            assert!(
                matches!(f(&[1.0_f64; 4], r, &[1.0; 2], kr, &mut []), Err(Error::InvalidInput { name: actual, .. }) if actual == name)
            );
        }
    }
}
