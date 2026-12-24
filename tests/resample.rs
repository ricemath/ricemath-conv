//! Resampling: reference values from `tools/oracle/gen_resample.py`, errors, round trips, a sine in
//! the interior and uncertainties. Each test follows a Given / When / Then comment.
use ricemath_conv::resample::{
    kaiser_filter_len, kaiser_lowpass, resample_fourier, resample_fourier_u, resample_poly,
    resample_poly_kaiser, resample_poly_len, resample_poly_u, upfirdn, upfirdn_len, upfirdn_u,
};
use ricemath_conv::{Error, Float};

fn idx(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

fn whole(text: &str) -> usize {
    text.trim_end_matches(".0").parse().unwrap()
}

fn list(text: &str) -> Vec<f64> {
    if text == "-" {
        Vec::new()
    } else {
        text.split(',').map(|v| v.parse().unwrap()).collect()
    }
}

fn rows(name: &str) -> Vec<Vec<String>> {
    let text = include_str!("data/resample.tsv");
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>())
        .filter(|c| c[0] == name)
        .collect()
}

fn invalid(r: Result<usize, Error>, arg: &str) {
    match r {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, arg),
        other => panic!("expected InvalidInput {arg}, got {other:?}"),
    }
}

// Given dyadic inputs, when upfirdn runs, then it equals the exact zeros, convolution, selection.
#[test]
fn upfirdn_equals_the_long_way() {
    let cases = rows("upfirdn");
    assert!(cases.len() >= 6);
    for c in cases {
        let (up, down): (usize, usize) = (c[2].parse().unwrap(), c[3].parse().unwrap());
        let (x, h, e) = (list(&c[5]), list(&c[6]), list(&c[7]));
        let mut out = vec![0.0; e.len()];
        assert_eq!(upfirdn(&x, &h, up, down, &mut out), Ok(e.len()), "{}", c[1]);
        assert_eq!(out, e, "{}", c[1]);
        assert_eq!(upfirdn_len(x.len(), h.len(), up, down), Ok(e.len()));
        let (x32, h32): (Vec<f32>, Vec<f32>) = (
            x.iter().map(|v| f32::from_f64(*v)).collect(),
            h.iter().map(|v| f32::from_f64(*v)).collect(),
        );
        let mut o32 = vec![0.0_f32; e.len()];
        upfirdn(&x32, &h32, up, down, &mut o32).unwrap();
        assert!(
            o32.iter()
                .zip(&e)
                .all(|(a, b)| f64::from(*a).to_bits() == b.to_bits()),
            "{}",
            c[1]
        );
    }
}

// Given Kaiser designs from mpmath, when resample_poly_kaiser runs, then it agrees within 1e-13 of the scale.
#[test]
fn polyphase_kaiser_matches_mpmath() {
    let cases = rows("resample_poly_kaiser");
    assert!(cases.len() >= 5);
    for c in cases {
        let (up, down): (usize, usize) = (c[2].parse().unwrap(), c[3].parse().unwrap());
        let (half, beta) = c[4].split_once(',').unwrap();
        let (half, beta): (usize, f64) = (half.parse().unwrap(), beta.parse().unwrap());
        let (x, e, scale) = (list(&c[5]), list(&c[7]), c[8].parse::<f64>().unwrap());
        let mut out = vec![0.0; e.len()];
        let mut filter = vec![0.0; kaiser_filter_len(up, down, half).unwrap()];
        let n = resample_poly_kaiser(&x, up, down, half, beta, &mut out, &mut filter).unwrap();
        assert_eq!(n, e.len(), "{}", c[1]);
        for (a, b) in out.iter().zip(&e) {
            assert!((a - b).abs() <= 1e-13 * scale, "{}: {a} {b}", c[1]);
        }
        assert_eq!(resample_poly_len(x.len(), up, down), Ok(e.len()));
    }
}

// Given real signals, when resample_fourier runs to a new length, then it agrees with the mpmath DFT within 1e-13 of sum |x|.
#[test]
fn fourier_matches_mpmath() {
    let cases = rows("resample_fourier");
    assert!(cases.len() >= 9);
    for c in cases {
        let (x, e, scale) = (list(&c[5]), list(&c[7]), c[8].parse::<f64>().unwrap());
        let mut out = vec![0.0; e.len()];
        assert_eq!(resample_fourier(&x, &mut out), Ok(e.len()));
        for (a, b) in out.iter().zip(&e) {
            assert!((a - b).abs() <= 1e-13 * scale.max(1.0), "{}: {a} {b}", c[1]);
        }
    }
}

// Given a signal of even or odd length, when it is resampled up and back, then the input returns, Nyquist term included.
#[test]
fn fourier_round_trip_keeps_the_nyquist_term() {
    for n in [6_usize, 7, 8, 9] {
        let x: Vec<f64> = (0..n)
            .map(|i| if i % 2 == 0 { 1.0 } else { -1.0 } * (1.0 + idx(i) / 8.0))
            .collect();
        for m in [n + 1, n + 3, 2 * n, 3 * n + 1] {
            let mut up = vec![0.0; m];
            let mut back = vec![0.0; n];
            resample_fourier(&x, &mut up).unwrap();
            resample_fourier(&up, &mut back).unwrap();
            for (a, b) in x.iter().zip(&back) {
                assert!((a - b).abs() < 1e-12, "n={n} m={m}: {a} {b}");
            }
            assert!((up[0] - x[0]).abs() < 1e-12, "sample 0 stays at time 0");
        }
    }
    // The Nyquist cosine of an even length: going down to a shorter even length adds the two bins.
    let x = [1.0, 0.0, -1.0, 0.0]; // cos(2 pi j / 4): at the Nyquist limit of length 2
    let mut y = [0.0_f64; 2];
    resample_fourier(&x, &mut y).unwrap();
    assert!(
        y.iter()
            .zip([1.0, -1.0])
            .all(|(a, b)| (a - b).abs() < 1e-14)
    );
}

// Given a sine well below both Nyquist limits, when resampled by 3/2, then amplitude and phase hold outside the edge region.
#[test]
fn sine_keeps_amplitude_and_phase_inside() {
    let (up, down, half, beta) = (3_usize, 2_usize, 10_usize, 8.0_f64);
    let w = 2.0 * core::f64::consts::PI * 0.05;
    let x: Vec<f64> = (0..200)
        .map(|i| libm::sin(w * f64::from(i) + 0.3))
        .collect();
    let mut out = vec![0.0; resample_poly_len(200, up, down).unwrap()];
    let mut filter = vec![0.0; kaiser_filter_len(up, down, half).unwrap()];
    resample_poly_kaiser(&x, up, down, half, beta, &mut out, &mut filter).unwrap();
    let edge = (half * 3).div_ceil(down) + 1; // ceil(D / down) output samples
    for (n, v) in out.iter().enumerate().take(out.len() - edge).skip(edge) {
        let t = idx(n) * idx(down) / idx(up);
        assert!((v - libm::sin(w * t + 0.3)).abs() < 1e-3, "n={n}");
    }
    assert!(out[0].abs() < 1.0); // sample 0 is at time 0 (no shift): inside the sine's range
}

// Given a designed filter, when its centre is read, then the delay is (L-1)/2 and the design is symmetric.
#[test]
fn kaiser_filter_shape() {
    let mut h = vec![0.0_f64; 2 * 3 * 4 + 1];
    assert_eq!(kaiser_lowpass(3, 4, 3, 5.0, &mut h), Ok(25));
    for i in 0..12 {
        assert_eq!(h[i].to_bits(), h[24 - i].to_bits());
    }
    assert!((h[12] - 3.0 / 4.0).abs() < 1e-15);
    assert_eq!(h[8], 0.0); // sinc zero at a multiple of m
    // reduction by the gcd: 6/8 designs as 3/4
    let mut g = vec![0.0_f64; 25];
    assert_eq!(kaiser_lowpass(6, 8, 3, 5.0, &mut g), Ok(25));
    assert_eq!(g, h);
}

// Given one invalid value for each limited argument, when called, then the error names the argument.
#[test]
fn invalid_arguments_name_the_argument() {
    let (x, h, mut o) = ([1.0_f64, 2.0], [1.0_f64], [0.0_f64; 8]);
    invalid(upfirdn(&[], &h, 1, 1, &mut o), "x");
    invalid(upfirdn(&x, &[], 1, 1, &mut o), "h");
    invalid(upfirdn(&x, &h, 0, 1, &mut o), "up");
    invalid(upfirdn(&x, &h, 1, 0, &mut o), "down");
    invalid(upfirdn(&x, &h, 1, 1, &mut o[..1]), "out");
    invalid(resample_poly(&x, 1, 1, &[1.0, 1.0], &mut o), "h");
    invalid(resample_poly(&x, 1, 1, &h, &mut o[..1]), "out");
    invalid(resample_poly(&x, 0, 1, &h, &mut o), "up");
    invalid(kaiser_lowpass(1, 1, 0, 5.0, &mut o), "half_width");
    invalid(kaiser_lowpass(1, 1, 1, -1.0, &mut o), "beta");
    invalid(kaiser_lowpass(1, 1, 1, f64::NAN, &mut o), "beta");
    invalid(kaiser_lowpass(1, 1, 1, 101.0, &mut o), "beta");
    invalid(kaiser_lowpass(1, 1, 3, 5.0, &mut o[..3]), "h");
    invalid(resample_fourier(&[], &mut o), "x");
    invalid(resample_fourier(&x, &mut []), "out");
    let (mut s, mut so) = ([0.0_f64; 2], [0.0_f64; 2]);
    invalid(upfirdn_u(&x, &h, 1, 1, &[-1.0], &mut s, &mut so), "std_dev");
    invalid(
        upfirdn_u(&x, &h, 1, 1, &[1.0, 1.0, 1.0], &mut s, &mut so),
        "std_dev",
    );
    invalid(
        upfirdn_u(&x, &h, 1, 1, &[f64::NAN], &mut s, &mut so),
        "std_dev",
    );
    invalid(
        upfirdn_u(&x, &h, 1, 1, &[1.0], &mut s, &mut so[..1]),
        "out_std",
    );
    invalid(
        resample_fourier_u(&x, &[1.0], &mut s, &mut so[..1]),
        "out_std",
    );
    assert!(matches!(
        upfirdn_len(usize::MAX, 2, 2, 1),
        Err(Error::NoValue { .. })
    ));
}

// Given a unit std_dev, when the _u form runs, then the values keep the bits and the variance is the exact sum of squares.
#[test]
fn uncertainties_are_the_exact_first_order_sums() {
    let x = [1.0_f64, -2.0, 0.5, 3.0, 1.5];
    let h = [0.5_f64, 1.0, -0.25];
    let sd = [0.5, 1.0, 0.0, 2.0, 0.25];
    let n = upfirdn_len(5, 3, 2, 3).unwrap();
    let (mut a, mut b, mut s) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    upfirdn(&x, &h, 2, 3, &mut a).unwrap();
    upfirdn_u(&x, &h, 2, 3, &sd, &mut b, &mut s).unwrap();
    assert_eq!(a, b);
    for (t, v) in s.iter().enumerate() {
        let mut var = 0.0;
        for (i, si) in sd.iter().enumerate() {
            if let Some(j) = (t * 3).checked_sub(i * 2) {
                if j < 3 {
                    var += (h[j] * si) * (h[j] * si);
                }
            }
        }
        assert!((v - f64::sqrt(var)).abs() < 1e-15, "t={t}");
    }
    let mut p = vec![0.0; 4];
    let mut ps = vec![0.0; 4];
    let mut q = vec![0.0; 4];
    resample_poly(&x[..4], 1, 1, &h, &mut p).unwrap();
    resample_poly_u(&x[..4], 1, 1, &h, &[0.0], &mut q, &mut ps).unwrap();
    assert_eq!(p, q);
    assert_eq!(ps, [0.0; 4]);
    let mut f = [0.0; 6];
    let mut fu = [0.0; 6];
    let mut fs = [0.0; 6];
    resample_fourier(&x[..4], &mut f).unwrap();
    resample_fourier_u(&x[..4], &[0.5], &mut fu, &mut fs).unwrap();
    assert_eq!(f, fu);
    assert!(fs.iter().all(|v| *v > 0.0 && *v < 1.0));
}

fn close(a: &[f64], e: &[f64], tol: f64, what: &str) {
    assert_eq!(a.len(), e.len(), "{what}");
    for (x, y) in a.iter().zip(e) {
        assert!((x - y).abs() <= tol, "{what}: {x} {y}");
    }
}

// Given the length, filter, custom-filter and uncertainty rows, when each function runs, then it agrees with the oracle.
#[test]
fn helper_and_uncertainty_rows_match_the_oracle() {
    let get = |c: &[String], i: usize| c[i].parse::<usize>().unwrap();
    for c in rows("upfirdn_len") {
        let (nx, nh) = c[4].split_once(',').unwrap();
        let (nx, nh) = (nx.parse().unwrap(), nh.parse().unwrap());
        assert_eq!(
            upfirdn_len(nx, nh, get(&c, 2), get(&c, 3)),
            Ok(whole(&c[7]))
        );
    }
    for c in rows("resample_poly_len") {
        let r = resample_poly_len(get(&c, 4), get(&c, 2), get(&c, 3));
        assert_eq!(r, Ok(whole(&c[7])));
    }
    for c in rows("kaiser_filter_len") {
        let r = kaiser_filter_len(get(&c, 2), get(&c, 3), get(&c, 4));
        assert_eq!(r, Ok(whole(&c[7])));
    }
    for c in rows("kaiser_lowpass") {
        let (half, beta) = c[4].split_once(',').unwrap();
        let e = list(&c[7]);
        let mut h = vec![0.0; e.len()];
        let (up, down) = (get(&c, 2), get(&c, 3));
        assert_eq!(
            kaiser_lowpass(
                up,
                down,
                half.parse().unwrap(),
                beta.parse().unwrap(),
                &mut h
            ),
            Ok(e.len())
        );
        close(&h, &e, 1e-14, &c[1]);
    }
    for c in rows("resample_poly") {
        let (x, h, e) = (list(&c[5]), list(&c[6]), list(&c[7]));
        let mut out = vec![0.0; e.len()];
        resample_poly(&x, get(&c, 2), get(&c, 3), &h, &mut out).unwrap();
        close(&out, &e, 1e-13 * c[8].parse::<f64>().unwrap(), &c[1]);
    }
    for c in rows("resample_poly_u") {
        let (x, h, e, sd) = (list(&c[5]), list(&c[6]), list(&c[7]), list(&c[4]));
        let (mut out, mut s) = (vec![0.0; e.len()], vec![0.0; e.len()]);
        resample_poly_u(&x, get(&c, 2), get(&c, 3), &h, &sd, &mut out, &mut s).unwrap();
        close(&s, &e, 1e-13, &c[1]);
    }
    for c in rows("upfirdn_u") {
        let (x, h, e, sd) = (list(&c[5]), list(&c[6]), list(&c[7]), list(&c[4]));
        let (mut out, mut s) = (vec![0.0; e.len()], vec![0.0; e.len()]);
        upfirdn_u(&x, &h, get(&c, 2), get(&c, 3), &sd, &mut out, &mut s).unwrap();
        close(&s, &e, 1e-14, &c[1]);
    }
    for c in rows("resample_fourier_u") {
        let (x, e, sd) = (list(&c[5]), list(&c[7]), list(&c[4]));
        let (mut out, mut s) = (vec![0.0; e.len()], vec![0.0; e.len()]);
        resample_fourier_u(&x, &sd, &mut out, &mut s).unwrap();
        close(&s, &e, 1e-13, &c[1]);
    }
}

// Given a ratio that is not in lowest terms, when polyphase and upfirdn run, then polyphase equals upfirdn with the delay trimmed.
#[test]
fn polyphase_is_upfirdn_with_the_delay_trimmed() {
    let x: Vec<f64> = (0..17).map(|i| libm::cos(0.7 * idx(i)) + 0.25).collect();
    let (up, down, half, beta) = (6_usize, 4_usize, 3_usize, 5.0);
    let mut h = vec![0.0; kaiser_filter_len(up, down, half).unwrap()];
    kaiser_lowpass(up, down, half, beta, &mut h).unwrap();
    let delay = (h.len() - 1) / 2;
    // The ratio 6/4 is reduced to 3/2: the full up-sampled convolution, taken at 2 n + delay.
    let mut full = vec![0.0; upfirdn_len(x.len(), h.len(), 3, 1).unwrap()];
    upfirdn(&x, &h, 3, 1, &mut full).unwrap();
    let mut out = vec![0.0; resample_poly_len(x.len(), up, down).unwrap()];
    resample_poly(&x, up, down, &h, &mut out).unwrap();
    for (n, v) in out.iter().enumerate() {
        let w = full.get(2 * n + delay).copied().unwrap_or(0.0);
        assert!((v - w).abs() < 1e-14, "n={n}");
    }
}

// Given a dense DFT written in the test, when a signal is resampled, then resample_fourier agrees.
#[test]
fn fourier_equals_a_dense_dft() {
    for (n, m) in [(8_usize, 12_usize), (9, 5), (6, 6), (10, 4)] {
        let x: Vec<f64> = (0..n)
            .map(|i| libm::sin(1.3 * idx(i)) + 0.1 * idx(i))
            .collect();
        let nm = n.min(m);
        let two_pi = 2.0 * core::f64::consts::PI;
        let mut out = vec![0.0; m];
        resample_fourier(&x, &mut out).unwrap();
        for (t, v) in out.iter().enumerate() {
            let mut acc = 0.0;
            // Bins k = -(nm-1)/2 ..= (nm-1)/2 with weight 1, then the Nyquist cosine if nm is even.
            let half = i64::try_from((nm - 1) / 2).unwrap();
            for k in -half..=half {
                for (j, xj) in x.iter().enumerate() {
                    let ang = two_pi
                        * f64::from(i32::try_from(k).unwrap())
                        * (idx(t) / idx(m) - idx(j) / idx(n));
                    acc += xj * libm::cos(ang);
                }
            }
            if nm % 2 == 0 {
                let w = if m < n { 2.0 } else { 1.0 };
                for (j, xj) in x.iter().enumerate() {
                    let ang = core::f64::consts::PI * idx(nm) * (idx(t) / idx(m) - idx(j) / idx(n));
                    acc += w * xj * libm::cos(ang);
                }
            }
            assert!((v - acc / idx(n)).abs() < 1e-12, "n={n} m={m} t={t}");
        }
    }
}
