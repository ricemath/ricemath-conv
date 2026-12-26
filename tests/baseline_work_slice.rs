//! Work slices longer than the minimum: `baseline_asls` gives the same bits with a work slice of
//! the minimum length, of the minimum plus 1 and of 10 times the minimum. Each test follows a
//! Given / When / Then comment.
use ricemath_conv::baseline::{baseline_asls, baseline_asls_work_len};

fn signal(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| {
            let t = f64::from(u32::try_from(i).unwrap());
            0.01 * t + 2.0 * (0.3 * t).sin() + if i % 17 == 5 { 4.0 } else { 0.0 }
        })
        .collect()
}

fn signal_f32(n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| {
            let t = f32::from(u16::try_from(i).unwrap());
            0.01 * t + 2.0 * (0.3 * t).sin() + if i % 17 == 5 { 4.0 } else { 0.0 }
        })
        .collect()
}

#[test]
fn baseline_asls_f64_same_bits_for_any_work_length() {
    // Given a signal of 40 points and three work slices: minimum, minimum plus 1, 10 times minimum
    let n = 40;
    let y = signal(n);
    let need = baseline_asls_work_len(n).unwrap();
    let mut reference: Option<(Vec<u64>, Vec<u64>, usize)> = None;
    for len in [need, need + 1, 10 * need] {
        // When the baseline is fitted with that work slice
        let mut work = vec![0.0_f64; len];
        let mut b = vec![0.0_f64; n];
        let mut c = vec![0.0_f64; n];
        let done = baseline_asls(&y, 100.0, 0.01, 100, 1e-9, &mut b, &mut c, &mut work).unwrap();
        let bits = (
            b.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            c.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            done,
        );
        // Then the result has the same bits as with the minimum work slice
        match &reference {
            None => reference = Some(bits),
            Some(r) => assert_eq!(&bits, r, "work length {len}"),
        }
    }
}

#[test]
fn baseline_asls_f32_same_bits_for_any_work_length() {
    // Given a f32 signal of 40 points and the three work lengths
    let n = 40;
    let y: Vec<f32> = signal_f32(n);
    let need = baseline_asls_work_len(n).unwrap();
    let mut reference: Option<(Vec<u32>, Vec<u32>, usize)> = None;
    for len in [need, need + 1, 10 * need] {
        // When the f32 baseline is fitted with that work slice (work is always f64)
        let mut work = vec![0.0_f64; len];
        let mut b = vec![0.0_f32; n];
        let mut c = vec![0.0_f32; n];
        let done = baseline_asls(
            &y, 100.0_f32, 0.01_f32, 100, 1e-5_f32, &mut b, &mut c, &mut work,
        )
        .unwrap();
        let bits = (
            b.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            c.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            done,
        );
        // Then the result has the same bits as with the minimum work slice
        match &reference {
            None => reference = Some(bits),
            Some(r) => assert_eq!(&bits, r, "work length {len}"),
        }
    }
}
