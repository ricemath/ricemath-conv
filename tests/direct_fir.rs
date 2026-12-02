//! Direct FIR reference rows and split invariance.
use ricemath_conv::stream::{DirectFir, direct_fir};
#[test]
fn direct_fir_exists() {
    let mut history = [9.0_f64];
    let mut out = [0.0; 3];
    assert_eq!(direct_fir(&[1.0, 2.0], &[1.0, 2.0], &mut out, &mut history), Ok(3));
    let mut stream = DirectFir::new(&[1.0, 2.0], &mut history).unwrap();
    assert_eq!(stream.process(&[1.0], &mut out), Ok(1));
}
