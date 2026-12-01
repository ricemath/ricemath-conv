//! Fixture replay (routes O and X) and overlap-add properties (route P).
mod common;

use ricemath_conv::mode::{fft_scratch_len, oa_block_len, oa_scratch_len, output_len};
use ricemath_conv::overlap_add::{oaconvolve, oacorrelate};
use ricemath_conv::{Complex, Error, Float, Mode, Sample};

fn scratch<S: Sample>(c: &common::Case<S>) -> Vec<Complex<S::Real>> {
    vec![Complex::ZERO; oa_scratch_len(c.x.len().max(1), c.k.len().max(1)).unwrap()]
}

struct Conv;
impl common::Run for Conv {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        oaconvolve(&c.x, &c.k, c.mode, &mut out, &mut scratch(c)).map(|n| {
            out.truncate(n);
            out
        })
    }
}

struct Corr;
impl common::Run for Corr {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        oacorrelate(&c.x, &c.k, c.mode, &mut out, &mut scratch(c)).map(|n| {
            out.truncate(n);
            out
        })
    }
}

#[test]
fn oaconvolve_replays_its_rows() {
    assert_eq!(common::replay::<f64, _>("oaconvolve", &Conv).counts(), (77, 5, 72));
    assert_eq!(common::replay::<f32, _>("oaconvolve", &Conv).counts(), (77, 5, 72));
}

#[test]
fn oacorrelate_replays_its_rows() {
    assert_eq!(common::replay::<f64, _>("oacorrelate", &Corr).counts(), (75, 5, 70));
    assert_eq!(common::replay::<f32, _>("oacorrelate", &Corr).counts(), (75, 5, 70));
}
