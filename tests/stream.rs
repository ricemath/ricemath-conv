//! Replay of the fixture rows of `overlap_save` (routes O and X), and the route P properties.

mod common;

use ricemath_conv::fftconv::fftconvolve;
use ricemath_conv::mode::{Mode, fft_scratch_len, stream_scratch_len};
use ricemath_conv::stream::{OverlapSave, overlap_save};
use ricemath_conv::{Complex, Error, Sample};

struct Runner;
impl common::Run for Runner {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let (nk, block) = (c.k.len(), c.block());
        let n = if nk == 0 || block == 0 {
            1
        } else {
            stream_scratch_len(nk, block).unwrap()
        };
        let mut scratch = vec![Complex::ZERO; n];
        let mut history = vec![S::ZERO; nk.saturating_sub(1)];
        let mut out = vec![S::ZERO; c.out];
        overlap_save(&c.x, &c.k, block, &mut out, &mut scratch, &mut history).map(|n| {
            out.truncate(n);
            out
        })
    }
}

#[test]
fn overlap_save_replays_its_rows() {
    assert_eq!(
        common::replay::<f64, _>("overlap_save", &Runner).counts(),
        (20, 4, 16)
    );
    assert_eq!(
        common::replay::<f32, _>("overlap_save", &Runner).counts(),
        (20, 4, 16)
    );
}

/// Test numbers: a smooth signal.
fn signal(n: usize, a: f64) -> Vec<f64> {
    (0..n)
        .map(|i| libm::sin(a * f64::from(u32::try_from(i).unwrap())) + 0.25)
        .collect()
}

fn stream(x: &[f64], k: &[f64], block: usize, splits: &[usize]) -> Vec<f64> {
    let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), block).unwrap()];
    let mut history = vec![0.0; k.len() - 1];
    let mut s = OverlapSave::new(k, block, &mut scratch, &mut history).unwrap();
    let clamped: Vec<usize> = splits.iter().map(|m| (*m).min(block)).collect();
    run_stream(&mut s, x, &clamped, k.len())
}

fn run_stream(s: &mut OverlapSave<'_, f64>, x: &[f64], splits: &[usize], nk: usize) -> Vec<f64> {
    let mut out = vec![0.0; x.len() + nk - 1];
    let (mut at, mut i) = (0, 0);
    while at < x.len() {
        let m = splits[i % splits.len()].min(x.len() - at);
        i += 1;
        let chunk = x.get(at..at + m).unwrap();
        let dst = out.get_mut(at..at + m).unwrap();
        assert_eq!(s.process(chunk, dst), Ok(m));
        at += m;
    }
    let dst = out.get_mut(at..).unwrap();
    assert_eq!(s.flush(dst), Ok(nk - 1));
    out
}

fn one_shot(x: &[f64], k: &[f64], block: usize) -> Vec<f64> {
    let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), block).unwrap()];
    let mut history = vec![0.0; k.len() - 1];
    let mut out = vec![0.0; x.len() + k.len() - 1];
    let n = overlap_save(x, k, block, &mut out, &mut scratch, &mut history).unwrap();
    assert_eq!(n, out.len());
    out
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|y| y.to_bits()).collect()
}

#[test]
fn block_splits_equal_the_one_shot_bit_for_bit() {
    let x = signal(100, 0.37);
    let k = signal(9, 1.1);
    for block in [1, 2, 3, 7, 16, 64] {
        let want = bits(&one_shot(&x, &k, block));
        assert_eq!(
            bits(&stream(&x, &k, block, &[block])),
            want,
            "block {block}"
        );
        // A different split gives different windows, so only the norm bound holds.
        let other = stream(&x, &k, block, &[1, block, 2]);
        let e: f64 = other
            .iter()
            .zip(&one_shot(&x, &k, block))
            .map(|(a, b)| (a - b) * (a - b))
            .sum();
        assert!(e.sqrt() <= 1e-13, "uneven {block}");
    }
}

#[test]
fn equals_fftconvolve_within_the_norm_bound() {
    let x = signal(100, 0.37);
    let k = signal(9, 1.1);
    let mut s = vec![Complex::ZERO; fft_scratch_len(100, 9).unwrap()];
    let mut want = vec![0.0; 108];
    fftconvolve(&x, &k, Mode::Full, &mut want, &mut s).unwrap();
    let nx: f64 = x.iter().map(|v| v * v).sum::<f64>().sqrt();
    let nk: f64 = k.iter().map(|v| v * v).sum::<f64>().sqrt();
    for block in [1, 2, 3, 7, 16, 64] {
        let got = one_shot(&x, &k, block);
        let e: f64 = got.iter().zip(&want).map(|(a, b)| (a - b) * (a - b)).sum();
        let n = (block + 8).next_power_of_two();
        let lg = f64::from(n.ilog2()).max(1.0);
        assert!(
            e.sqrt() <= 8.0 * f64::EPSILON * lg * nx * nk,
            "block {block}"
        );
    }
}

#[test]
fn a_second_stream_after_flush_repeats_the_first() {
    let x = signal(50, 0.5);
    let k = signal(5, 0.9);
    let mut scratch = vec![Complex::ZERO; stream_scratch_len(5, 7).unwrap()];
    let mut history = vec![0.0; 4];
    let mut s = OverlapSave::new(&k, 7, &mut scratch, &mut history).unwrap();
    let a = run_stream(&mut s, &x, &[7], 5);
    let b = run_stream(&mut s, &x, &[7], 5);
    assert_eq!(bits(&a), bits(&b));
}

#[test]
fn a_kernel_longer_than_the_block_works() {
    let x = signal(40, 0.3);
    let k = signal(20, 0.8);
    let got = stream(&x, &k, 3, &[3]);
    let mut want = vec![0.0; 59];
    let mut direct = vec![0.0; 59];
    ricemath_conv::direct::convolve(&x, &k, Mode::Full, &mut direct).unwrap();
    want.copy_from_slice(&direct);
    for (a, b) in got.iter().zip(&want) {
        assert!((a - b).abs() < 1e-12);
    }
}

fn name(e: &Result<impl Sized, Error>) -> &'static str {
    match *e {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    }
}

#[test]
fn input_rules() {
    let k = [1.0, 2.0, 3.0];
    let mut sc = vec![Complex::ZERO; stream_scratch_len(3, 4).unwrap()];
    let mut h = [0.0; 2];
    assert_eq!(name(&OverlapSave::new(&[], 4, &mut sc, &mut h)), "k");
    assert_eq!(name(&OverlapSave::new(&k, 0, &mut sc, &mut h)), "block");
    let mut short = vec![Complex::ZERO; 3];
    assert_eq!(
        name(&OverlapSave::new(&k, 4, &mut short, &mut h)),
        "scratch"
    );
    let mut bad = [0.0; 3];
    assert_eq!(name(&OverlapSave::new(&k, 4, &mut sc, &mut bad)), "history");
    let mut s = OverlapSave::new(&k, 4, &mut sc, &mut h).unwrap();
    let mut out = [0.0; 5];
    assert_eq!(name(&s.process(&[], &mut out)), "input");
    assert_eq!(name(&s.process(&[1.0; 5], &mut out)), "input");
    assert_eq!(name(&s.process(&[1.0; 3], &mut out[..2])), "output");
    assert_eq!(name(&s.flush(&mut out[..1])), "output");
}
