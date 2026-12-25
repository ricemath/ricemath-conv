//! The vector kernels (feature `simd`) give the same bits as the one-value loop.
#![cfg(feature = "simd")]

use ricemath_conv::direct::{convolve, correlate};
use ricemath_conv::{Mode, output_len};

// Own copy of the one-value loop: output `t` of the full result, summed in increasing `j`.
fn reference<T>(x: &[T], k: &[T], mode: Mode, correlation: bool) -> Vec<T>
where
    T: Copy + core::ops::Add<Output = T> + core::ops::Mul<Output = T> + Default,
{
    let (nx, nk) = (x.len(), k.len());
    let start = match mode {
        Mode::Full => 0,
        Mode::Same => (nk - 1) / 2,
        Mode::Valid => nk - 1,
    };
    let n = output_len(nx, nk, mode).unwrap();
    (0..n)
        .map(|i| {
            let t = start + i;
            let mut acc = T::default();
            for j in t.saturating_sub(nx - 1)..=t.min(nk - 1) {
                let a = if correlation { k[nk - 1 - j] } else { k[j] };
                acc = acc + a * x[t - j];
            }
            acc
        })
        .collect()
}

macro_rules! cases {
    ($name:ident, $t:ty, $big:expr) => {
        fn $name() {
            let table: [$t; 12] = [
                0.5,
                -0.0,
                0.0,
                -1.75,
                <$t>::from_bits(1),
                -<$t>::from_bits(3),
                <$t>::MIN_POSITIVE,
                $big,
                -$big,
                0.1,
                3.0,
                -0.3,
            ];
            let pick = |seed: usize, i: usize| table[(i * 7 + seed * 5 + i / 3) % table.len()];
            for nx in 1..=70 {
                for nk in 1..=40 {
                    let x: Vec<$t> = (0..nx).map(|i| pick(1, i)).collect();
                    let k: Vec<$t> = (0..nk).map(|i| pick(2, i)).collect();
                    for mode in [Mode::Full, Mode::Same, Mode::Valid] {
                        if mode == Mode::Valid && nk > nx {
                            continue;
                        }
                        for correlation in [false, true] {
                            let want = reference(&x, &k, mode, correlation);
                            let mut got = vec![<$t>::default(); want.len()];
                            let run = if correlation { correlate } else { convolve };
                            assert_eq!(run(&x, &k, mode, &mut got), Ok(want.len()));
                            for (i, (a, b)) in want.iter().zip(&got).enumerate() {
                                assert_eq!(
                                    a.to_bits(),
                                    b.to_bits(),
                                    "nx {nx} nk {nk} {mode:?} corr {correlation} out {i}"
                                );
                            }
                        }
                    }
                }
            }
        }
    };
}
cases!(all_f64, f64, 1.0e100);
cases!(all_f32, f32, 1.0e15);

#[test]
fn bits_equal_f64() {
    all_f64();
}

#[test]
fn bits_equal_f32() {
    all_f32();
}

macro_rules! non_finite {
    ($name:ident, $t:ty) => {
        #[test]
        fn $name() {
            for special in [<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY] {
                let mut x: Vec<$t> = (0..60_u8).map(|i| 0.25 + <$t>::from(i)).collect();
                let mut k: Vec<$t> = (0..20_u8).map(|i| 1.5 - <$t>::from(i)).collect();
                x[30] = special;
                k[7] = special;
                for correlation in [false, true] {
                    let want = reference(&x, &k, Mode::Full, correlation);
                    let mut got = vec![<$t>::default(); want.len()];
                    let run = if correlation { correlate } else { convolve };
                    assert_eq!(run(&x, &k, Mode::Full, &mut got), Ok(want.len()));
                    for (a, b) in want.iter().zip(&got) {
                        assert_eq!(a.to_bits(), b.to_bits());
                    }
                }
            }
        }
    };
}
non_finite!(non_finite_f64, f64);
non_finite!(non_finite_f32, f32);
