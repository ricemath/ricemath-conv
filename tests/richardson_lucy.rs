//! Richardson-Lucy: O and X replay of both data files, error names and route P properties.
use ricemath_conv::wiener::richardson_lucy;
use ricemath_conv::{Error, Float, Sample};

fn numbers<S: Float>(text: &str) -> Vec<S> {
    if text == "empty" {
        Vec::new()
    } else {
        text.split(',')
            .map(|v| S::from_f64(v.parse().unwrap()))
            .collect()
    }
}

fn run<S: Float + Sample<Real = S>>(y: &[S], k: &[S], it: usize) -> Vec<S> {
    let mut out = vec![<S as Float>::ZERO; y.len()];
    let mut scratch = vec![<S as Float>::ZERO; 2 * y.len()];
    assert_eq!(
        richardson_lucy(y, k, it, &mut out, &mut scratch),
        Ok(y.len())
    );
    out
}

fn properties<S: Float + Sample<Real = S>>(y: &[S], k: &[S], it: usize, out: &[S]) {
    let n = y.len();
    assert!(out.iter().all(|v| v.to_f64() >= 0.0));
    let one = [<S as Float>::ONE];
    let same = run(y, &one, it);
    assert!(
        same.iter()
            .zip(y)
            .all(|(a, b)| a.to_f64().to_bits() == b.to_f64().to_bits())
    );
    let ky = y.iter().all(|v| v.to_f64() > 0.0) && k[0].to_f64() > 0.0;
    if ky {
        let sum_y: f64 = y.iter().map(|v| v.to_f64()).sum();
        let sum_o: f64 = out.iter().map(|v| v.to_f64()).sum();
        let bound = 64.0 * f64::from(u32::try_from(n).unwrap()) * S::EPSILON.to_f64() * sum_y;
        assert!((sum_o - sum_y).abs() <= bound, "flux {sum_o} vs {sum_y}");
    }
}

fn replay<S: Float + Sample<Real = S>>(c: &[&str]) {
    let (y, k) = (numbers::<S>(c[3]), numbers::<S>(c[4]));
    let it: usize = c[2].parse().unwrap();
    let (no, ns): (usize, usize) = (c[5].parse().unwrap(), c[6].parse().unwrap());
    let sentinel = S::from_f64(7.0);
    let mut out = vec![sentinel; no];
    let mut scratch = vec![sentinel; ns];
    let result = richardson_lucy(&y, &k, it, &mut out, &mut scratch);
    if c[7] != "-" {
        assert!(
            matches!(result, Err(Error::InvalidInput { name, .. }) if name == c[7]),
            "{c:?}: {result:?}"
        );
        assert!(out.iter().all(|v| *v == sentinel), "{c:?}: out changed");
        return;
    }
    assert_eq!(result, Ok(y.len()), "{c:?}");
    let bound = c[9].parse::<f64>().unwrap() * c[10].parse::<f64>().unwrap();
    for (reference, factor) in [(c[8], 1.0), (c[11], 4.0)] {
        let expected = numbers::<f64>(reference);
        let error = out
            .iter()
            .zip(&expected)
            .map(|(a, b)| (a.to_f64() - b).abs())
            .fold(0.0, f64::max);
        assert!(
            error <= factor * bound,
            "{c:?}: error {error}, bound {bound}"
        );
    }
    properties(&y, &k, it, &out);
}

#[test]
fn both_data_files_pass_bounds_errors_and_properties() {
    for (data, narrow) in [
        (include_str!("data/richardson_lucy.tsv"), false),
        (include_str!("data/richardson_lucy_f32.tsv"), true),
    ] {
        let mut count = 0;
        for line in data.lines().filter(|l| !l.starts_with('#')) {
            let c: Vec<_> = line.split('\t').collect();
            assert_eq!(c.len(), 12);
            if narrow {
                replay::<f32>(&c);
            } else {
                replay::<f64>(&c);
            }
            count += 1;
        }
        assert!(count >= 28);
    }
}

#[test]
fn single_sample_runs() {
    let y = [1.0_f64];
    let (mut out, mut scratch) = ([0.0_f64], [0.0_f64; 2]);
    assert_eq!(richardson_lucy(&y, &y, 1, &mut out, &mut scratch), Ok(1));
}
