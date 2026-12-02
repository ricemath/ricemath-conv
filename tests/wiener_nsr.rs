//! Independent O/X replay, errors, and algebraic properties for all four sample types.
use ricemath_conv::wiener::{tikhonov_gcv, wiener_deconvolve, wiener_deconvolve_nsr};
use ricemath_conv::{Complex, Error, Float, Sample};

fn numbers(text: &str) -> Vec<f64> {
    if text == "empty" {
        Vec::new()
    } else {
        text.split(',').map(|v| v.parse().unwrap()).collect()
    }
}
fn samples<S: Sample>(text: &str) -> Vec<S> {
    numbers(text)
        .chunks(if S::IS_COMPLEX { 2 } else { 1 })
        .map(|p| {
            S::from_complex(Complex::new(
                S::Real::from_f64(p[0]),
                S::Real::from_f64(*p.get(1).unwrap_or(&0.0)),
            ))
        })
        .collect()
}
fn properties<S: Sample>(y: &[S], k: &[S], scratch: &mut [Complex<S::Real>]) {
    let snr = S::Real::from_f64(8.0);
    let flat = vec![S::Real::ONE / snr; y.len()];
    let mut a = vec![S::ZERO; y.len()];
    let mut b = a.clone();
    wiener_deconvolve(y, k, snr, &mut a, scratch).unwrap();
    wiener_deconvolve_nsr(y, k, &flat, &mut b, scratch).unwrap();
    for (a, b) in a.iter().zip(b) {
        let (a, b) = (a.to_complex(), b.to_complex());
        assert_eq!(a.re.to_f64().to_bits(), b.re.to_f64().to_bits());
        assert_eq!(a.im.to_f64().to_bits(), b.im.to_f64().to_bits());
    }
    let g = tikhonov_gcv(y, k, snr, scratch).unwrap();
    let doubled: Vec<_> = y.iter().map(|s| s.scale(S::Real::from_f64(2.0))).collect();
    let g2 = tikhonov_gcv(&doubled, k, snr, scratch).unwrap();
    assert_eq!(
        g2.to_f64().to_bits(),
        (g * S::Real::from_f64(4.0)).to_f64().to_bits()
    );
    let identity = [S::from_complex(Complex::new(S::Real::ONE, S::Real::ZERO))];
    let g = tikhonov_gcv(y, &identity, snr, scratch).unwrap().to_f64();
    let energy = y.iter().map(|s| s.modulus().to_f64().powi(2)).sum::<f64>();
    let n = f64::from(u32::try_from(y.len()).unwrap());
    assert!((g - energy / n).abs() <= 64.0 * S::Real::EPSILON.to_f64() * energy / n);
}
fn replay<S: Sample>(c: &[&str]) {
    let (y, k) = (samples::<S>(c[4]), samples::<S>(c[5]));
    let param: Vec<_> = numbers(c[3]).into_iter().map(S::Real::from_f64).collect();
    let sentinel = S::from_complex(Complex::new(S::Real::from_f64(7.0), S::Real::ZERO));
    let mut out = vec![sentinel; c[6].parse::<usize>().unwrap() + 1];
    let mut scratch = vec![Complex::ZERO; c[7].parse().unwrap()];
    let nsr = c[0] == "wiener_deconvolve_nsr";
    let result = if nsr {
        wiener_deconvolve_nsr(&y, &k, &param, &mut out, &mut scratch).map(|n| {
            assert_eq!(n, y.len());
            out[..n]
                .iter()
                .flat_map(|s| {
                    let z = s.to_complex();
                    if S::IS_COMPLEX {
                        vec![z.re.to_f64(), z.im.to_f64()]
                    } else {
                        vec![z.re.to_f64()]
                    }
                })
                .collect::<Vec<_>>()
        })
    } else {
        tikhonov_gcv(&y, &k, param[0], &mut scratch).map(|v| vec![v.to_f64()])
    };
    assert_eq!(out.last(), Some(&sentinel));
    if c[8] != "-" {
        assert!(
            matches!(result, Err(Error::InvalidInput { name, .. }) if name == c[8]),
            "{c:?}: {result:?}"
        );
        assert!(out.iter().all(|s| *s == sentinel));
        assert!(scratch.iter().all(|s| *s == Complex::ZERO));
        return;
    }
    let actual = result.unwrap();
    let unit =
        S::Real::EPSILON.to_f64() * c[11].parse::<f64>().unwrap() + S::Real::MIN_POSITIVE.to_f64();
    let bound = c[10].parse::<f64>().unwrap() * unit;
    for (reference, factor) in [(c[9], 1.0), (c[12], 4.0)] {
        let expected = numbers(reference);
        assert_eq!(actual.len(), expected.len());
        let error = actual
            .iter()
            .zip(expected)
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!(
            error <= factor * bound,
            "{c:?}: error {error}, bound {bound}"
        );
    }
    properties(&y, &k, &mut scratch);
}
#[test]
fn both_data_files_pass_bounds_errors_and_properties() {
    for (data, narrow) in [
        (include_str!("data/wiener_nsr.tsv"), false),
        (include_str!("data/wiener_nsr_f32.tsv"), true),
    ] {
        let mut count = 0;
        for line in data.lines().filter(|l| !l.starts_with('#')) {
            let c: Vec<_> = line.split('\t').collect();
            assert_eq!(c.len(), 13);
            match (narrow, c[2]) {
                (false, "r") => replay::<f64>(&c),
                (false, "c") => replay::<Complex<f64>>(&c),
                (true, "r") => replay::<f32>(&c),
                (true, "c") => replay::<Complex<f32>>(&c),
                _ => panic!("unknown kind"),
            }
            count += 1;
        }
        assert_eq!(count, 24);
    }
}

#[test]
fn invalid_arguments_are_ordered_and_leave_buffers_untouched() {
    let y = [1.0_f64; 4];
    let mut out = [7.0; 4];
    let mut scratch = [Complex::new(9.0, -2.0); 10];
    for nsr in [
        vec![],
        vec![1.0; 3],
        vec![1.0; 5],
        vec![0.0; 4],
        vec![-1.0; 4],
        vec![f64::NAN; 4],
        vec![f64::INFINITY; 4],
        vec![1.0, 1.0, 1.0, -1.0],
    ] {
        assert!(matches!(
            wiener_deconvolve_nsr(&y, &y, &nsr, &mut out[..0], &mut scratch[..0]),
            Err(Error::InvalidInput { name: "nsr", .. })
        ));
    }
    for value in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            tikhonov_gcv(&y, &y, value, &mut scratch[..0]),
            Err(Error::InvalidInput { name: "lambda", .. })
        ));
    }
    for (signal, kernel, expected) in [(&y[..3], &y[..], "y"), (&y[..1], &y[..], "k")] {
        assert!(
            matches!(wiener_deconvolve_nsr(signal, kernel, &[], &mut out, &mut scratch), Err(Error::InvalidInput { name, .. }) if name == expected)
        );
        assert!(
            matches!(tikhonov_gcv(signal, kernel, 0.0, &mut scratch), Err(Error::InvalidInput { name, .. }) if name == expected)
        );
    }
    assert!(matches!(
        wiener_deconvolve_nsr(&y, &y, &[1.0; 4], &mut out[..3], &mut scratch[..0]),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        wiener_deconvolve_nsr(&y, &y, &[1.0; 4], &mut out, &mut scratch[..9]),
        Err(Error::InvalidInput {
            name: "scratch",
            ..
        })
    ));
    assert!(out.iter().all(|v| v.to_bits() == 7.0_f64.to_bits()));
    assert!(scratch.iter().all(|v| *v == Complex::new(9.0, -2.0)));
}
