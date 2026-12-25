//! C exports of baseline correction and peaks: the reference files of `tests/data/` are replayed
#![cfg(test)]
//! through the C boundary, and one invalid input per group gives a named error.
use ricemath_conv_capi::*;

fn list(text: &str) -> Vec<f64> {
    text.split(',')
        .filter(|v| !v.is_empty())
        .map(|v| v.parse().unwrap())
        .collect()
}

fn rows(text: &'static str, name: &str) -> Vec<Vec<&'static str>> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|c| c[0] == name)
        .collect()
}

fn param(r: &[&str], i: usize) -> f64 {
    r[2 + i].parse().unwrap()
}

fn count(r: &[&str], i: usize) -> usize {
    r[2 + i]
        .parse::<f64>()
        .unwrap()
        .to_string()
        .parse()
        .unwrap()
}

fn detail_field(d: &RmConvErrorDetail) -> String {
    let bytes: Vec<u8> = d
        .field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect();
    String::from_utf8(bytes).unwrap()
}

const BASELINE: &str = include_str!("../../tests/data/baseline.tsv");
const PEAKS: &str = include_str!("../../tests/data/peaks.tsv");

// Given the two-range rows, when the C export runs, then the baseline is within 1e-12.
#[test]
fn two_ranges_replay() {
    let found = rows(BASELINE, "baseline_two_ranges");
    assert_ne!(found.len(), 0);
    for r in found {
        let (x, y, want) = (list(r[6]), list(r[7]), list(r[8]));
        let left = [param(&r, 0), param(&r, 1)];
        let right = [param(&r, 2), param(&r, 3)];
        let (mut b, mut c) = (vec![0.0; x.len()], vec![0.0; x.len()]);
        let (mut n, mut d) = (0, RmConvErrorDetail::default());
        // SAFETY: all buffers are live, disjoint and sized as stated.
        let code = unsafe {
            rm_conv_baseline_two_ranges(
                x.as_ptr(),
                x.len(),
                y.as_ptr(),
                y.len(),
                left.as_ptr(),
                right.as_ptr(),
                b.as_mut_ptr(),
                b.len(),
                c.as_mut_ptr(),
                c.len(),
                &raw mut n,
                &raw mut d,
            )
        };
        assert_eq!((code, n), (0, x.len()));
        for (p, q) in b.iter().zip(&want) {
            assert!((p - q).abs() <= 1e-12);
        }
    }
}

// Given the polynomial rows, when the C export runs, then the baseline is within 1e-8.
#[test]
fn polynomial_replay() {
    for r in rows(BASELINE, "baseline_polynomial") {
        let (x, y, want) = (list(r[6]), list(r[7]), list(r[8]));
        let (mut b, mut c) = (vec![0.0; x.len()], vec![0.0; x.len()]);
        let (mut n, mut d) = (0, RmConvErrorDetail::default());
        // SAFETY: all buffers are live, disjoint and sized as stated.
        let code = unsafe {
            rm_conv_baseline_polynomial(
                x.as_ptr(),
                x.len(),
                y.as_ptr(),
                y.len(),
                count(&r, 0),
                count(&r, 1),
                b.as_mut_ptr(),
                b.len(),
                c.as_mut_ptr(),
                c.len(),
                &raw mut n,
                &raw mut d,
            )
        };
        assert_eq!(code, 0);
        for (p, q) in b.iter().zip(&want) {
            assert!((p - q).abs() <= 1e-8);
        }
    }
}

// Given a degree above the limit, when the C export runs, then the error names `degree`.
#[test]
fn polynomial_rejects_bad_degree() {
    let x = [0.0_f64, 1.0, 2.0, 3.0];
    let (mut b, mut c) = ([0.0_f64; 4], [0.0_f64; 4]);
    let (mut n, mut d) = (0, RmConvErrorDetail::default());
    // SAFETY: all buffers are live, disjoint and sized as stated.
    let code = unsafe {
        rm_conv_baseline_polynomial(
            x.as_ptr(),
            4,
            x.as_ptr(),
            4,
            9,
            0,
            b.as_mut_ptr(),
            4,
            c.as_mut_ptr(),
            4,
            &raw mut n,
            &raw mut d,
        )
    };
    assert_eq!(rm_conv_error_kind(code), RM_CONV_INVALID_INPUT);
    assert_eq!(detail_field(&d), "degree");
}

// Given the penalized rows, when the C export runs, then it matches the core bit for bit.
#[test]
fn asls_matches_core() {
    for r in rows(BASELINE, "baseline_asls") {
        let y = list(r[7]);
        let m = y.len();
        let (lambda, p, tol, it) = (param(&r, 0), param(&r, 1), param(&r, 3), count(&r, 2));
        let mut wl = 0;
        let mut d = RmConvErrorDetail::default();
        // SAFETY: the out pointers are live.
        let wcode = unsafe { rm_conv_baseline_asls_work_len(m, &raw mut wl, &raw mut d) };
        assert_eq!(wcode, 0);
        let (mut b, mut c, mut w) = (vec![0.0; m], vec![0.0; m], vec![0.0; wl]);
        let (mut b2, mut c2, mut w2) = (vec![0.0; m], vec![0.0; m], vec![0.0; wl]);
        let want = ricemath_conv::baseline::baseline_asls(
            &y, lambda, p, it, tol, &mut b2, &mut c2, &mut w2,
        );
        let mut n = 0;
        // SAFETY: all buffers are live, disjoint and sized as stated.
        let code = unsafe {
            rm_conv_baseline_asls(
                y.as_ptr(),
                m,
                lambda,
                p,
                it,
                tol,
                b.as_mut_ptr(),
                m,
                c.as_mut_ptr(),
                m,
                w.as_mut_ptr(),
                wl,
                &raw mut n,
                &raw mut d,
            )
        };
        assert_eq!(code == 0, want.is_ok());
        assert_eq!(b.map_bits(), b2.map_bits());
    }
}

trait Bits {
    fn map_bits(&self) -> Vec<u64>;
}
impl Bits for Vec<f64> {
    fn map_bits(&self) -> Vec<u64> {
        self.iter().map(|v| v.to_bits()).collect()
    }
}

// Given the peak rows, when the C export runs, then index and bases are exact and the values agree.
#[test]
fn find_peaks_replay() {
    let all: Vec<_> = rows(PEAKS, "find_peaks")
        .into_iter()
        .filter(|r| r[1] != "gauss")
        .collect();
    assert_ne!(all.len(), 0);
    for r in &all {
        let (x, y, want) = (list(r[6]), list(r[7]), list(r[8]));
        let nan = f64::NAN;
        let pick = |i: usize| {
            if param(r, i).is_finite() {
                param(r, i)
            } else {
                nan
            }
        };
        let limits = [pick(3), pick(1), pick(2), nan, param(r, 0)];
        let mut peaks = vec![
            RmConvPeak {
                index: 0,
                position: 0.0,
                height: 0.0,
                fit_height: 0.0,
                prominence: 0.0,
                left_base: 0,
                right_base: 0,
                width: 0.0,
                left_x: 0.0,
                right_x: 0.0
            };
            x.len()
        ];
        let mut work = vec![0_usize; 8 * x.len() + 8];
        let (mut n, mut d) = (0, RmConvErrorDetail::default());
        // SAFETY: all buffers are live, disjoint and sized as stated.
        let code = unsafe {
            rm_conv_find_peaks(
                x.as_ptr(),
                x.len(),
                y.as_ptr(),
                y.len(),
                limits.as_ptr(),
                peaks.as_mut_ptr(),
                peaks.len(),
                work.as_mut_ptr(),
                work.len(),
                &raw mut n,
                &raw mut d,
            )
        };
        assert_eq!(code, 0, "{}", r[1]);
        assert_eq!(n * 10, want.len(), "{}", r[1]);
        for (p, w) in peaks.iter().zip(want.chunks(10)) {
            assert_eq!(
                (
                    p.index.to_string(),
                    p.left_base.to_string(),
                    p.right_base.to_string()
                ),
                (w[0].to_string(), w[5].to_string(), w[6].to_string())
            );
            for (v, e) in [
                p.position,
                p.height,
                p.fit_height,
                p.prominence,
                p.width,
                p.left_x,
                p.right_x,
            ]
            .iter()
            .zip([w[1], w[2], w[3], w[4], w[7], w[8], w[9]])
            {
                assert!((v - e).abs() <= 1e-12 * (1.0 + e.abs()), "{}", r[1]);
            }
        }
    }
}

// Given a limit array with a width fraction of zero, when the C export runs, then the error names it.
#[test]
fn find_peaks_rejects_bad_fraction() {
    let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
    let y = [0.0_f64, 1.0, 3.0, 1.0, 0.0];
    let limits = [f64::NAN, f64::NAN, f64::NAN, f64::NAN, 0.0];
    let mut peaks = [RmConvPeak {
        index: 0,
        position: 0.0,
        height: 0.0,
        fit_height: 0.0,
        prominence: 0.0,
        left_base: 0,
        right_base: 0,
        width: 0.0,
        left_x: 0.0,
        right_x: 0.0,
    }; 5];
    let mut work = [0_usize; 64];
    let (mut n, mut d) = (0, RmConvErrorDetail::default());
    // SAFETY: all buffers are live, disjoint and sized as stated.
    let code = unsafe {
        rm_conv_find_peaks(
            x.as_ptr(),
            5,
            y.as_ptr(),
            5,
            limits.as_ptr(),
            peaks.as_mut_ptr(),
            5,
            work.as_mut_ptr(),
            64,
            &raw mut n,
            &raw mut d,
        )
    };
    assert_eq!(rm_conv_error_kind(code), RM_CONV_INVALID_INPUT);
    assert_eq!(detail_field(&d), "width_fraction");
}

// Given the area rows, when the C export runs, then the area is within 1e-12.
#[test]
fn area_replay() {
    for r in rows(PEAKS, "peak_area") {
        let (x, y) = (list(r[6]), list(r[7]));
        let want: f64 = r[8].parse().unwrap();
        let (mut v, mut d) = (0.0_f64, RmConvErrorDetail::default());
        // SAFETY: all buffers are live and sized as stated.
        let code = unsafe {
            rm_conv_peak_area(
                x.as_ptr(),
                x.len(),
                y.as_ptr(),
                y.len(),
                param(&r, 0),
                param(&r, 1),
                &raw mut v,
                &raw mut d,
            )
        };
        assert_eq!(code, 0);
        assert!((v - want).abs() <= 1e-12 * (1.0 + want.abs()), "{}", r[1]);
    }
}

// Given a null curve pointer, when the area export runs, then the code is a null-pointer code.
#[test]
fn area_rejects_null() {
    let x = [0.0_f64, 1.0];
    let (mut v, mut d) = (0.0_f64, RmConvErrorDetail::default());
    // SAFETY: the null pointer is checked by the export; the others are live.
    let code = unsafe {
        rm_conv_peak_area(
            x.as_ptr(),
            2,
            core::ptr::null(),
            2,
            0.0,
            1.0,
            &raw mut v,
            &raw mut d,
        )
    };
    assert_eq!(rm_conv_error_kind(code), RM_CONV_NULL_POINTER);
}
