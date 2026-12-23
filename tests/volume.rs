//! Three-dimensional convolution and its uncertainty (route P: sums of the definition below).
use ricemath_conv::uncertainty::StdDevs;
use ricemath_conv::volume::{
    circular_convolve_3d, convolve_3d, convolve_3d_u, output_len_3d, u3_work_len,
};
use ricemath_conv::{Error, Mode};

fn signal(n: usize, a: f64) -> Vec<f64> {
    (0..n)
        .map(|i| {
            let t = f64::from(u32::try_from(i).unwrap());
            libm::sin(a * t) + 0.3 * libm::cos(1.7 * a * t) + 0.1
        })
        .collect()
}

type Shape = [usize; 3];

fn at(i: usize, j: usize, k: usize, s: Shape) -> usize {
    (i * s[1] + j) * s[2] + k
}

fn start(mode: Mode, nk: usize) -> usize {
    match mode {
        Mode::Full => 0,
        Mode::Same => (nk - 1) / 2,
        Mode::Valid => nk - 1,
    }
}

fn olen(mode: Mode, n: usize, nk: usize) -> usize {
    match mode {
        Mode::Full => n + nk - 1,
        Mode::Same => n,
        Mode::Valid => n - nk + 1,
    }
}

/// The definition: full convolution by sums over all pairs, then the window of the mode.
/// `f` maps (x value, k value) to a term, so the same loop gives values and variances.
fn definition(
    x: &[f64],
    s: Shape,
    k: &[f64],
    ks: Shape,
    mode: Mode,
    f: impl Fn(usize, usize) -> f64,
) -> Vec<f64> {
    let full: Shape = [s[0] + ks[0] - 1, s[1] + ks[1] - 1, s[2] + ks[2] - 1];
    let mut v = vec![0.0; full[0] * full[1] * full[2]];
    for i in 0..s[0] {
        for j in 0..s[1] {
            for l in 0..s[2] {
                for a in 0..ks[0] {
                    for b in 0..ks[1] {
                        for c in 0..ks[2] {
                            v[at(i + a, j + b, l + c, full)] += f(at(i, j, l, s), at(a, b, c, ks));
                        }
                    }
                }
            }
        }
    }
    let _ = x;
    let _ = k;
    let o: Shape = [
        olen(mode, s[0], ks[0]),
        olen(mode, s[1], ks[1]),
        olen(mode, s[2], ks[2]),
    ];
    let mut out = Vec::new();
    for i in 0..o[0] {
        for j in 0..o[1] {
            for l in 0..o[2] {
                let t = at(
                    i + start(mode, ks[0]),
                    j + start(mode, ks[1]),
                    l + start(mode, ks[2]),
                    full,
                );
                out.push(v[t]);
            }
        }
    }
    out
}

const CASES: [(Shape, Shape); 3] = [
    ([4, 5, 6], [2, 3, 2]),
    ([3, 1, 7], [3, 1, 4]),
    ([5, 4, 3], [1, 4, 3]),
];
const MODES: [Mode; 3] = [Mode::Full, Mode::Same, Mode::Valid];

#[test]
fn linear_matches_the_definition_in_each_mode() {
    for (s, ks) in CASES {
        let x = signal(s.iter().product(), 0.37);
        let k = signal(ks.iter().product(), 0.91);
        for mode in MODES {
            let want = definition(&x, s, &k, ks, mode, |a, b| x[a] * k[b]);
            let n = output_len_3d(s, ks, mode).unwrap();
            assert_eq!(n, want.len());
            let mut out = vec![0.0; n];
            assert_eq!(convolve_3d(&x, s, &k, ks, mode, &mut out), Ok(n));
            for (a, b) in out.iter().zip(&want) {
                assert!((a - b).abs() < 1e-12, "{s:?} {ks:?} {mode:?}");
            }
        }
    }
}

#[test]
fn circular_matches_the_definition() {
    let (s, ks) = ([3, 4, 5], [2, 4, 3]);
    let x = signal(60, 0.4);
    let k = signal(24, 0.8);
    let mut out = vec![0.0; 60];
    assert_eq!(circular_convolve_3d(&x, s, &k, ks, &mut out), Ok(60));
    for t in 0..3 {
        for u in 0..4 {
            for v in 0..5 {
                let mut sum = 0.0;
                for a in 0..2 {
                    for b in 0..4 {
                        for c in 0..3 {
                            let (i, j, l) = (
                                (t + 3 - a % 3) % 3,
                                (u + 4 - b % 4) % 4,
                                (v + 5 - c % 5) % 5,
                            );
                            sum += k[at(a, b, c, ks)] * x[at(i, j, l, s)];
                        }
                    }
                }
                assert!((out[at(t, u, v, s)] - sum).abs() < 1e-12);
            }
        }
    }
}

#[test]
fn input_errors_name_the_argument() {
    let mut out = vec![0.0; 100];
    let x = [1.0; 6];
    let r = |e: Result<usize, Error>| match e {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        r(convolve_3d(
            &x,
            [1, 2, 4],
            &[1.0],
            [1, 1, 1],
            Mode::Full,
            &mut out
        )),
        "shape"
    );
    assert_eq!(
        r(convolve_3d(
            &x,
            [1, 2, 3],
            &[1.0],
            [1, 1, 2],
            Mode::Full,
            &mut out
        )),
        "k_shape"
    );
    assert_eq!(
        r(convolve_3d(
            &x,
            [1, 2, 3],
            &[1.0; 4],
            [1, 1, 4],
            Mode::Valid,
            &mut out
        )),
        "k"
    );
    assert_eq!(
        r(convolve_3d(
            &x,
            [1, 2, 3],
            &[1.0],
            [1, 1, 1],
            Mode::Full,
            &mut out[..2]
        )),
        "out"
    );
    assert_eq!(
        r(circular_convolve_3d(
            &x,
            [1, 2, 3],
            &[1.0; 8],
            [2, 2, 2],
            &mut out
        )),
        "k_shape"
    );
    assert_eq!(
        r(circular_convolve_3d(
            &[],
            [1, 1, 1],
            &[1.0],
            [1, 1, 1],
            &mut out
        )),
        "x"
    );
}

#[test]
fn uncertainty_agrees_with_the_direct_sum_of_squares() {
    let (s, ks) = ([3, 4, 5], [2, 2, 3]);
    let x = signal(60, 0.4);
    let k = signal(12, 0.8);
    let sx: Vec<f64> = signal(60, 1.3).iter().map(|v| v.abs() + 0.05).collect();
    let sk: Vec<f64> = signal(12, 2.1).iter().map(|v| v.abs() + 0.01).collect();
    for mode in MODES {
        let want = definition(&x, s, &k, ks, mode, |a, b| {
            sx[a] * sx[a] * k[b] * k[b]
                + x[a] * x[a] * sk[b] * sk[b]
                + sx[a] * sx[a] * sk[b] * sk[b]
        });
        let n = output_len_3d(s, ks, mode).unwrap();
        let (mut out, mut plain) = (vec![0.0; n], vec![0.0; n]);
        let (mut std, mut work) = (vec![0.0; n], vec![0.0; u3_work_len(s, ks, mode).unwrap()]);
        let sd = StdDevs {
            std_dev: &sx,
            std_dev_k: &sk,
        };
        assert_eq!(
            convolve_3d_u(&x, s, &k, ks, sd, mode, &mut out, &mut std, &mut work),
            Ok(n)
        );
        convolve_3d(&x, s, &k, ks, mode, &mut plain).unwrap();
        for ((a, b), (u, w)) in out.iter().zip(&plain).zip(std.iter().zip(&want)) {
            assert_eq!(a.to_bits(), b.to_bits());
            assert!((u - w.sqrt()).abs() < 1e-12 * (1.0 + u.abs()));
        }
        let (z, one) = ([0.0], [0.0]);
        let sd = StdDevs {
            std_dev: &z,
            std_dev_k: &one,
        };
        convolve_3d_u(&x, s, &k, ks, sd, mode, &mut out, &mut std, &mut work).unwrap();
        assert!(std.iter().all(|v| *v == 0.0));
    }
}

#[test]
fn bad_std_dev_names_std_dev() {
    let (s, ks) = ([1, 1, 3], [1, 1, 2]);
    let (x, k) = ([1.0, 2.0, 3.0], [1.0, 1.0]);
    let (mut out, mut std, mut work) = ([0.0; 4], [0.0; 4], [0.0; 20]);
    for bad in [
        vec![-1.0],
        vec![f64::NAN],
        vec![f64::INFINITY],
        vec![0.1, 0.1],
    ] {
        let sd = StdDevs {
            std_dev: &bad,
            std_dev_k: &[0.0],
        };
        let r = convolve_3d_u(&x, s, &k, ks, sd, Mode::Full, &mut out, &mut std, &mut work);
        assert!(
            matches!(
                r,
                Err(Error::InvalidInput {
                    name: "std_dev",
                    ..
                })
            ),
            "{bad:?}"
        );
    }
    let sd = StdDevs {
        std_dev: &[0.1],
        std_dev_k: &[-0.1],
    };
    let r = convolve_3d_u(&x, s, &k, ks, sd, Mode::Full, &mut out, &mut std, &mut work);
    assert!(matches!(
        r,
        Err(Error::InvalidInput {
            name: "std_dev_k",
            ..
        })
    ));
}
