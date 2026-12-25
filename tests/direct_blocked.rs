//! Bitwise scalar regression and an opt-in direct convolution timing check.
use core::hint::black_box;
use core::time::Duration;
use std::time::Instant;

use ricemath_conv::direct::{convolve, correlate};
use ricemath_conv::{Complex, Float, Mode, Sample, output_len};

// Copy of the original direct sum, kept independent of the blocked implementation.
fn scalar_sum<S: Sample>(x: &[S], k: &[S], t: usize, correlation: bool) -> S {
    let nx = x.len();
    let nk = k.len();
    let jlo = t.saturating_sub(nx - 1);
    let jhi = t.min(nk - 1);
    let xs = x.get(t - jhi..=t - jlo).unwrap_or(&[]);
    if correlation {
        let ks = k.get(nk - 1 - jhi..=nk - 1 - jlo).unwrap_or(&[]);
        ks.iter()
            .rev()
            .zip(xs.iter().rev())
            .fold(S::ZERO, |acc, (a, b)| acc + a.conj() * *b)
    } else {
        let ks = k.get(jlo..=jhi).unwrap_or(&[]);
        ks.iter()
            .zip(xs.iter().rev())
            .fold(S::ZERO, |acc, (a, b)| acc + *a * *b)
    }
}

fn scalar<S: Sample>(x: &[S], k: &[S], mode: Mode, out: &mut [S], correlation: bool) {
    let start = match mode {
        Mode::Full => 0,
        Mode::Same => (k.len() - 1) / 2,
        Mode::Valid => k.len() - 1,
    };
    for (i, o) in out
        .iter_mut()
        .take(output_len(x.len(), k.len(), mode).unwrap())
        .enumerate()
    {
        *o = scalar_sum(x, k, start + i, correlation);
    }
}

fn check<S: Sample>(x: &[S], k: &[S], equal: impl Fn(S::Real, S::Real) -> bool) {
    for mode in [Mode::Full, Mode::Same, Mode::Valid] {
        if mode == Mode::Valid && k.len() > x.len() {
            continue;
        }
        for correlation in [false, true] {
            let n = output_len(x.len(), k.len(), mode).unwrap();
            let mut old =
                vec![S::from_complex(Complex::new(S::Real::from_f64(-7.0), S::Real::ZERO)); n + 3];
            let mut new = old.clone();
            scalar(x, k, mode, &mut old, correlation);
            let run = if correlation { correlate } else { convolve };
            assert_eq!(run(x, k, mode, &mut new), Ok(n));
            for (i, (a, b)) in old.iter().zip(&new).enumerate() {
                let a = a.to_complex();
                let b = b.to_complex();
                assert!(equal(a.re, b.re), "real {i}: {a:?} vs {b:?}");
                assert!(equal(a.im, b.im), "imaginary {i}: {a:?} vs {b:?}");
            }
        }
    }
}

macro_rules! bit_cases {
    ($name:ident, $t:ty) => {
        #[test]
        fn $name() {
            let values: [$t; 16] = [
                0.0,
                -0.0,
                0.1,
                -0.3,
                1.25,
                <$t>::MIN_POSITIVE,
                <$t>::from_bits(1),
                -<$t>::from_bits(1),
                <$t>::INFINITY,
                <$t>::NEG_INFINITY,
                <$t>::NAN,
                -<$t>::NAN,
                <$t>::from_bits(<$t>::NAN.to_bits() | 1),
                <$t>::from_bits(<$t>::NAN.to_bits() | 17),
                <$t>::MAX,
                -<$t>::MAX,
            ];
            for nx in [1, 15, 16, 17, 31, 32, 33, 65, 97] {
                for nk in [1, 2, 15, 16, 17, 32, 64, 99] {
                    let x: Vec<$t> = (0..nx).map(|i| values[i % 8]).collect();
                    let k: Vec<$t> = (0..nk).map(|i| values[(i + 3) % 8]).collect();
                    check(&x, &k, |a: $t, b| a.to_bits() == b.to_bits());
                    let cx: Vec<_> = x
                        .iter()
                        .enumerate()
                        .map(|(i, &v)| Complex::new(v, values[(i + 2) % 8]))
                        .collect();
                    let ck: Vec<_> = k
                        .iter()
                        .enumerate()
                        .map(|(i, &v)| Complex::new(v, values[(i + 5) % 8]))
                        .collect();
                    check(&cx, &ck, |a: $t, b| a.to_bits() == b.to_bits());
                }
            }
            let x: Vec<$t> = (0..97).map(|i| values[i % values.len()]).collect();
            let k: Vec<$t> = (0..33).map(|i| values[(i + 9) % values.len()]).collect();
            check(&x, &k, |a: $t, b| a.to_bits() == b.to_bits());
            // Place each exceptional value in isolation and in both operands.
            for v in values {
                let mut x = vec![0.25; 97];
                let mut k = vec![-0.75; 17];
                x[40] = v;
                k[8] = v;
                check(&x, &k, |a: $t, b| a.to_bits() == b.to_bits());
                let cx: Vec<_> = x.iter().map(|&a| Complex::new(a, v)).collect();
                let ck: Vec<_> = k.iter().map(|&a| Complex::new(v, a)).collect();
                check(&cx, &ck, |a: $t, b| a.to_bits() == b.to_bits());
            }
        }
    };
}
bit_cases!(scalar_bits_f32, f32);
bit_cases!(scalar_bits_f64, f64);

fn measure(mut run: impl FnMut()) -> Duration {
    for _ in 0..5 {
        run();
    }
    let mut times = Vec::new();
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..32 {
            run();
        }
        times.push(start.elapsed() / 32);
    }
    times.sort_unstable();
    times[4]
}

#[test]
#[ignore = "timing check: run explicitly in release mode on an idle CPU"]
fn benchmark_10000_by_64() {
    let x: Vec<f64> = (0..10_000)
        .map(|i| f64::from(i % 97) / 97.0 - 0.5)
        .collect();
    let k: Vec<f64> = (0..64).map(|i| f64::from(i % 13) / 13.0 - 0.5).collect();
    let mut out = vec![0.0; x.len() + k.len() - 1];
    for correlation in [false, true] {
        let before = measure(|| {
            scalar(
                black_box(&x),
                black_box(&k),
                Mode::Full,
                black_box(&mut out),
                correlation,
            );
            black_box(&out);
        });
        let run = if correlation { correlate } else { convolve };
        let after = measure(|| {
            run(
                black_box(&x),
                black_box(&k),
                Mode::Full,
                black_box(&mut out),
            )
            .unwrap();
            black_box(&out);
        });
        let ratio = before.as_secs_f64() / after.as_secs_f64();
        println!(
            "correlation={correlation}: scalar={before:?}, blocked={after:?}, speedup={ratio:.3}"
        );
        assert!(ratio >= 3.0, "speedup {ratio:.3} is below 3");
    }
}

#[test]
fn direct_filtering_example() {
    let mut out = [0.0_f64; 4];
    for run in [convolve, correlate] {
        assert_eq!(
            run(&[1.0, 2.0, 3.0], &[1.0, 1.0], Mode::Full, &mut out),
            Ok(4)
        );
        assert_eq!(
            out.map(f64::to_bits),
            [1.0_f64, 3.0, 5.0, 3.0].map(f64::to_bits)
        );
    }
}

// Timing of the blocked direct sums for the sizes of the vector-kernel decision. Run it with and
// without `--features simd` and compare the printed lines.
#[test]
#[ignore = "timing check: run explicitly in release mode on an idle CPU"]
fn benchmark_simd_sizes() {
    fn one<S: Sample>(name: &str, nx: usize, nk: usize, make: impl Fn(usize) -> S) {
        let x: Vec<S> = (0..nx).map(&make).collect();
        let k: Vec<S> = (0..nk).map(|i| make(i * 3 + 1)).collect();
        let mut out = vec![S::ZERO; nx + nk - 1];
        for correlation in [false, true] {
            let run = if correlation { correlate } else { convolve };
            let time = measure(|| {
                run(
                    black_box(&x),
                    black_box(&k),
                    Mode::Full,
                    black_box(&mut out),
                )
                .unwrap();
                black_box(&out);
            });
            println!(
                "simd={} {name} {nx}x{nk} correlation={correlation}: {:.3} us",
                cfg!(feature = "simd"),
                time.as_secs_f64() * 1e6
            );
        }
    }
    one::<f64>("f64", 10_000, 64, |i| {
        f64::from((i % 97) as u32) / 97.0 - 0.5
    });
    one::<f64>("f64", 1_000, 16, |i| {
        f64::from((i % 97) as u32) / 97.0 - 0.5
    });
    one::<f32>("f32", 10_000, 64, |i| {
        f32::from((i % 97) as u16) / 97.0 - 0.5
    });
    one::<f32>("f32", 1_000, 16, |i| {
        f32::from((i % 97) as u16) / 97.0 - 0.5
    });
}
