//! Spectrum deconvolution and GCV: independent oracle replay and algebraic properties.
use ricemath_conv::wiener::{tikhonov_gcv, wiener_deconvolve, wiener_deconvolve_nsr};
use ricemath_conv::{Complex, Float, Sample};

#[test]
fn flat_spectrum_and_gcv_properties() {
    let y = [1.0_f64, -2.0, 0.5, 3.0];
    let mut scratch = [Complex::ZERO; 10];
    let mut a = [0.0; 5];
    let mut b = [0.0; 5];
    wiener_deconvolve(&y, &[1.0, 0.25], 8.0, &mut a, &mut scratch).unwrap();
    wiener_deconvolve_nsr(&y, &[1.0, 0.25], &[0.125; 4], &mut b, &mut scratch).unwrap();
    assert_eq!(a.map(f64::to_bits), b.map(f64::to_bits));
    let g = tikhonov_gcv(&y, &[1.0], 0.25, &mut scratch).unwrap();
    assert!((g - 3.5625).abs() <= 16.0 * f64::EPSILON * 3.5625);
    let doubled = y.map(|v| 2.0 * v);
    let scaled = tikhonov_gcv(&doubled, &[1.0], 0.25, &mut scratch).unwrap();
    assert_eq!(scaled.to_bits(), (4.0 * g).to_bits());
}

fn numbers(text: &str) -> Vec<f64> {
    if text == "empty" {
        Vec::new()
    } else {
        text.split(',').map(|v| v.parse().unwrap()).collect()
    }
}

fn samples<S: Sample>(text: &str) -> Vec<S> {
    let v = numbers(text);
    v.chunks(if S::IS_COMPLEX { 2 } else { 1 })
        .map(|p| {
            S::from_complex(Complex::new(
                S::Real::from_f64(p[0]),
                S::Real::from_f64(if S::IS_COMPLEX { p[1] } else { 0.0 }),
            ))
        })
        .collect()
}

fn replay<S: Sample>(c: &[&str]) {
    let (y, k) = (samples::<S>(c[4]), samples::<S>(c[5]));
    let param: Vec<_> = numbers(c[3]).into_iter().map(S::Real::from_f64).collect();
    let mut out = vec![
        S::from_complex(Complex::new(S::Real::from_f64(7.0), S::Real::ZERO));
        c[6].parse::<usize>().unwrap() + 1
    ];
    let sentinel = Complex::new(S::Real::from_f64(9.0), S::Real::ZERO);
    let mut scratch = vec![sentinel; c[7].parse().unwrap()];
    let result = if c[0] == "wiener_deconvolve_nsr" {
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
    assert_eq!(
        out.last().unwrap().to_complex().re.to_f64().to_bits(),
        7.0_f64.to_bits()
    );
    if c[8] != "-" {
        assert!(
            matches!(result, Err(ricemath_conv::Error::InvalidInput { name, .. }) if name == c[8]),
            "{c:?}: {result:?}"
        );
        assert!(
            out.iter()
                .all(|s| s.to_complex().re.to_f64().to_bits() == 7.0_f64.to_bits())
        );
        assert!(scratch.iter().all(|s| *s == sentinel));
        return;
    }
    let actual = result.unwrap();
    let bound = c[10].parse::<f64>().unwrap()
        * (S::Real::EPSILON.to_f64() * c[11].parse::<f64>().unwrap()
            + S::Real::MIN_POSITIVE.to_f64());
    for reference in [c[9], c[12]] {
        let expected = numbers(reference);
        assert_eq!(actual.len(), expected.len());
        let error = actual
            .iter()
            .zip(expected)
            .map(|(a, b)| (a - b) * (a - b))
            .sum::<f64>()
            .sqrt();
        assert!(
            error
                <= if reference == c[12] {
                    4.0 * bound
                } else {
                    bound
                },
            "{c:?}: error {error}, bound {bound}"
        );
    }
    let snr = S::Real::from_f64(8.0);
    let flat = vec![S::Real::ONE / snr; y.len()];
    let mut a = vec![S::ZERO; y.len()];
    let mut b = a.clone();
    wiener_deconvolve(&y, &k, snr, &mut a, &mut scratch).unwrap();
    wiener_deconvolve_nsr(&y, &k, &flat, &mut b, &mut scratch).unwrap();
    for (a, b) in a.iter().zip(b) {
        let (a, b) = (a.to_complex(), b.to_complex());
        assert_eq!(
            (a.re.to_f64().to_bits(), a.im.to_f64().to_bits()),
            (b.re.to_f64().to_bits(), b.im.to_f64().to_bits())
        );
    }
    let g = tikhonov_gcv(&y, &k, snr, &mut scratch).unwrap();
    let doubled: Vec<_> = y.iter().map(|s| s.scale(S::Real::from_f64(2.0))).collect();
    let g2 = tikhonov_gcv(&doubled, &k, snr, &mut scratch).unwrap();
    assert_eq!(
        g2.to_f64().to_bits(),
        (g * S::Real::from_f64(4.0)).to_f64().to_bits()
    );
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
