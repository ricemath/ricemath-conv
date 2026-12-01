//! Replay of the exact rows of the length helpers (routes O and X), and their route P
//! properties.

mod common;

use ricemath_conv::mode::{
    fft_len, fft_scratch_len, oa_block_len, oa_scratch_len, output_len, stream_scratch_len,
    wiener_scratch_len,
};
use ricemath_conv::{Error, Mode};

struct Len;
impl common::Run for Len {
    fn exact(&self, a: &[&str]) -> Result<String, Error> {
        let u = |i: usize| common::usize_of(a[i]);
        output_len(u(0), u(1), common::mode_of(a[2])).map(|v| v.to_string())
    }
}

/// A two-argument helper `fn(usize, usize)`.
struct Two(fn(usize, usize) -> Result<usize, Error>);
impl common::Run for Two {
    fn exact(&self, a: &[&str]) -> Result<String, Error> {
        (self.0)(common::usize_of(a[0]), common::usize_of(a[1])).map(|v| v.to_string())
    }
}

struct Wiener;
impl common::Run for Wiener {
    fn exact(&self, a: &[&str]) -> Result<String, Error> {
        wiener_scratch_len(common::usize_of(a[0])).map(|v| v.to_string())
    }
}

fn counts(f: &str, r: &impl common::Run) -> (usize, usize, usize) {
    common::replay::<f64, _>(f, r).counts()
}

#[test]
fn length_helpers_replay_their_rows() {
    assert_eq!(counts("output_len", &Len), (330, 57, 164));
    assert_eq!(counts("fft_len", &Two(fft_len)), (110, 6, 0));
    assert_eq!(
        counts("fft_scratch_len", &Two(fft_scratch_len)),
        (110, 8, 0)
    );
    assert_eq!(counts("oa_block_len", &Two(oa_block_len)), (110, 6, 0));
    assert_eq!(counts("oa_scratch_len", &Two(oa_scratch_len)), (110, 7, 0));
    assert_eq!(
        counts("stream_scratch_len", &Two(stream_scratch_len)),
        (110, 8, 0)
    );
    assert_eq!(counts("wiener_scratch_len", &Wiener), (11, 5, 0));
}

#[test]
fn lengths_follow_their_definitions() {
    for nx in 1..40 {
        for nk in 1..40 {
            let full = nx + nk - 1;
            assert_eq!(output_len(nx, nk, Mode::Full), Ok(full));
            assert_eq!(output_len(nx, nk, Mode::Same), Ok(nx));
            let l = fft_len(nx, nk).unwrap();
            assert!(l.is_power_of_two() && l >= full && l < 2 * full.max(1));
            assert_eq!(fft_scratch_len(nx, nk), Ok(2 * l + l / 2));
            let b = oa_block_len(nx, nk).unwrap();
            assert!(b.is_power_of_two() && b >= nk && b <= l);
            assert_eq!(oa_scratch_len(nx, nk), Ok(2 * b + b / 2));
        }
    }
}
