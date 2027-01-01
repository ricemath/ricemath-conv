//! Laws with a fixed seed for the modules `auto`, `fftconv`, `lcurve`, `method`, `overlap_add` and `stream`.
#![cfg(test)]

use ricemath_conv::Complex;
use ricemath_conv::auto::{convolve_auto, convolve_axis, correlate_auto, correlate_axis};
use ricemath_conv::direct;
use ricemath_conv::fftconv::{fftconvolve, fftcorrelate};
use ricemath_conv::lcurve::tikhonov_lcurve;
use ricemath_conv::method::{choose_method, method_cost};
use ricemath_conv::mode::{
    Method, Mode, fft_scratch_len, oa_scratch_len, output_len, stream_scratch_len,
    wiener_scratch_len,
};
use ricemath_conv::overlap_add::{oaconvolve, oacorrelate};
use ricemath_conv::stream::{OverlapSave, direct_fir, overlap_save};

const CASES: u32 = 2000;
/// Cases for the laws whose one call is slow (more than 1 millisecond in a debug build).
const SLOW_CASES: u32 = 300;

const MODULES: [&str; 6] = [
    "auto",
    "fftconv",
    "lcurve",
    "method",
    "overlap_add",
    "stream",
];

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_1.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        let top = u32::try_from(self.next() >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }

    /// A whole number in `low..=high`.
    fn whole(&mut self, low: usize, high: usize) -> usize {
        low + usize::try_from(self.next() >> 33).unwrap() % (high - low + 1)
    }

    /// A vector of `n` numbers in `-4..4`.
    fn vector(&mut self, n: usize) -> Vec<f64> {
        (0..n).map(|_| self.number(-4.0, 4.0)).collect()
    }
}

/// A small whole number as a float.
fn float(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

fn norm(v: &[f64]) -> f64 {
    v.iter().map(|a| a * a).sum::<f64>().sqrt()
}

/// The norm bound of the module doc of src/fftconv.rs (`K eps log2(L) ||x|| ||k||`), with K = 16.
/// Returns the allowed 2-norm of the error of an FFT based result.
fn bound(x: &[f64], k: &[f64]) -> f64 {
    let l = (x.len() + k.len()).next_power_of_two();
    16.0 * f64::EPSILON * float(l).log2().max(1.0) * norm(x) * norm(k)
}

fn error_norm(got: &[f64], want: &[f64]) -> f64 {
    assert_eq!(got.len(), want.len(), "length");
    norm(&got.iter().zip(want).map(|(a, b)| a - b).collect::<Vec<_>>())
}

const MODES: [Mode; 3] = [Mode::Full, Mode::Same, Mode::Valid];

/// Draws a signal, a kernel (`nk <= nx` for the mode `Valid`), and a mode.
fn draw(r: &mut Random, max: usize) -> (Vec<f64>, Vec<f64>, Mode) {
    let nx = r.whole(1, max);
    let mode = MODES[r.whole(0, 2)];
    let nk = if matches!(mode, Mode::Valid) {
        r.whole(1, nx)
    } else {
        r.whole(1, max)
    };
    (r.vector(nx), r.vector(nk), mode)
}

fn direct_result(x: &[f64], k: &[f64], mode: Mode, correlate: bool) -> Vec<f64> {
    let mut out = vec![0.0; output_len(x.len(), k.len(), mode).unwrap()];
    if correlate {
        direct::correlate(x, k, mode, &mut out).unwrap();
    } else {
        direct::convolve(x, k, mode, &mut out).unwrap();
    }
    out
}

type Method2 = fn(
    &[f64],
    &[f64],
    Mode,
    &mut [f64],
    &mut [Complex<f64>],
) -> Result<usize, ricemath_conv::Error>;

/// Runs `f` with enough scratch and returns the output.
fn run(f: Method2, x: &[f64], k: &[f64], mode: Mode, scratch_len: usize) -> Vec<f64> {
    let mut out = vec![0.0; output_len(x.len(), k.len(), mode).unwrap()];
    let mut scratch = vec![Complex::ZERO; scratch_len];
    assert_eq!(
        f(x, k, mode, &mut out, &mut scratch),
        Ok(out.len()),
        "{x:?} {k:?} {mode:?}"
    );
    out
}

// Tolerance: the norm bound of the module doc of src/fftconv.rs (see `bound`).
// One call takes under 1 millisecond for lengths up to 40, so all 2000 cases run.
#[test]
fn fftconv_agrees_with_the_direct_sum_and_the_sum_of_the_output_is_the_product_of_the_sums() {
    let mut r = Random(0x9E37_79B9_7F4A_7C15);
    for case in 0..CASES {
        let (x, k, mode) = draw(&mut r, 40);
        let n = fft_scratch_len(x.len(), k.len()).unwrap();
        let tag = format!("case {case} x={x:?} k={k:?} {mode:?}");
        let c = run(fftconvolve::<f64>, &x, &k, mode, n);
        assert!(
            error_norm(&c, &direct_result(&x, &k, mode, false)) <= bound(&x, &k),
            "conv {tag}"
        );
        let c = run(fftcorrelate::<f64>, &x, &k, mode, n);
        assert!(
            error_norm(&c, &direct_result(&x, &k, mode, true)) <= bound(&x, &k),
            "corr {tag}"
        );
        // Sum law: the full output sums to sum(x) * sum(k); the bound is that of the module doc
        // times the square root of the output length (the sum of n errors).
        let full = run(fftconvolve::<f64>, &x, &k, Mode::Full, n);
        let sum: f64 = full.iter().sum();
        let want = x.iter().sum::<f64>() * k.iter().sum::<f64>();
        assert!(
            (sum - want).abs() <= bound(&x, &k) * float(full.len()).sqrt(),
            "sum {tag}"
        );
    }
}

// Tolerance: the norm bound of the module doc of src/fftconv.rs; `oaconvolve` is documented to
// give the same outputs as `convolve` within it (docs/methods/overlap_add.md).
#[test]
fn overlap_add_agrees_with_the_direct_sum_and_commutes_in_full_mode() {
    let mut r = Random(0xD1B5_4A32_D192_ED03);
    for case in 0..CASES {
        let (x, k, mode) = draw(&mut r, 60);
        let n = oa_scratch_len(x.len(), k.len()).unwrap();
        let tag = format!("case {case} x={x:?} k={k:?} {mode:?}");
        let c = run(oaconvolve::<f64>, &x, &k, mode, n);
        assert!(
            error_norm(&c, &direct_result(&x, &k, mode, false)) <= bound(&x, &k),
            "conv {tag}"
        );
        let c = run(oacorrelate::<f64>, &x, &k, mode, n);
        assert!(
            error_norm(&c, &direct_result(&x, &k, mode, true)) <= bound(&x, &k),
            "corr {tag}"
        );
        let a = run(oaconvolve::<f64>, &x, &k, Mode::Full, n);
        let n2 = oa_scratch_len(k.len(), x.len()).unwrap();
        let b = run(oaconvolve::<f64>, &k, &x, Mode::Full, n2);
        assert!(error_norm(&a, &b) <= 2.0 * bound(&x, &k), "commute {tag}");
    }
}

// Tolerance: the norm bound of the module doc of src/fftconv.rs. The chosen method is one of the
// three documented in docs/methods/auto.md, so the result agrees with the direct sum within it.
#[test]
fn auto_agrees_with_the_direct_sum_and_a_correlation_is_a_convolution_with_the_reversed_kernel() {
    let mut r = Random(0x2545_F491_4F6C_DD1D);
    for case in 0..CASES {
        let (x, k, mode) = draw(&mut r, 60);
        let n = fft_scratch_len(x.len(), k.len())
            .unwrap()
            .max(oa_scratch_len(x.len(), k.len()).unwrap());
        let tag = format!("case {case} x={x:?} k={k:?} {mode:?}");
        let c = run(convolve_auto::<f64>, &x, &k, mode, n);
        assert!(
            error_norm(&c, &direct_result(&x, &k, mode, false)) <= bound(&x, &k),
            "conv {tag}"
        );
        let rev: Vec<f64> = k.iter().rev().copied().collect();
        let a = run(correlate_auto::<f64>, &x, &k, mode, n);
        let b = run(convolve_auto::<f64>, &x, &rev, mode, n);
        assert!(error_norm(&a, &b) <= 2.0 * bound(&x, &k), "corr {tag}");
    }
}

// Tolerance: the norm bound of the module doc of src/fftconv.rs; the axis form is documented as
// `convolve_auto` for each lane, so each lane agrees with `convolve_auto` within it.
#[test]
fn auto_axis_forms_equal_the_lane_by_lane_auto_forms() {
    let mut r = Random(0x8BAD_F00D_1234_5678);
    for case in 0..SLOW_CASES {
        let (rows, cols) = (r.whole(1, 6), r.whole(1, 6));
        let axis = r.whole(0, 1);
        let lane_len = [rows, cols][axis];
        let nk = r.whole(1, 5);
        let mode = if nk > lane_len {
            Mode::Full
        } else {
            MODES[r.whole(0, 2)]
        };
        let x = r.vector(rows * cols);
        let k = r.vector(nk);
        let m = output_len(lane_len, nk, mode).unwrap();
        let other = [cols, rows][axis];
        let total = m * other;
        let scratch_len = fft_scratch_len(lane_len, nk)
            .unwrap()
            .max(oa_scratch_len(lane_len, nk).unwrap());
        for correlate in [false, true] {
            let mut out = vec![0.0; total];
            let mut scratch = vec![Complex::ZERO; scratch_len];
            let mut lane = vec![0.0; lane_len + m];
            let f = if correlate {
                correlate_axis::<f64>
            } else {
                convolve_axis::<f64>
            };
            let tag =
                format!("case {case} axis {axis} shape {rows}x{cols} k={k:?} {mode:?} {correlate}");
            assert_eq!(
                f(
                    &x,
                    [rows, cols],
                    axis,
                    &k,
                    mode,
                    &mut out,
                    &mut scratch,
                    &mut lane
                ),
                Ok(total),
                "{tag}"
            );
            // A lane along axis 1 is a row; along axis 0 it is a column.
            let mut want = vec![0.0; total];
            for j in 0..other {
                let lane_in: Vec<f64> = (0..lane_len)
                    .map(|i| {
                        if axis == 1 {
                            x[j * cols + i]
                        } else {
                            x[i * cols + j]
                        }
                    })
                    .collect();
                let g = if correlate {
                    correlate_auto::<f64>
                } else {
                    convolve_auto::<f64>
                };
                let res = run(g, &lane_in, &k, mode, scratch_len);
                for (i, v) in res.iter().enumerate() {
                    let at = if axis == 1 { j * m + i } else { i * other + j };
                    want[at] = *v;
                }
                let _ = &mut want;
            }
            let scale = norm(&x).max(1.0) * norm(&k).max(1.0);
            assert!(
                error_norm(&out, &want) <= 16.0 * f64::EPSILON * 8.0 * scale,
                "{tag}"
            );
        }
    }
}

// Tolerance: a scale law that holds up to rounding: the corner of the L-curve is the same for
// `c * y` (both norms of the curve scale by c, so the curve moves along the log axes only), and
// the estimate scales by c. Source of the method: docs/methods/lcurve.md (Hansen). The lambda
// must agree to 1e-6 relative and the estimate to 1e-9 of its norm.
#[test]
fn lcurve_scaling_the_signal_keeps_the_strength_and_scales_the_estimate() {
    let mut r = Random(0xCAFE_BABE_DEAD_BEEF);
    let n = 32;
    let mut done = 0;
    for case in 0..SLOW_CASES {
        let y: Vec<f64> = r.vector(n);
        let mut k = vec![0.0; 5];
        for (i, v) in k.iter_mut().enumerate() {
            let d = float(i) - 2.0;
            *v = (-d * d / (2.0 * r.number(0.5, 2.0))).exp();
        }
        let s: f64 = k.iter().sum();
        for v in &mut k {
            *v /= s;
        }
        let c = r.number(0.25, 8.0);
        let yc: Vec<f64> = y.iter().map(|v| v * c).collect();
        let mut scratch = vec![Complex::ZERO; wiener_scratch_len(n).unwrap()];
        let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
        let (Ok(la), Ok(lb)) = (
            tikhonov_lcurve(&y, &k, &mut a, &mut scratch),
            tikhonov_lcurve(&yc, &k, &mut b, &mut scratch),
        ) else {
            continue;
        };
        done += 1;
        let tag = format!("case {case} y={y:?} k={k:?} c={c}");
        assert!(la > 0.0 && la.is_finite(), "lambda {la} {tag}");
        assert!((la - lb).abs() <= 1e-6 * la, "lambda {la} {lb} {tag}");
        let scaled: Vec<f64> = a.iter().map(|v| v * c).collect();
        assert!(
            error_norm(&b, &scaled) <= 1e-9 * norm(&scaled).max(1.0),
            "estimate {tag}"
        );
    }
    // About a quarter of random signals have a corner; the rest answer with an error.
    assert!(
        done >= SLOW_CASES / 5,
        "too few cases with a corner: {done}"
    );
}

// Tolerance: none; the costs are whole numbers and the laws are exact. Source: the doc comment of
// `method_cost` (direct and FFT costs do not decrease as a length increases) and of
// `choose_method` (the method with the lowest cost; non-finite input uses direct sums).
#[test]
fn method_costs_do_not_decrease_and_the_choice_has_the_lowest_cost() {
    let mut r = Random(0x1234_5678_9ABC_DEF1);
    for _ in 0..CASES {
        let (nx, nk) = (r.whole(1, 5000), r.whole(1, 2000));
        let complex = r.whole(0, 1) == 1;
        for m in [Method::Direct, Method::Fft] {
            let base = method_cost(m, nx, nk, complex).unwrap();
            let more_x = method_cost(m, nx + r.whole(1, 100), nk, complex).unwrap();
            let more_k = method_cost(m, nx, nk + r.whole(1, 100), complex).unwrap();
            assert!(
                more_x >= base && more_k >= base,
                "{m:?} {nx} {nk} {complex}"
            );
        }
        let direct_cost = method_cost(Method::Direct, nx, nk, complex).unwrap();
        let fft_cost = method_cost(Method::Fft, nx, nk, complex).unwrap();
        let oa_cost = method_cost(Method::OverlapAdd, nx, nk, complex).unwrap();
        let chosen = choose_method(nx, nk, complex, true).unwrap();
        let least = direct_cost.min(fft_cost).min(oa_cost);
        assert_eq!(
            method_cost(chosen, nx, nk, complex).unwrap(),
            least,
            "{nx} {nk} {complex}"
        );
        assert_eq!(
            choose_method(nx, nk, complex, false),
            Ok(Method::Direct),
            "{nx} {nk}"
        );
        // A complex direct sum costs 4 times a real one.
        assert_eq!(
            method_cost(Method::Direct, nx, nk, true).unwrap(),
            4 * method_cost(Method::Direct, nx, nk, false).unwrap()
        );
    }
}

// Tolerance: the norm bound of the module doc of src/fftconv.rs for the block FFT method; the
// direct FIR is documented to sum exactly as `direct::convolve` (src/stream.rs), so it is bitwise.
// Law: any split of the input into blocks, then `flush`, gives the full convolution.
#[test]
fn stream_block_processing_equals_the_full_convolution() {
    let mut r = Random(0x0F0F_1234_ABCD_9876);
    for case in 0..SLOW_CASES {
        let nx = r.whole(1, 50);
        let nk = r.whole(1, 20);
        let block = r.whole(1, 16);
        let (x, k) = (r.vector(nx), r.vector(nk));
        let want = direct_result(&x, &k, Mode::Full, false);
        let tag = format!("case {case} x={x:?} k={k:?} block={block}");

        // overlap_save in one call.
        let mut out = vec![0.0; nx + nk - 1];
        let mut scratch = vec![Complex::ZERO; stream_scratch_len(nk, block).unwrap()];
        let mut history = vec![0.0; nk - 1];
        assert_eq!(
            overlap_save(&x, &k, block, &mut out, &mut scratch, &mut history),
            Ok(nx + nk - 1),
            "{tag}"
        );
        assert!(
            error_norm(&out, &want) <= bound(&x, &k),
            "overlap_save {tag}"
        );

        // new, process with random chunks, flush.
        let mut history = vec![0.0; nk - 1];
        let mut s = OverlapSave::new(&k, block, &mut scratch, &mut history).unwrap();
        let mut got = Vec::new();
        let mut at = 0;
        while at < nx {
            let m = r.whole(1, block).min(nx - at);
            let mut o = vec![0.0; m];
            assert_eq!(s.process(&x[at..at + m], &mut o), Ok(m), "{tag}");
            got.extend(o);
            at += m;
        }
        let mut tail = vec![0.0; nk - 1];
        assert_eq!(s.flush(&mut tail), Ok(nk - 1), "{tag}");
        got.extend(tail);
        assert!(
            error_norm(&got, &want) <= bound(&x, &k),
            "process and flush {tag}"
        );

        // direct_fir is bitwise the direct convolution.
        let mut out = vec![0.0; nx + nk - 1];
        let mut history = vec![0.0; nk - 1];
        assert_eq!(
            direct_fir(&x, &k, &mut out, &mut history),
            Ok(nx + nk - 1),
            "{tag}"
        );
        assert!(
            out.iter()
                .zip(&want)
                .all(|(a, b)| a.to_bits() == b.to_bits()),
            "direct_fir {tag}"
        );
    }
}
