//! Independent reference replay and properties for two-dimensional circular sums.
use ricemath_conv::circular::{
    circular_convolve, circular_convolve_2d, circular_correlate, circular_correlate_2d,
};
use ricemath_conv::{Complex, Error, Float, Sample};

fn numbers(s: &str) -> Vec<f64> {
    if s == "empty" || s == "-" {
        Vec::new()
    } else {
        s.split(',').map(|v| v.parse().unwrap()).collect()
    }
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
fn replay<S: Sample>(fields: &[&str]) -> bool {
    let x = samples::<S>(fields[5], S::IS_COMPLEX);
    let k = samples::<S>(fields[6], S::IS_COMPLEX);
    let sentinel = S::from_complex(Complex::new(S::Real::ONE, S::Real::ZERO));
    let n: usize = fields[7].parse().unwrap();
    let mut out = vec![sentinel; n + 1];
    let f = if fields[0] == "circular_convolve_2d" {
        circular_convolve_2d
    } else {
        circular_correlate_2d
    };
    let result = f(
        &x,
        fields[3].parse().unwrap(),
        &k,
        fields[4].parse().unwrap(),
        &mut out[..n],
    );
    assert_eq!(out[n], sentinel);
    if fields[8] != "-" {
        assert!(
            matches!(result, Err(Error::InvalidInput { name, .. }) if name == fields[8]),
            "{fields:?}: {result:?}"
        );
        assert!(out.iter().all(|v| *v == sentinel));
        return false;
    }
    assert_eq!(result, Ok(x.len()));
    assert!(out[x.len()..].iter().all(|v| *v == sentinel));
    let oracle = samples::<Complex<f64>>(fields[9], S::IS_COMPLEX);
    let scale = numbers(fields[10]);
    let xr = samples::<Complex<f64>>(fields[11], S::IS_COMPLEX);
    let factor = f64::from(u32::try_from((2 * (k.len() + 2)).next_power_of_two()).unwrap());
    assert_eq!(oracle.len(), x.len());
    assert_eq!(scale.len(), x.len());
    assert!(xr.is_empty() || xr.len() == x.len());
    for (i, value) in out.iter().take(x.len()).enumerate() {
        let z = value.to_complex();
        let y = Complex::new(z.re.to_f64(), z.im.to_f64());
        let bound =
            factor * (S::Real::EPSILON.to_f64() * scale[i] + S::Real::MIN_POSITIVE.to_f64());
        assert!(
            (y - oracle[i]).abs() <= bound,
            "{fields:?}, output {i}: {y:?}"
        );
        if !xr.is_empty() {
            assert!((y - xr[i]).abs() <= bound + (xr[i] - oracle[i]).abs());
        }
    }
    !xr.is_empty()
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
            let complex = f[2] == "c";
            let has_x = match (small, complex) {
                (false, false) => replay::<f64>(&f),
                (false, true) => replay::<Complex<f64>>(&f),
                (true, false) => replay::<f32>(&f),
                (true, true) => replay::<Complex<f32>>(&f),
            };
            counts[0] += 1;
            counts[1] += usize::from(f[8] != "-");
            counts[2] += usize::from(has_x);
        }
        assert_eq!(counts[0], 34);
        assert_eq!(counts[1], 14);
        assert!(counts[2] >= 16);
    }
}
#[test]
fn one_row_shift_sum_and_nan_locality() {
    let x = [
        0.25_f64, -1.5, 2.0, 0.75, -3.0, 1.25, 0.5, 4.0, -0.5, 0.2, 0.7, -0.3,
    ];
    let k = [0.3, -0.2, 0.7, 0.5];
    for corr in [false, true] {
        let f = if corr {
            circular_correlate_2d
        } else {
            circular_convolve_2d
        };
        let g = if corr {
            circular_correlate
        } else {
            circular_convolve
        };
        let mut y = [0.0; 12];
        let mut z = y;
        assert_eq!(f(&x, 1, &k, 1, &mut y), Ok(12));
        assert_eq!(g(&x, &k, &mut z), Ok(12));
        assert_eq!(y.map(f64::to_bits), z.map(f64::to_bits));
        assert_eq!(f(&x, 3, &[0.0, 0.0, 0.0, 1.0], 2, &mut y), Ok(12));
        for r in 0..3 {
            for c in 0..4 {
                let (dr, dc) = if corr { (1, 1) } else { (2, 3) };
                assert_eq!(
                    y[r * 4 + c].to_bits(),
                    x[((r + dr) % 3) * 4 + (c + dc) % 4].to_bits()
                );
            }
        }
        assert_eq!(f(&x, 3, &k, 2, &mut y), Ok(12));
        let bound = 16.0
            * f64::EPSILON
            * x.iter().map(|v| v.abs()).sum::<f64>()
            * k.iter().map(|v| v.abs()).sum::<f64>();
        assert!(
            (y.iter().sum::<f64>() - x.iter().sum::<f64>() * k.iter().sum::<f64>()).abs() <= bound
        );
        let mut bad = x;
        bad[0] = f64::NAN;
        assert_eq!(f(&bad, 3, &k, 2, &mut y), Ok(12));
        for r in 0..3 {
            for c in 0..4 {
                let used = if corr {
                    (r == 0 || r == 2) && (c == 0 || c == 3)
                } else {
                    r < 2 && c < 2
                };
                assert_eq!(!y[r * 4 + c].is_finite(), used);
            }
        }
    }
}

#[test]
fn nondividing_shapes_fail_before_output_checks() {
    for f in [circular_convolve_2d, circular_correlate_2d] {
        for (rows, kr, name) in [
            (3, 1, "rows"),
            (usize::MAX, 1, "rows"),
            (1, 3, "k_rows"),
            (1, usize::MAX, "k_rows"),
        ] {
            assert!(
                matches!(f(&[1.0_f64; 4], rows, &[1.0; 2], kr, &mut []), Err(Error::InvalidInput { name: actual, .. }) if actual == name)
            );
        }
    }
}
