//! Exact integer convolution (route P: the direct sum in `i128`, written in this file).
use ricemath_conv::Error;
use ricemath_conv::exact::{convolve_exact, exact_scratch_len};

/// Test numbers made by a linear congruential formula, in `[-m, m]`.
fn numbers(n: usize, seed: u64, m: i64) -> Vec<i64> {
    let mut s = seed;
    (0..n)
        .map(|_| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let span = u64::try_from(2 * i128::from(m) + 1).unwrap();
            i64::try_from(i128::from((s >> 11) % span) - i128::from(m)).unwrap()
        })
        .collect()
}

fn definition(x: &[i64], k: &[i64]) -> Vec<i128> {
    let mut v = vec![0_i128; x.len() + k.len() - 1];
    for (i, a) in x.iter().enumerate() {
        for (j, b) in k.iter().enumerate() {
            v[i + j] += i128::from(*a) * i128::from(*b);
        }
    }
    v
}

fn run(x: &[i64], k: &[i64]) -> Result<Vec<i128>, Error> {
    let mut out = vec![0_i128; x.len() + k.len() - 1];
    let mut scratch = vec![0_u64; exact_scratch_len(x.len(), k.len())?];
    convolve_exact(x, k, &mut out, &mut scratch)?;
    Ok(out)
}

#[test]
fn equals_direct_sum_for_random_integers() {
    for (nx, nk, m, seed) in [
        (5, 3, 1_000, 1),
        (100, 70, 1 << 40, 2),
        (33, 200, 1 << 20, 3),
        (300, 40, 1 << 58, 4),
        (64, 64, i64::MAX >> 6, 5),
        (1000, 33, 1 << 30, 6),
    ] {
        let x = numbers(nx, seed, m);
        let k = numbers(nk, seed + 100, m);
        assert_eq!(run(&x, &k).unwrap(), definition(&x, &k), "{nx} {nk} {m}");
    }
}

#[test]
fn direct_limit_edge_and_extremes() {
    for n in [31, 32, 33, 34] {
        let x = numbers(n + 5, 9, 1 << 50);
        let k = numbers(n, 10, 1 << 50);
        assert_eq!(run(&x, &k).unwrap(), definition(&x, &k));
    }
    let x = vec![i64::MIN; 40];
    let k = vec![1_i64; 40];
    assert_eq!(run(&x, &k).unwrap(), definition(&x, &k));
    let x = vec![i64::MAX; 60];
    let k = vec![-1_i64, 1];
    assert_eq!(run(&x, &k).unwrap(), definition(&x, &k));
}

#[test]
fn error_when_the_result_can_pass_i128() {
    let x = vec![i64::MAX; 4];
    let mut out = [0_i128; 7];
    let r = convolve_exact(&x, &x, &mut out, &mut []);
    assert!(matches!(r, Err(Error::InvalidInput { name: "x", .. })));
    assert_eq!(out, [0; 7]);
    let big = vec![i64::MIN; 40];
    let mut out = vec![0_i128; 79];
    assert!(convolve_exact(&big, &big, &mut out, &mut []).is_err());
    assert_eq!(out, vec![0; 79]);
}

#[test]
fn input_errors() {
    let mut out = [0_i128; 3];
    assert!(matches!(
        convolve_exact(&[], &[1], &mut out, &mut []),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        convolve_exact(&[1], &[], &mut out, &mut []),
        Err(Error::InvalidInput { name: "k", .. })
    ));
    assert!(matches!(
        convolve_exact(&[1, 2], &[1, 2], &mut out[..2], &mut []),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let x = numbers(100, 1, 5);
    let mut out = vec![0_i128; 199];
    assert!(matches!(
        convolve_exact(&x, &x, &mut out, &mut [0; 10]),
        Err(Error::InvalidInput {
            name: "scratch",
            ..
        })
    ));
    assert_eq!(exact_scratch_len(3, 3), Ok(0));
}
