//! Output uncertainties (route P: sums of the definition written in this file; no fixture values).
use ricemath_conv::mode::{fft_scratch_len, oa_scratch_len, wiener_scratch_len};
use ricemath_conv::uncertainty::*;
use ricemath_conv::wiener::{tikhonov_gcv, wiener_deconvolve};
use ricemath_conv::{Complex, Error, Mode};

fn sd<'a>(std_dev: &'a [f64], std_dev_k: &'a [f64]) -> StdDevs<'a, f64> {
    StdDevs { std_dev, std_dev_k }
}

/// Test numbers made by a formula.
fn signal(n: usize, a: f64) -> Vec<f64> {
    (0..n)
        .map(|i| {
            let t = f64::from(u32::try_from(i).unwrap());
            libm::sin(a * t) + 0.3 * libm::cos(1.7 * a * t) + 0.1
        })
        .collect()
}

/// The definition: var of the full convolution.
fn full_var(x: &[f64], k: &[f64], sx: &[f64], sk: &[f64]) -> Vec<f64> {
    let mut v = vec![0.0; x.len() + k.len() - 1];
    for i in 0..x.len() {
        for j in 0..k.len() {
            v[i + j] += sx[i] * sx[i] * k[j] * k[j]
                + x[i] * x[i] * sk[j] * sk[j]
                + sx[i] * sx[i] * sk[j] * sk[j];
        }
    }
    v
}

fn close(a: &[f64], b: &[f64], tol: f64) {
    assert_eq!(a.len(), b.len());
    for (p, q) in a.iter().zip(b) {
        assert!((p - q).abs() <= tol * (1.0 + q.abs()), "{p} vs {q}");
    }
}

fn setup() -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) {
    let x = signal(37, 0.31);
    let k = signal(6, 0.9);
    let sx: Vec<f64> = (0..37).map(|i| 0.05 + 0.01 * f64::from(i % 5)).collect();
    let sk: Vec<f64> = (0..6).map(|i| 0.02 * f64::from(i)).collect();
    (x, k, sx, sk)
}

#[test]
fn direct_and_fft_variances_agree_with_the_definition() {
    let (x, k, sx, sk) = setup();
    let want: Vec<f64> = full_var(&x, &k, &sx, &sk)
        .iter()
        .map(|v| v.sqrt())
        .collect();
    let n = x.len() + k.len() - 1;
    let mut work = vec![0.0; u_work_len(x.len(), k.len(), Mode::Full).unwrap()];
    let mut sc = vec![Complex::ZERO; fft_scratch_len(x.len(), k.len()).unwrap()];
    let mut sc2 = vec![Complex::ZERO; oa_scratch_len(x.len(), k.len()).unwrap()];
    let (mut o1, mut s1) = (vec![0.0; n], vec![0.0; n]);
    let (mut o2, mut s2) = (vec![0.0; n], vec![0.0; n]);
    let (mut o3, mut s3) = (vec![0.0; n], vec![0.0; n]);
    convolve_u(
        &x,
        &k,
        sd(&sx, &sk),
        Mode::Full,
        &mut o1,
        &mut s1,
        &mut work,
    )
    .unwrap();
    fftconvolve_u(
        &x,
        &k,
        sd(&sx, &sk),
        Mode::Full,
        &mut o2,
        &mut s2,
        &mut work,
        &mut sc,
    )
    .unwrap();
    oaconvolve_u(
        &x,
        &k,
        sd(&sx, &sk),
        Mode::Full,
        &mut o3,
        &mut s3,
        &mut work,
        &mut sc2,
    )
    .unwrap();
    close(&s1, &want, 1e-12);
    close(&s2, &want, 1e-9);
    close(&s3, &want, 1e-9);
    // Values: same bits as the function without uncertainty.
    let mut plain = vec![0.0; n];
    ricemath_conv::convolve(&x, &k, Mode::Full, &mut plain).unwrap();
    assert!(
        plain
            .iter()
            .zip(&o1)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    ricemath_conv::fftconvolve(&x, &k, Mode::Full, &mut plain, &mut sc).unwrap();
    assert!(
        plain
            .iter()
            .zip(&o2)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
}

#[test]
fn modes_and_correlation_agree_between_forms() {
    let (x, k, sx, sk) = setup();
    for mode in [Mode::Full, Mode::Same, Mode::Valid] {
        let n = ricemath_conv::output_len(x.len(), k.len(), mode).unwrap();
        let mut work = vec![0.0; u_work_len(x.len(), k.len(), mode).unwrap()];
        let mut sc = vec![Complex::ZERO; fft_scratch_len(x.len(), k.len()).unwrap()];
        let mut sc2 = vec![Complex::ZERO; oa_scratch_len(x.len(), k.len()).unwrap()];
        let mut r = vec![vec![0.0; n]; 6];
        let (a, b) = r.split_at_mut(3);
        let (o, s) = (&mut a[0], &mut b[0]);
        correlate_u(&x, &k, sd(&sx, &sk), mode, o, s, &mut work).unwrap();
        let direct = s.clone();
        let (o, s) = (&mut a[1], &mut b[1]);
        fftcorrelate_u(&x, &k, sd(&sx, &sk), mode, o, s, &mut work, &mut sc).unwrap();
        close(s, &direct, 1e-9);
        let (o, s) = (&mut a[2], &mut b[2]);
        oacorrelate_u(&x, &k, sd(&sx, &sk), mode, o, s, &mut work, &mut sc2).unwrap();
        close(s, &direct, 1e-9);
    }
    // Full correlation = full convolution with the reversed kernel: the definition.
    let rk: Vec<f64> = k.iter().rev().copied().collect();
    let rsk: Vec<f64> = sk.iter().rev().copied().collect();
    let want: Vec<f64> = full_var(&x, &rk, &sx, &rsk)
        .iter()
        .map(|v| v.sqrt())
        .collect();
    let n = want.len();
    let mut work = vec![0.0; u_work_len(x.len(), k.len(), Mode::Full).unwrap()];
    let (mut o, mut s) = (vec![0.0; n], vec![0.0; n]);
    correlate_u(&x, &k, sd(&sx, &sk), Mode::Full, &mut o, &mut s, &mut work).unwrap();
    close(&s, &want, 1e-12);
}

#[test]
fn circular_variance_matches_the_definition_and_zero_gives_zero() {
    let n = 16;
    let x = signal(n, 0.4);
    let k = signal(3, 0.8);
    let sx = [0.1];
    let sk = [0.05, 0.0, 0.02];
    let mut want = vec![0.0; n];
    for (m, variance) in want.iter_mut().enumerate() {
        for (i, value) in x.iter().enumerate() {
            let j = (m + n - i) % n;
            if j < k.len() {
                *variance +=
                    0.01 * k[j] * k[j] + value * value * sk[j] * sk[j] + 0.01 * sk[j] * sk[j];
            }
        }
    }
    let want: Vec<f64> = want.iter().map(|v| v.sqrt()).collect();
    let mut work = vec![0.0; 3 * n + 2 * k.len()];
    let (mut o, mut s) = (vec![0.0; n], vec![1.0; n]);
    circular_convolve_u(&x, &k, sd(&sx, &sk), &mut o, &mut s, &mut work).unwrap();
    close(&s, &want, 1e-12);
    circular_convolve_u(&x, &k, sd(&[0.0], &[0.0]), &mut o, &mut s, &mut work).unwrap();
    assert!(s.iter().all(|v| *v == 0.0));
}

fn bad_name(r: Result<usize, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    }
}

#[test]
fn bad_std_dev_names_std_dev() {
    let (x, k, sx, sk) = setup();
    let mut work = vec![0.0; 200];
    let (mut o, mut s) = (vec![0.0; 50], vec![0.0; 50]);
    let mut call =
        |a: &[f64], b: &[f64]| convolve_u(&x, &k, sd(a, b), Mode::Full, &mut o, &mut s, &mut work);
    assert_eq!(bad_name(call(&[-1.0], &sk)), "std_dev");
    assert_eq!(bad_name(call(&[f64::NAN], &sk)), "std_dev");
    assert_eq!(bad_name(call(&[f64::INFINITY], &sk)), "std_dev");
    assert_eq!(bad_name(call(&sx[..5], &sk)), "std_dev");
    assert_eq!(bad_name(call(&sx, &[1.0, 2.0])), "std_dev_k");
    assert_eq!(bad_name(call(&sx, &[-0.5])), "std_dev_k");
}

/// A fixed-seed generator (xorshift) and Box-Muller normals.
struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let bits = self.0 >> 11;
        let high = f64::from(u32::try_from(bits >> 32).unwrap());
        let low = f64::from(u32::try_from(bits & 0xffff_ffff).unwrap());
        (high * 4_294_967_296.0 + low + 0.5) / 9_007_199_254_740_992.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(2.0 * core::f64::consts::PI * b)
    }
}

#[test]
fn wiener_uncertainty_matches_columns_and_monte_carlo() {
    let n = 16;
    let y = signal(n, 0.5);
    let k = [1.0, 0.5, 0.25];
    let snr = 50.0;
    let sy: Vec<f64> = (0..n)
        .map(|i| 0.05 + 0.02 * f64::from(u32::try_from(i % 3).unwrap()))
        .collect();
    let mut sc = vec![Complex::ZERO; wiener_scratch_len(n).unwrap()];
    let mut work = vec![0.0; 2 * n];
    let (mut o, mut s) = (vec![0.0; n], vec![0.0; n]);
    wiener_deconvolve_u(&y, &k, snr, &sy, &mut o, &mut s, &mut work, &mut sc).unwrap();
    let mut plain = vec![0.0; n];
    wiener_deconvolve(&y, &k, snr, &mut plain, &mut sc).unwrap();
    assert!(
        plain
            .iter()
            .zip(&o)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    // Exact: columns of the linear map from unit vectors.
    let mut var = vec![0.0; n];
    for j in 0..n {
        let mut e = vec![0.0; n];
        e[j] = 1.0;
        let mut col = vec![0.0; n];
        wiener_deconvolve(&e, &k, snr, &mut col, &mut sc).unwrap();
        for m in 0..n {
            var[m] += (col[m] * sy[j]).powi(2);
        }
    }
    let want: Vec<f64> = var.iter().map(|v| v.sqrt()).collect();
    close(&s, &want, 1e-9);
    // Monte Carlo, fixed seed: the relative error of a standard deviation is 1/sqrt(2N) = 1.1%.
    let runs = 4000;
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut sum, mut sum2) = (vec![0.0; n], vec![0.0; n]);
    for _ in 0..runs {
        let noisy: Vec<f64> = y
            .iter()
            .zip(&sy)
            .map(|(v, d)| v + d * rng.normal())
            .collect();
        wiener_deconvolve(&noisy, &k, snr, &mut plain, &mut sc).unwrap();
        for m in 0..n {
            sum[m] += plain[m];
            sum2[m] += plain[m] * plain[m];
        }
    }
    for m in 0..n {
        let mean = sum[m] / f64::from(runs);
        let sd = ((sum2[m] / f64::from(runs) - mean * mean) * f64::from(runs)
            / (f64::from(runs) - 1.0))
            .sqrt();
        assert!((sd - s[m]).abs() <= 0.06 * s[m], "{m}: {sd} vs {}", s[m]);
    }
    // nsr form with a constant nsr equals the snr form.
    let nsr = vec![1.0 / snr; n];
    let mut s2 = vec![0.0; n];
    wiener_deconvolve_nsr_u(&y, &k, &nsr, &sy, &mut o, &mut s2, &mut work, &mut sc).unwrap();
    close(&s2, &s, 1e-12);
    assert_eq!(
        bad_name(wiener_deconvolve_u(
            &y,
            &k,
            snr,
            &[-1.0],
            &mut o,
            &mut s,
            &mut work,
            &mut sc
        )),
        "std_dev"
    );
}

#[test]
fn tikhonov_uncertainty_matches_finite_differences() {
    let n = 16;
    let y = signal(n, 0.5);
    let k = [1.0, 0.5, 0.25];
    let sy = vec![0.03; n];
    let lambda = 0.01;
    let mut sc = vec![Complex::ZERO; wiener_scratch_len(n).unwrap()];
    let mut work = vec![0.0; 2 * n];
    let (score, std) = tikhonov_gcv_u(&y, &k, lambda, &sy, &mut work, &mut sc).unwrap();
    assert_eq!(
        score.to_bits(),
        tikhonov_gcv(&y, &k, lambda, &mut sc).unwrap().to_bits()
    );
    let h = 1e-5;
    let mut var = 0.0;
    for i in 0..n {
        let (mut p, mut m) = (y.clone(), y.clone());
        p[i] += h;
        m[i] -= h;
        let g = (tikhonov_gcv(&p, &k, lambda, &mut sc).unwrap()
            - tikhonov_gcv(&m, &k, lambda, &mut sc).unwrap())
            / (2.0 * h);
        var += (g * sy[i]).powi(2);
    }
    assert!(
        (std - var.sqrt()).abs() <= 1e-6 * var.sqrt(),
        "{std} vs {}",
        var.sqrt()
    );
    assert_eq!(
        bad_name(tikhonov_gcv_u(&y, &k, lambda, &[f64::NAN], &mut work, &mut sc).map(|_| 0)),
        "std_dev"
    );
}
