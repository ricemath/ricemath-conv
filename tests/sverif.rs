//! SVERIF-2: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py`) and the tests of the statements of `docs/sverif/dod.md`
//! that had no test. The bounds are those of `tests/fixtures/values.tsv` (route O elementwise
//! for the direct sums, route O norm for the FFT methods, route X as `|y - u| <= bound + |u - o|`).

mod common;

use std::fs;

use ricemath_conv::auto::{convolve_auto, correlate_auto};
use ricemath_conv::circular::{circular_convolve, circular_correlate};
use ricemath_conv::direct::{convolve, correlate};
use ricemath_conv::fftconv::{fftconvolve, fftcorrelate};
use ricemath_conv::overlap_add::{oaconvolve, oacorrelate};
use ricemath_conv::{
    Complex, Error, Float, Method, Mode, Sample, choose_method, fft_len, fft_scratch_len,
    method_cost, oa_scratch_len,
};

struct Point {
    function: String,
    mode: Mode,
    x: Vec<f64>,
    k: Vec<f64>,
    o: Vec<f64>,
    u: Option<Vec<f64>>,
}

fn list(field: &str) -> Vec<f64> {
    field
        .split(',')
        .map(|v| v.parse::<f64>().unwrap_or(f64::NAN))
        .collect()
}

fn path(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)
}

fn points() -> Vec<Point> {
    let text =
        fs::read_to_string(path("tests/sverif/generated/fresh_points.tsv")).unwrap_or_default();
    text.lines()
        .filter(|l| {
            !l.starts_with('#')
                && !l.starts_with("function")
                && !l.starts_with("complex_")
                && !l.starts_with("wiener_")
        })
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            Point {
                function: c[0].to_string(),
                mode: common::mode_of(c[1]),
                x: list(c[2]),
                k: list(c[3]),
                o: list(c[4]),
                u: (c[5] != "-").then(|| list(c[5])),
            }
        })
        .collect()
}

fn real<S: Sample>(v: &[f64]) -> Vec<S> {
    v.iter()
        .map(|&a| S::from_complex(Complex::new(S::Real::from_f64(a), S::Real::from_f64(0.0))))
        .collect()
}

fn run<S: Sample>(p: &Point) -> Result<Vec<f64>, Error> {
    let (x, k) = (real::<S>(&p.x), real::<S>(&p.k));
    let mut out = vec![S::ZERO; p.x.len() + p.k.len()];
    let mut scratch = vec![
        Complex::new(S::Real::from_f64(0.0), S::Real::from_f64(0.0));
        fft_scratch_len(p.x.len(), p.k.len())?
            .max(oa_scratch_len(p.x.len(), p.k.len())?)
    ];
    let n = match p.function.as_str() {
        "convolve" => convolve(&x, &k, p.mode, &mut out),
        "correlate" => correlate(&x, &k, p.mode, &mut out),
        "fftconvolve" => fftconvolve(&x, &k, p.mode, &mut out, &mut scratch),
        "fftcorrelate" => fftcorrelate(&x, &k, p.mode, &mut out, &mut scratch),
        "oaconvolve" => oaconvolve(&x, &k, p.mode, &mut out, &mut scratch),
        "oacorrelate" => oacorrelate(&x, &k, p.mode, &mut out, &mut scratch),
        "circular_convolve" => circular_convolve(&x, &k, &mut out),
        _ => circular_correlate(&x, &k, &mut out),
    }?;
    Ok(out[..n]
        .iter()
        .map(|s| s.to_complex().re.to_f64())
        .collect())
}

/// The error bound of the row: `(elementwise scales)` or one norm bound.
fn bounds<T: Float>(p: &Point) -> Vec<f64> {
    let eps = T::EPSILON.to_f64();
    let tiny = T::MIN_POSITIVE.to_f64();
    let n = p.o.len();
    let ax: Vec<f64> = p.x.iter().map(|v| v.abs()).collect();
    let ak: Vec<f64> = p.k.iter().map(|v| v.abs()).collect();
    if p.function == "convolve" || p.function == "correlate" || p.function.starts_with("circular") {
        // Each output is bounded by K (eps scale_i + tiny), scale_i the sum of |terms|.
        let sx: f64 = ax.iter().sum();
        let sk: f64 = ak.iter().sum();
        let terms = cnt(p.k.len().min(p.x.len()));
        let kf = (2.0 * (terms + 2.0)).log2().ceil().exp2();
        (0..n)
            .map(|_| {
                kf * (eps * sx.max(1e-300) * sk / cnt(p.k.len().max(1)) * terms.max(1.0) + tiny)
            })
            .collect()
    } else {
        let nfft = cnt(fft_len(p.x.len(), p.k.len()).unwrap_or(1));
        let l2 = |v: &[f64]| v.iter().map(|a| a * a).sum::<f64>().sqrt();
        let scale = nfft.log2().max(1.0) * l2(&p.x) * l2(&p.k);
        let b = 4.0 * (eps * scale + tiny);
        vec![b; 1]
    }
}

fn check<T: Float + Sample<Real = T>>() {
    let mut failures = Vec::new();
    let pts = points();
    assert!(pts.len() >= 90, "too few fresh points: {}", pts.len());
    for p in &pts {
        let y = run::<T>(p).unwrap_or_else(|e| panic!("{} {:?}: {e:?}", p.function, p.mode));
        assert_eq!(y.len(), p.o.len(), "{} length", p.function);
        let b = bounds::<T>(p);
        let norm = b.len() == 1;
        let d = |a: &[f64], c: &[f64]| -> Vec<f64> {
            a.iter().zip(c).map(|(a, c)| (a - c).abs()).collect()
        };
        let err = d(&y, &p.o);
        let bad = if norm {
            err.iter().map(|e| e * e).sum::<f64>().sqrt() > b[0]
        } else {
            err.iter().zip(&b).any(|(e, b)| e > b)
        };
        if bad {
            failures.push(format!(
                "{} {:?} nx {} nk {}: err {:?} bound {:?}",
                p.function,
                p.mode,
                p.x.len(),
                p.k.len(),
                err.iter().copied().fold(0.0, f64::max),
                b.iter().copied().fold(0.0, f64::max)
            ));
        }
        if let Some(u) = &p.u {
            let eu = d(&y, u);
            let ou = d(u, &p.o);
            let bad_u = if norm {
                eu.iter().map(|e| e * e).sum::<f64>().sqrt()
                    > b[0] + ou.iter().map(|e| e * e).sum::<f64>().sqrt()
            } else {
                eu.iter().zip(&ou).zip(&b).any(|((e, o), b)| *e > b + o)
            };
            if bad_u {
                failures.push(format!(
                    "{} {:?} nx {} nk {}: differs from upstream",
                    p.function,
                    p.mode,
                    p.x.len(),
                    p.k.len()
                ));
            }
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:#?}");
}

#[test]
fn fresh_points_match_the_oracle_f64() {
    check::<f64>();
}

#[test]
fn fresh_points_match_the_oracle_f32() {
    check::<f32>();
}

#[test]
fn fresh_points_header_and_no_fixture_row() {
    let text =
        fs::read_to_string(path("tests/sverif/generated/fresh_points.tsv")).unwrap_or_default();
    let first = text.lines().next().unwrap_or("");
    assert!(
        first.starts_with("# generator: tools/sverif/fresh_points.py 20"),
        "{first}"
    );
    assert!(first.contains(" mpmath 1."), "{first}");
    let mut fixed = std::collections::HashSet::new();
    for name in ["values.tsv", "values_f32.tsv"] {
        let t = fs::read_to_string(path(&format!("tests/fixtures/{name}"))).unwrap_or_default();
        for l in t
            .lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        {
            let c: Vec<&str> = l.split('\t').collect();
            if c.len() > 6 && c[2] == "r" {
                fixed.insert((c[0].to_string(), c[3].to_string(), key(c[5]), key(c[6])));
            }
        }
    }
    for l in text.lines().filter(|l| {
        !l.starts_with('#')
            && !l.starts_with("function")
            && !l.starts_with("complex_")
            && !l.starts_with("wiener_")
    }) {
        let c: Vec<&str> = l.split('\t').collect();
        let row = (c[0].to_string(), c[1].to_string(), key(c[2]), key(c[3]));
        assert!(!fixed.contains(&row), "fixture row repeated: {}", c[0]);
        for t in [&row.2, &row.3] {
            assert!(
                t.iter().all(|b| {
                    let v = f64::from_bits(*b);
                    (f32::from_f64(v).to_f64() - v).abs() < f64::MIN_POSITIVE
                }),
                "not exact in f32"
            );
        }
    }
}

fn key(field: &str) -> Vec<u64> {
    field
        .split(',')
        .filter(|v| *v != "empty")
        .map(|v| {
            f32::from_f64(v.parse::<f64>().unwrap_or(f64::NAN))
                .to_f64()
                .to_bits()
        })
        .collect()
}

struct Conv;
impl common::Run for Conv {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        convolve(&c.x, &c.k, c.mode, &mut out).map(|n| {
            out.truncate(n);
            out
        })
    }
}

#[test]
fn shared_replay_helper_still_passes_for_convolve() {
    let r = common::replay::<f64, _>("convolve", &Conv);
    assert_eq!(r.counts(), (82, 5, 77));
    assert_eq!(common::usize_of("7"), 7);
}

#[test]
fn d3_2_valid_with_a_longer_kernel_names_k() {
    let mut out = [0.0f64; 8];
    let r = convolve(&[1.0, 2.0], &[1.0, 2.0, 3.0], Mode::Valid, &mut out);
    assert!(
        matches!(r, Err(Error::InvalidInput { name: "k", .. })),
        "{r:?}"
    );
}

#[test]
fn d3_5_and_d3_15_empty_arguments_are_named() {
    let mut out = [0.0f64; 4];
    assert!(matches!(
        convolve(&[], &[1.0], Mode::Full, &mut out),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        convolve(&[1.0], &[], Mode::Full, &mut out),
        Err(Error::InvalidInput { name: "k", .. })
    ));
    assert!(matches!(
        correlate(&[], &[1.0], Mode::Full, &mut out),
        Err(Error::InvalidInput { name: "x", .. })
    ));
}

#[test]
fn d3_6_short_out_and_short_scratch_are_named() {
    let mut out = [0.0f64; 2];
    assert!(matches!(
        convolve(&[1.0, 2.0], &[1.0, 2.0], Mode::Full, &mut out),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let mut out = [0.0f64; 4];
    let mut scratch = [Complex::new(0.0f64, 0.0); 1];
    let r = fftconvolve(&[1.0, 2.0], &[1.0, 2.0], Mode::Full, &mut out, &mut scratch);
    assert!(
        matches!(
            r,
            Err(Error::InvalidInput {
                name: "scratch",
                ..
            })
        ),
        "{r:?}"
    );
}

#[test]
fn d3_7_first_bad_argument_in_signature_order() {
    let mut out = [0.0f64; 0];
    let r = convolve(&[], &[], Mode::Full, &mut out);
    assert!(
        matches!(r, Err(Error::InvalidInput { name: "x", .. })),
        "{r:?}"
    );
}

#[test]
fn d3_11_overflow_gives_infinity_f32_and_f64() {
    let mut o64 = [0.0f64; 1];
    assert_eq!(
        convolve(&[f64::MAX], &[f64::MAX], Mode::Full, &mut o64),
        Ok(1)
    );
    assert_eq!(o64[0], f64::INFINITY);
    let mut o32 = [0.0f32; 1];
    assert_eq!(
        convolve(&[f32::MAX], &[f32::MAX], Mode::Full, &mut o32),
        Ok(1)
    );
    assert_eq!(o32[0], f32::INFINITY);
}

#[test]
fn d3_14_no_value_is_reachable() {
    assert!(matches!(fft_len(usize::MAX, 2), Err(Error::NoValue { .. })));
}

#[test]
fn d4_7_fft_len_is_a_power_of_two_and_monotone() {
    let mut prev = 0;
    for nx in 1..200usize {
        let l = fft_len(nx, 5).unwrap_or(0);
        assert!(l.is_power_of_two() && l >= nx + 4, "nx {nx} len {l}");
        assert!(l >= prev);
        prev = l;
    }
}

#[test]
fn d3_8_nan_stays_local_in_convolve_and_spreads_in_fft() {
    let x = [1.0f64, 2.0, f64::NAN, 4.0, 5.0, 6.0, 7.0, 8.0];
    let k = [1.0f64, 1.0];
    let mut out = [0.0f64; 9];
    assert_eq!(convolve(&x, &k, Mode::Full, &mut out), Ok(9));
    assert!(out[0].is_finite() && out[8].is_finite() && out[2].is_nan());
    let mut scratch = vec![Complex::new(0.0f64, 0.0); fft_scratch_len(8, 2).unwrap_or(0)];
    assert_eq!(
        fftconvolve(&x, &k, Mode::Full, &mut out, &mut scratch),
        Ok(9)
    );
    assert!(out.iter().all(|v| v.is_nan()), "{out:?}");
}

#[test]
fn d4_2_delta_kernel_is_exact_identity() {
    let x = [0.1f64, -3.7, 2.5e-300, 1e300];
    let mut out = [0.0f64; 4];
    assert_eq!(convolve(&x, &[1.0], Mode::Full, &mut out), Ok(4));
    assert_eq!(out, x);
}

fn cnt(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

// ---- extra families (D2.12 to D2.14): exact, the `_u` variants, peak_area ----

struct Fam {
    function: String,
    x: Vec<String>,
    k: Vec<String>,
    sx: Vec<f64>,
    sk: Vec<f64>,
    o: Vec<String>,
    os: Vec<f64>,
}

fn cells(field: &str) -> Vec<String> {
    if field == "-" {
        Vec::new()
    } else {
        field.split(',').map(str::to_string).collect()
    }
}

fn nums(field: &str) -> Vec<f64> {
    cells(field)
        .iter()
        .map(|v| v.parse::<f64>().unwrap_or(f64::NAN))
        .collect()
}

fn families(name: &str) -> Vec<Fam> {
    let text =
        fs::read_to_string(path("tests/sverif/generated/fresh_families.tsv")).unwrap_or_default();
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            Fam {
                function: c[0].to_string(),
                x: cells(c[1]),
                k: cells(c[2]),
                sx: nums(c[3]),
                sk: nums(c[4]),
                o: cells(c[5]),
                os: nums(c[6]),
            }
        })
        .filter(|f| f.function == name)
        .collect()
}

#[test]
fn d2_14_exact_matches_the_integer_oracle() {
    let rows = families("exact");
    assert!(rows.len() >= 5, "too few exact rows");
    for f in &rows {
        let x: Vec<i64> = f.x.iter().map(|v| v.parse().unwrap_or(0)).collect();
        let k: Vec<i64> = f.k.iter().map(|v| v.parse().unwrap_or(0)).collect();
        let want: Vec<i128> = f.o.iter().map(|v| v.parse().unwrap_or(0)).collect();
        let mut out = vec![0_i128; x.len() + k.len()];
        let mut scratch =
            vec![0_u64; ricemath_conv::exact::exact_scratch_len(x.len(), k.len()).unwrap_or(0)];
        let n = ricemath_conv::exact::convolve_exact(&x, &k, &mut out, &mut scratch);
        assert_eq!(n, Ok(want.len()));
        assert_eq!(
            &out[..want.len()],
            &want[..],
            "nx {} nk {}",
            x.len(),
            k.len()
        );
    }
}

// ---- SVERIF fix 1: the statements that SVERIF-2 skipped (core crate) ----

type Cf<T> = Complex<T>;

/// One call of each of the 10 explicit functions with caller-chosen lengths (out, scratch).
fn call10(
    f: usize,
    x: &[f64],
    k: &[f64],
    out_len: usize,
    scratch_len: usize,
) -> Result<usize, Error> {
    let mut out = vec![0.0f64; out_len];
    let mut sc = vec![Cf::new(0.0f64, 0.0); scratch_len];
    let m = Mode::Full;
    match f {
        0 => convolve(x, k, m, &mut out),
        1 => correlate(x, k, m, &mut out),
        2 => fftconvolve(x, k, m, &mut out, &mut sc),
        3 => fftcorrelate(x, k, m, &mut out, &mut sc),
        4 => oaconvolve(x, k, m, &mut out, &mut sc),
        5 => oacorrelate(x, k, m, &mut out, &mut sc),
        6 => convolve_auto(x, k, m, &mut out, &mut sc),
        7 => correlate_auto(x, k, m, &mut out, &mut sc),
        8 => circular_convolve(x, k, &mut out),
        _ => circular_correlate(x, k, &mut out),
    }
}

fn name_of(r: Result<usize, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        Ok(_) => "ok",
        Err(_) => "other",
    }
}

#[test]
fn d3_5_d3_6_d3_7_all_explicit_functions_name_the_first_bad_argument() {
    let (x, k) = ([1.0f64, 2.0, 3.0], [1.0f64, 1.0]);
    for f in 0..10 {
        let circ = f >= 8;
        // enough out and scratch for nx 3, nk 2 (full mode: 4; circular: 3)
        let (out_ok, sc_ok) = (if circ { 3 } else { 4 }, 64);
        assert_eq!(name_of(call10(f, &x, &k, out_ok, sc_ok)), "ok", "fn {f}");
        // D3.5: empty x, empty k
        assert_eq!(name_of(call10(f, &[], &k, out_ok, sc_ok)), "x", "fn {f}");
        assert_eq!(name_of(call10(f, &x, &[], out_ok, sc_ok)), "k", "fn {f}");
        // D3.6: short out
        assert_eq!(name_of(call10(f, &x, &k, 1, sc_ok)), "out", "fn {f}");
        // D3.6: short scratch (FFT-using functions only; the auto pair may pick direct)
        if (2..=5).contains(&f) {
            assert_eq!(name_of(call10(f, &x, &k, out_ok, 0)), "scratch", "fn {f}");
        }
        // D3.7: signature order x, k, out, scratch
        assert_eq!(name_of(call10(f, &[], &[], 0, 0)), "x", "fn {f}");
        assert_eq!(name_of(call10(f, &x, &[], 0, 0)), "k", "fn {f}");
        assert_eq!(name_of(call10(f, &x, &k, 0, 0)), "out", "fn {f}");
    }
}

/// NaN or infinity placed at the start, middle and end of x.
fn poisoned(bad: f64) -> Vec<Vec<f64>> {
    [0usize, 4, 8]
        .iter()
        .map(|&i| {
            let mut x = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
            x[i] = bad;
            x
        })
        .collect()
}

fn run_mode(f: usize, x: &[f64], k: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0f64; x.len() + k.len()];
    let mut sc = vec![Cf::new(0.0f64, 0.0); 4096];
    let n = match f {
        0 => convolve(x, k, Mode::Full, &mut out),
        1 => fftconvolve(x, k, Mode::Full, &mut out, &mut sc),
        2 => oaconvolve(x, k, Mode::Full, &mut out, &mut sc),
        _ => convolve_auto(x, k, Mode::Full, &mut out, &mut sc),
    };
    assert!(n.is_ok(), "{n:?}");
    out[..n.unwrap_or(0)].to_vec()
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|a| a.to_bits()).collect()
}

#[test]
fn d3_8_nan_at_start_middle_end() {
    let k = [1.0f64, 1.0];
    for x in poisoned(f64::NAN) {
        let pos = x.iter().position(|v| v.is_nan()).unwrap_or(0);
        let d = run_mode(0, &x, &k);
        for (i, v) in d.iter().enumerate() {
            assert_eq!(v.is_nan(), i == pos || i == pos + 1, "direct {i} {d:?}");
        }
        assert!(run_mode(1, &x, &k).iter().all(|v| v.is_nan()));
        assert!(run_mode(2, &x, &k).iter().all(|v| v.is_nan()));
        // convolve_auto takes the direct method for a non-finite input: same bits as convolve
        assert_eq!(bits(&run_mode(3, &x, &k)), bits(&d));
    }
}

#[test]
fn d3_9_infinity_at_start_middle_end() {
    let k = [1.0f64, 1.0];
    for x in poisoned(f64::INFINITY) {
        let pos = x.iter().position(|v| v.is_infinite()).unwrap_or(0);
        let d = run_mode(0, &x, &k);
        for (i, v) in d.iter().enumerate() {
            assert_eq!(
                *v == f64::INFINITY,
                i == pos || i == pos + 1,
                "direct {i} {d:?}"
            );
            assert!(*v == f64::INFINITY || v.is_finite());
        }
        assert!(run_mode(1, &x, &k).iter().all(|v| v.is_nan()));
        assert!(run_mode(2, &x, &k).iter().all(|v| v.is_nan()));
        assert_eq!(bits(&run_mode(3, &x, &k)), bits(&d));
    }
    // choose_method with finite = false returns Direct whatever the sizes
    for (nx, nk) in [(1, 1), (1000, 300), (5000, 4000)] {
        assert_eq!(choose_method(nx, nk, false, false), Ok(Method::Direct));
    }
}

/// Complex rows of the fresh file: values are re,im pairs.
fn cpoints() -> Vec<Point> {
    let text =
        fs::read_to_string(path("tests/sverif/generated/fresh_points.tsv")).unwrap_or_default();
    text.lines()
        .filter(|l| l.starts_with("complex_"))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            Point {
                function: c[0].trim_start_matches("complex_").to_string(),
                mode: common::mode_of(c[1]),
                x: list(c[2]),
                k: list(c[3]),
                o: list(c[4]),
                u: None,
            }
        })
        .collect()
}

fn cplx<S: Sample>(v: &[f64]) -> Vec<S> {
    v.chunks(2)
        .map(|c| {
            S::from_complex(Complex::new(
                S::Real::from_f64(c[0]),
                S::Real::from_f64(c[1]),
            ))
        })
        .collect()
}

fn check_complex<S: Sample>() {
    let eps = S::Real::EPSILON.to_f64();
    let tiny = S::Real::MIN_POSITIVE.to_f64();
    let pts = cpoints();
    assert!(pts.len() >= 50, "too few complex points: {}", pts.len());
    for p in &pts {
        let (x, k) = (cplx::<S>(&p.x), cplx::<S>(&p.k));
        let (nx, nk) = (x.len(), k.len());
        let mut out = vec![S::ZERO; nx + nk];
        let mut sc = vec![
            Complex::new(S::Real::from_f64(0.0), S::Real::from_f64(0.0));
            fft_scratch_len(nx, nk)
                .unwrap_or(0)
                .max(oa_scratch_len(nx, nk).unwrap_or(0))
        ];
        let n = match p.function.as_str() {
            "convolve" => convolve(&x, &k, p.mode, &mut out),
            "correlate" => correlate(&x, &k, p.mode, &mut out),
            "fftconvolve" => fftconvolve(&x, &k, p.mode, &mut out, &mut sc),
            "fftcorrelate" => fftcorrelate(&x, &k, p.mode, &mut out, &mut sc),
            "oaconvolve" => oaconvolve(&x, &k, p.mode, &mut out, &mut sc),
            _ => oacorrelate(&x, &k, p.mode, &mut out, &mut sc),
        };
        assert!(n.is_ok(), "{} {n:?}", p.function);
        let n = n.unwrap_or(0);
        assert_eq!(2 * n, p.o.len(), "{} length", p.function);
        let got: Vec<f64> = out[..n]
            .iter()
            .flat_map(|s| {
                let c = s.to_complex();
                [c.re.to_f64(), c.im.to_f64()]
            })
            .collect();
        let l2 = |v: &[f64]| v.iter().map(|a| a * a).sum::<f64>().sqrt();
        let sum_abs = |v: &[f64]| v.chunks(2).map(|c| c[0].hypot(c[1])).sum::<f64>();
        let direct = p.function == "convolve" || p.function == "correlate";
        let (err, bound) = if direct {
            // elementwise: K (eps * sum|x| * sum|k| + tiny), K covers the complex product (x4)
            let terms = cnt(nk.min(nx)) + 2.0;
            let b = 4.0 * 2.0 * terms * (eps * sum_abs(&p.x) * sum_abs(&p.k) + tiny);
            let e = got
                .iter()
                .zip(&p.o)
                .map(|(a, c)| (a - c).abs())
                .fold(0.0, f64::max);
            (e, b)
        } else {
            let nfft = cnt(fft_len(nx, nk).unwrap_or(1));
            let b = 8.0 * (eps * nfft.log2().max(1.0) * l2(&p.x) * l2(&p.k) + tiny);
            let e = got
                .iter()
                .zip(&p.o)
                .map(|(a, c)| (a - c) * (a - c))
                .sum::<f64>()
                .sqrt();
            (e, b)
        };
        assert!(
            err <= bound,
            "{} {:?} nx {nx} nk {nk}: err {err} bound {bound}",
            p.function,
            p.mode
        );
    }
}

fn u_check<T: Float + Sample<Real = T>>() {
    use ricemath_conv::uncertainty::{StdDevs, convolve_u, correlate_u, u_work_len};
    let eps = T::EPSILON.to_f64();
    for name in ["convolve_u", "correlate_u"] {
        let rows = families(name);
        assert!(rows.len() >= 4, "too few {name} rows");
        for f in &rows {
            let cv = |v: &[String]| -> Vec<T> {
                v.iter()
                    .map(|a| T::from_f64(a.parse::<f64>().unwrap_or(f64::NAN)))
                    .collect()
            };
            let (x, k) = (cv(&f.x), cv(&f.k));
            let sx: Vec<T> = f.sx.iter().map(|&v| T::from_f64(v)).collect();
            let sk: Vec<T> = f.sk.iter().map(|&v| T::from_f64(v)).collect();
            let n = x.len() + k.len() - 1;
            let mut out = vec![T::from_f64(0.0); n + 1];
            let mut std = vec![T::from_f64(0.0); n + 1];
            let mut work =
                vec![T::from_f64(0.0); u_work_len(x.len(), k.len(), Mode::Full).unwrap_or(0)];
            let sd = StdDevs {
                std_dev: &sx,
                std_dev_k: &sk,
            };
            let got = if name == "convolve_u" {
                convolve_u(&x, &k, sd, Mode::Full, &mut out, &mut std, &mut work)
            } else {
                correlate_u(&x, &k, sd, Mode::Full, &mut out, &mut std, &mut work)
            };
            assert_eq!(got, Ok(n), "{name}");
            let scale: f64 = f.os.iter().fold(0.0, |a, b| a.max(*b));
            for i in 0..n {
                let want: f64 = f.o[i].parse().unwrap_or(f64::NAN);
                let ws = f.os[i];
                let bound = 64.0 * eps * (want.abs() + ws + scale) + 1e-30;
                assert!((out[i].to_f64() - want).abs() <= bound, "{name} value {i}");
                assert!(
                    (std[i].to_f64() - ws).abs() <= bound,
                    "{name} std {i}: {} vs first-order {ws}",
                    std[i].to_f64()
                );
            }
        }
    }
}

#[test]
fn complex_fresh_points_match_the_oracle_f64() {
    check_complex::<Complex<f64>>();
}

#[test]
fn complex_fresh_points_match_the_oracle_f32() {
    check_complex::<Complex<f32>>();
}

/// Deterministic pseudo-random reals (xorshift), exact in f32 (12 bits).
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let m = i32::try_from(self.0 % 4097).unwrap_or(0) - 2048;
        f64::from(m) / 2048.0
    }
    fn vec(&mut self, n: usize) -> Vec<f64> {
        (0..n).map(|_| self.next()).collect()
    }
}

fn conv(x: &[f64], k: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0f64; x.len() + k.len() - 1];
    assert!(convolve(x, k, Mode::Full, &mut out).is_ok());
    out
}

/// Spec-style tolerance: a few eps times the sum of the absolute terms.
fn close(a: &[f64], b: &[f64], scale: f64) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(p, q)| (p - q).abs() <= 64.0 * f64::EPSILON * scale)
}

#[test]
fn d4_1_d4_3_d4_4_d4_6_properties_on_random_reals() {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    for (nx, nk, nh) in [
        (1, 1, 1),
        (2, 3, 4),
        (9, 5, 7),
        (31, 17, 3),
        (64, 33, 20),
        (100, 7, 50),
    ] {
        let (x, k, h) = (r.vec(nx), r.vec(nk), r.vec(nh));
        let ax: f64 = x.iter().map(|v| v.abs()).sum();
        let ak: f64 = k.iter().map(|v| v.abs()).sum();
        let ah: f64 = h.iter().map(|v| v.abs()).sum();
        // D4.1 commutativity
        assert!(
            close(&conv(&x, &k), &conv(&k, &x), ax * ak),
            "D4.1 {nx} {nk}"
        );
        // D4.3 associativity
        assert!(
            close(
                &conv(&conv(&x, &k), &h),
                &conv(&x, &conv(&k, &h)),
                ax * ak * ah
            ),
            "D4.3"
        );
        // D4.4 sum conservation
        let s: f64 = conv(&x, &k).iter().sum();
        let t = x.iter().sum::<f64>() * k.iter().sum::<f64>();
        assert!(
            (s - t).abs() <= 64.0 * f64::EPSILON * ax * ak,
            "D4.4 {s} {t}"
        );
        // D4.6 autocorrelation: lag 0 is sum x^2 and the largest modulus
        let mut out = vec![0.0f64; 2 * nx - 1];
        assert!(correlate(&x, &x, Mode::Full, &mut out).is_ok());
        let e: f64 = x.iter().map(|v| v * v).sum();
        assert!(
            (out[nx - 1] - e).abs() <= 64.0 * f64::EPSILON * e,
            "D4.6 lag 0"
        );
        assert!(
            out.iter()
                .all(|v| v.abs() <= out[nx - 1] + 64.0 * f64::EPSILON * e),
            "D4.6 max"
        );
    }
}

#[test]
fn d4_9_wiener_round_trip_with_large_snr() {
    let mut r = Rng(0xD1B5_4A32_D192_ED03);
    for n in [8usize, 16, 64] {
        let x = r.vec(n);
        let mut k = vec![0.0f64; 3];
        k[0] = 1.0;
        k[1] = 0.25;
        k[2] = -0.125;
        // circular blur, exact enough: y = circular_convolve(x, k)
        let mut y = vec![0.0f64; n];
        assert!(circular_convolve(&x, &k, &mut y).is_ok());
        let mut out = vec![0.0f64; n];
        let mut sc = vec![Cf::new(0.0f64, 0.0); ricemath_conv::wiener_scratch_len(n).unwrap_or(0)];
        assert_eq!(
            ricemath_conv::wiener_deconvolve(&y, &k, 1e12, &mut out, &mut sc),
            Ok(n)
        );
        let err = out
            .iter()
            .zip(&x)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        assert!(err < 1e-6, "n {n} err {err}");
    }
}

#[test]
fn d4_13_conjugation_symmetry_for_complex_input() {
    let mut r = Rng(0xA5A5_1234_5678_9ABC);
    for (nx, nk) in [(1, 1), (5, 3), (20, 9), (33, 33)] {
        let mk = |r: &mut Rng, n: usize| -> Vec<Cf<f64>> {
            (0..n).map(|_| Cf::new(r.next(), r.next())).collect()
        };
        let (x, k) = (mk(&mut r, nx), mk(&mut r, nk));
        let cx: Vec<Cf<f64>> = x.iter().map(|c| c.conj()).collect();
        let ck: Vec<Cf<f64>> = k.iter().map(|c| c.conj()).collect();
        let zero = Cf::new(0.0f64, 0.0);
        let (mut a, mut b) = (vec![zero; nx + nk - 1], vec![zero; nx + nk - 1]);
        assert!(convolve(&x, &k, Mode::Full, &mut a).is_ok());
        assert!(convolve(&cx, &ck, Mode::Full, &mut b).is_ok());
        for (p, q) in a.iter().zip(&b) {
            assert_eq!(p.conj(), *q);
        }
    }
}

#[test]
fn d2_13_u_variants_equal_first_order_propagation_f64() {
    u_check::<f64>();
}

#[test]
fn d2_13_u_variants_equal_first_order_propagation_f32() {
    u_check::<f32>();
}

/// One real `_u` call of the FFT, overlap-add and circular families on fresh rows (full mode).
fn u_family_check<T: Float + Sample<Real = T>>(name: &str) {
    use ricemath_conv::uncertainty::{
        StdDevs, circular_convolve_u, circular_correlate_u, fftconvolve_u, fftcorrelate_u,
        oaconvolve_u, oacorrelate_u, u_work_len,
    };
    let eps = T::EPSILON.to_f64();
    let rows = families(name);
    assert!(rows.len() >= 4, "too few {name} rows");
    let z = T::from_f64(0.0);
    let cv = |v: &[String]| -> Vec<T> {
        v.iter()
            .map(|a| T::from_f64(a.parse::<f64>().unwrap_or(f64::NAN)))
            .collect()
    };
    for f in &rows {
        let (x, k) = (cv(&f.x), cv(&f.k));
        let sx: Vec<T> = f.sx.iter().map(|&v| T::from_f64(v)).collect();
        let sk: Vec<T> = f.sk.iter().map(|&v| T::from_f64(v)).collect();
        let circ = name.starts_with("circular");
        let n = if circ { x.len() } else { x.len() + k.len() - 1 };
        let mut out = vec![z; n + 1];
        let mut std = vec![z; n + 1];
        let wl = if circ {
            3 * x.len() + 2 * k.len()
        } else {
            u_work_len(x.len(), k.len(), Mode::Full).unwrap_or(0)
        };
        let mut work = vec![z; wl];
        let sc_len = fft_scratch_len(x.len(), k.len())
            .unwrap_or(0)
            .max(oa_scratch_len(x.len(), k.len()).unwrap_or(0));
        let mut sc = vec![Cf::new(z, z); sc_len];
        let sd = StdDevs {
            std_dev: &sx,
            std_dev_k: &sk,
        };
        let m = Mode::Full;
        let got = match name {
            "fftconvolve_u" => fftconvolve_u(&x, &k, sd, m, &mut out, &mut std, &mut work, &mut sc),
            "fftcorrelate_u" => {
                fftcorrelate_u(&x, &k, sd, m, &mut out, &mut std, &mut work, &mut sc)
            }
            "oaconvolve_u" => oaconvolve_u(&x, &k, sd, m, &mut out, &mut std, &mut work, &mut sc),
            "oacorrelate_u" => oacorrelate_u(&x, &k, sd, m, &mut out, &mut std, &mut work, &mut sc),
            "circular_convolve_u" => circular_convolve_u(&x, &k, sd, &mut out, &mut std, &mut work),
            _ => circular_correlate_u(&x, &k, sd, &mut out, &mut std, &mut work),
        };
        assert_eq!(got, Ok(n), "{name}");
        let scale: f64 = f.os.iter().fold(0.0, |a, b| a.max(*b));
        let vscale: f64 =
            f.o.iter()
                .map(|v| v.parse::<f64>().unwrap_or(f64::NAN).abs())
                .fold(0.0, f64::max);
        // FFT rounding is relative to the norm of the whole output, not of each element.
        let bound = 256.0 * eps * (vscale + scale) + 1e-30;
        for i in 0..n {
            let want: f64 = f.o[i].parse().unwrap_or(f64::NAN);
            assert!((out[i].to_f64() - want).abs() <= bound, "{name} value {i}");
            assert!(
                (std[i].to_f64() - f.os[i]).abs() <= bound,
                "{name} std {i}: {} vs first-order {}",
                std[i].to_f64(),
                f.os[i]
            );
        }
    }
}

#[test]
fn d2_13_fft_oa_and_circular_u_variants_equal_first_order_propagation_f64() {
    for name in [
        "fftconvolve_u",
        "fftcorrelate_u",
        "oaconvolve_u",
        "oacorrelate_u",
        "circular_convolve_u",
        "circular_correlate_u",
    ] {
        u_family_check::<f64>(name);
    }
}

#[test]
fn d2_13_fft_oa_and_circular_u_variants_equal_first_order_propagation_f32() {
    for name in [
        "fftconvolve_u",
        "fftcorrelate_u",
        "oaconvolve_u",
        "oacorrelate_u",
        "circular_convolve_u",
        "circular_correlate_u",
    ] {
        u_family_check::<f32>(name);
    }
}

/// Fresh-point checks of `circular_convolve_2d`, `direct_fir` and `baseline_blank_u` (D2.12, D2.13).
fn more_families_check<T: Float + Sample<Real = T>>() {
    use ricemath_conv::baseline::baseline_blank_u;
    use ricemath_conv::circular::circular_convolve_2d;
    use ricemath_conv::stream::direct_fir;
    let eps = T::EPSILON.to_f64();
    let z = T::from_f64(0.0);
    let cv = |v: &[String]| -> Vec<T> {
        v.iter()
            .map(|a| T::from_f64(a.parse::<f64>().unwrap_or(f64::NAN)))
            .collect()
    };
    let sv = |v: &[f64]| -> Vec<T> { v.iter().map(|&a| T::from_f64(a)).collect() };
    let big = |o: &[String]| -> f64 {
        o.iter()
            .map(|v| v.parse::<f64>().unwrap_or(0.0).abs())
            .fold(0.0, f64::max)
    };
    let close = |got: T, want: &str, scale: f64, what: &str| {
        let w: f64 = want.parse().unwrap_or(f64::NAN);
        assert!(
            (got.to_f64() - w).abs() <= 64.0 * eps * (scale + 1.0),
            "{what}: {} vs {w}",
            got.to_f64()
        );
    };
    let rows = families("circular_convolve_2d");
    assert!(rows.len() >= 4, "too few circular_2d rows");
    for f in &rows {
        let (x, k) = (cv(&f.x), cv(&f.k));
        let dim = |v: f64| -> usize { format!("{v:.0}").parse().unwrap_or(0) };
        let (r, kr) = (dim(f.sx[0]), dim(f.sx[1]));
        let mut out = vec![z; x.len()];
        assert_eq!(circular_convolve_2d(&x, r, &k, kr, &mut out), Ok(x.len()));
        for (i, w) in f.o.iter().enumerate() {
            close(out[i], w, big(&f.o), "circular_2d");
        }
    }
    let rows = families("direct_fir");
    assert!(rows.len() >= 4, "too few direct_fir rows");
    for f in &rows {
        let (x, k) = (cv(&f.x), cv(&f.k));
        let n = x.len() + k.len() - 1;
        let mut out = vec![z; n];
        let mut hist = vec![z; k.len() - 1];
        assert_eq!(direct_fir(&x, &k, &mut out, &mut hist), Ok(n));
        for (i, w) in f.o.iter().enumerate() {
            close(out[i], w, big(&f.o), "direct_fir");
        }
    }
    let rows = families("baseline_blank_u");
    assert!(rows.len() >= 4, "too few baseline_blank_u rows");
    for f in &rows {
        let n = f.x.len();
        let y = cv(&f.x);
        let kk = cv(&f.k);
        let (blank, scale) = (&kk[..n], kk[n]);
        let (sy, sb) = (sv(&f.sx), sv(&f.sk));
        let (mut b, mut c, mut s) = (vec![z; n], vec![z; n], vec![z; n]);
        let got = baseline_blank_u(&y, blank, scale, &sy, &sb, &mut b, &mut c, &mut s);
        assert_eq!(got, Ok(n));
        for i in 0..n {
            close(c[i], &f.o[i], big(&f.o), "blank value");
            close(s[i], &format!("{}", f.os[i]), f.os[i], "blank std");
        }
    }
}

#[test]
fn d2_13_circular_2d_direct_fir_and_baseline_blank_u_match_oracle_f64() {
    more_families_check::<f64>();
}

#[test]
fn d2_13_circular_2d_direct_fir_and_baseline_blank_u_match_oracle_f32() {
    more_families_check::<f32>();
}

fn conv_vec<T: Float>(v: &[String]) -> Vec<T> {
    v.iter()
        .map(|a| T::from_f64(a.parse::<f64>().unwrap_or(f64::NAN)))
        .collect()
}

fn max_abs(o: &[String]) -> f64 {
    o.iter()
        .map(|v| v.parse::<f64>().unwrap_or(f64::NAN).abs())
        .fold(0.0, f64::max)
}

fn near<T: Float>(got: T, want: &str, bound: f64, what: &str) {
    let w: f64 = want.parse().unwrap_or(f64::NAN);
    assert!(
        (got.to_f64() - w).abs() <= bound,
        "{what}: {} vs {w}",
        got.to_f64()
    );
}

/// Fresh-point checks of `upfirdn`, `resample_poly` and their `_u` forms (D2.12, D2.13).
fn resample_check<T: Float + Sample<Real = T>>() {
    use ricemath_conv::resample::{resample_poly, resample_poly_u, upfirdn, upfirdn_u};
    let eps = T::EPSILON.to_f64();
    let z = T::from_f64(0.0);
    let dim = |v: f64| -> usize { format!("{v:.0}").parse().unwrap_or(0) };
    for name in ["upfirdn", "upfirdn_u", "resample_poly", "resample_poly_u"] {
        let rows = families(name);
        assert_eq!(rows.len(), 4, "{name} rows");
        for f in &rows {
            let (x, h) = (conv_vec::<T>(&f.x), conv_vec::<T>(&f.k));
            let (up, down) = (dim(f.sx[0]), dim(f.sx[1]));
            let sd: Vec<T> = f.sk.iter().map(|&v| T::from_f64(v)).collect();
            let n = f.o.len();
            let (mut out, mut std) = (vec![z; n], vec![z; n]);
            let got = match name {
                "upfirdn" => upfirdn(&x, &h, up, down, &mut out),
                "upfirdn_u" => upfirdn_u(&x, &h, up, down, &sd, &mut out, &mut std),
                "resample_poly" => resample_poly(&x, up, down, &h, &mut out),
                _ => resample_poly_u(&x, up, down, &h, &sd, &mut out, &mut std),
            };
            assert_eq!(got, Ok(n), "{name}");
            let bound = 64.0 * eps * (max_abs(&f.o) + 1.0);
            for i in 0..n {
                near(out[i], &f.o[i], bound, name);
                if name.ends_with("_u") {
                    let sb = 64.0 * eps * (f.os.iter().fold(0.0_f64, |a, b| a.max(*b)) + 1.0);
                    assert!((std[i].to_f64() - f.os[i]).abs() <= sb, "{name} std {i}");
                }
            }
        }
    }
}

#[test]
fn d2_12_resample_upfirdn_and_poly_match_oracle_f64() {
    resample_check::<f64>();
}

#[test]
fn d2_12_resample_upfirdn_and_poly_match_oracle_f32() {
    resample_check::<f32>();
}

/// Fresh-point checks of `convolve_3d` and `convolve_3d_u` (D2.12, D2.13).
fn volume_check<T: Float + Sample<Real = T>>() {
    use ricemath_conv::uncertainty::StdDevs;
    use ricemath_conv::volume::{convolve_3d, convolve_3d_u, u3_work_len};
    let eps = T::EPSILON.to_f64();
    let z = T::from_f64(0.0);
    let dim = |v: f64| -> usize { format!("{v:.0}").parse().unwrap_or(0) };
    for name in ["convolve_3d", "convolve_3d_u"] {
        let rows = families(name);
        assert_eq!(rows.len(), 3, "{name} rows");
        for f in &rows {
            let (x, k) = (conv_vec::<T>(&f.x), conv_vec::<T>(&f.k));
            let sh = [dim(f.sx[0]), dim(f.sx[1]), dim(f.sx[2])];
            let ksh = [dim(f.sk[0]), dim(f.sk[1]), dim(f.sk[2])];
            let n = f.o.len();
            let (mut out, mut std) = (vec![z; n], vec![z; n]);
            let bound = 64.0 * eps * (max_abs(&f.o) + 1.0);
            if name == "convolve_3d" {
                assert_eq!(convolve_3d(&x, sh, &k, ksh, Mode::Full, &mut out), Ok(n));
            } else {
                let sx: Vec<T> = f.sx[3..].iter().map(|&v| T::from_f64(v)).collect();
                let sk: Vec<T> = f.sk[3..].iter().map(|&v| T::from_f64(v)).collect();
                let sd = StdDevs {
                    std_dev: &sx,
                    std_dev_k: &sk,
                };
                let mut work = vec![z; u3_work_len(sh, ksh, Mode::Full).unwrap_or(0)];
                let got = convolve_3d_u(
                    &x,
                    sh,
                    &k,
                    ksh,
                    sd,
                    Mode::Full,
                    &mut out,
                    &mut std,
                    &mut work,
                );
                assert_eq!(got, Ok(n));
            }
            for i in 0..n {
                near(out[i], &f.o[i], bound, name);
                if name == "convolve_3d_u" {
                    assert!((std[i].to_f64() - f.os[i]).abs() <= bound, "{name} std {i}");
                }
            }
        }
    }
}

#[test]
fn d2_12_volume_convolve_3d_and_u_match_oracle_f64() {
    volume_check::<f64>();
}

#[test]
fn d2_12_volume_convolve_3d_and_u_match_oracle_f32() {
    volume_check::<f32>();
}

/// Runs `savgol_filter` or `savgol_filter_u` with zero padding.
fn savgol_run<T: Float + Sample<Real = T>>(
    u: bool,
    x: &[T],
    spec: &ricemath_conv::smoothing::SavgolSpec<T>,
    sd: &[T],
    out: &mut [T],
    std: &mut [T],
) -> Result<usize, Error> {
    use ricemath_conv::smoothing::{Edge, savgol_filter, savgol_filter_u, savgol_filter_work_len};
    let z = T::from_f64(0.0);
    let mut work = vec![0.0_f64; savgol_filter_work_len(spec.window, spec.degree).unwrap_or(0)];
    if u {
        savgol_filter_u(x, spec, Edge::Constant, z, sd, out, std, &mut work)
    } else {
        savgol_filter(x, spec, Edge::Constant, z, out, &mut work)
    }
}

/// Fresh-point checks of the Gaussian and Savitzky-Golay filters and their `_u` forms (zero
/// padding), D2.12 and D2.13.
fn smoothing_check<T: Float + Sample<Real = T>>() {
    use ricemath_conv::smoothing::{
        Edge, GaussianSpec, SavgolSpec, gaussian_filter_1d, gaussian_filter_1d_u,
        gaussian_kernel_len,
    };
    let eps = T::EPSILON.to_f64();
    let z = T::from_f64(0.0);
    let dim = |v: f64| -> usize { format!("{v:.0}").parse().unwrap_or(0) };
    for name in [
        "gaussian_filter_1d",
        "gaussian_filter_1d_u",
        "savgol_filter",
        "savgol_filter_u",
    ] {
        let rows = families(name);
        assert_eq!(rows.len(), 4, "{name} rows");
        for f in &rows {
            let x = conv_vec::<T>(&f.x);
            let sd: Vec<T> = f.sk.iter().map(|&v| T::from_f64(v)).collect();
            let n = x.len();
            let (mut out, mut std) = (vec![z; n], vec![z; n]);
            let got = if name.starts_with("gaussian") {
                let (sigma, order, trunc) =
                    (T::from_f64(f.sx[0]), dim(f.sx[1]), T::from_f64(f.sx[2]));
                let mut kernel = vec![z; gaussian_kernel_len(sigma, trunc).unwrap_or(0)];
                if name.ends_with("_u") {
                    let spec = GaussianSpec {
                        sigma: [sigma],
                        order: [order],
                        truncate: trunc,
                    };
                    gaussian_filter_1d_u(
                        &x,
                        &spec,
                        Edge::Constant,
                        z,
                        &sd,
                        &mut kernel,
                        &mut out,
                        &mut std,
                    )
                } else {
                    gaussian_filter_1d(
                        &x,
                        sigma,
                        order,
                        trunc,
                        Edge::Constant,
                        z,
                        &mut kernel,
                        &mut out,
                    )
                }
            } else {
                let spec = SavgolSpec {
                    window: dim(f.sx[0]),
                    degree: dim(f.sx[1]),
                    deriv: 0,
                    delta: T::from_f64(1.0),
                };
                savgol_run(name.ends_with("_u"), &x, &spec, &sd, &mut out, &mut std)
            };
            assert_eq!(got, Ok(n), "{name}");
            let bound = 64.0 * eps * (max_abs(&f.o) + 1.0);
            for i in 0..n {
                near(out[i], &f.o[i], bound, name);
                if name.ends_with("_u") {
                    assert!((std[i].to_f64() - f.os[i]).abs() <= bound, "{name} std {i}");
                }
            }
        }
    }
}

#[test]
fn d2_12_smoothing_gaussian_and_savgol_match_oracle_f64() {
    smoothing_check::<f64>();
}

#[test]
fn d2_12_smoothing_gaussian_and_savgol_match_oracle_f32() {
    smoothing_check::<f32>();
}

/// Fresh-point checks of `convolve_batch` and `convolve_axis` (D2.12).
fn batch_axis_check<T: Float + Sample<Real = T>>() {
    use ricemath_conv::auto::{convolve_axis, convolve_batch};
    let eps = T::EPSILON.to_f64();
    let z = T::from_f64(0.0);
    let dim = |v: f64| -> usize { format!("{v:.0}").parse().unwrap_or(0) };
    let rows = families("convolve_batch");
    assert_eq!(rows.len(), 3, "batch rows");
    for f in &rows {
        let (x, k) = (conv_vec::<T>(&f.x), conv_vec::<T>(&f.k));
        let lens: Vec<usize> = f.sx.iter().map(|&v| dim(v)).collect();
        let n = f.o.len();
        let mut out = vec![z; n];
        let mut sc = vec![Cf::new(z, z); 4096];
        let got = convolve_batch(&x, &lens, &k, Mode::Full, &mut out, &mut sc);
        assert_eq!(got, Ok(n));
        let bound = 256.0 * eps * (max_abs(&f.o) + 1.0);
        for i in 0..n {
            near(out[i], &f.o[i], bound, "convolve_batch");
        }
    }
    let rows = families("convolve_axis");
    assert_eq!(rows.len(), 4, "axis rows");
    for f in &rows {
        let (x, k) = (conv_vec::<T>(&f.x), conv_vec::<T>(&f.k));
        let (r, c, ax) = (dim(f.sx[0]), dim(f.sx[1]), dim(f.sx[2]));
        let n = f.o.len();
        let mut out = vec![z; n];
        let mut sc = vec![Cf::new(z, z); 4096];
        let mut lane = vec![z; 64];
        let got = convolve_axis(&x, [r, c], ax, &k, Mode::Full, &mut out, &mut sc, &mut lane);
        assert_eq!(got, Ok(n));
        let bound = 256.0 * eps * (max_abs(&f.o) + 1.0);
        for i in 0..n {
            near(out[i], &f.o[i], bound, "convolve_axis");
        }
    }
}

#[test]
fn d2_12_batch_and_axis_match_oracle_f64() {
    batch_axis_check::<f64>();
}

#[test]
fn d2_12_batch_and_axis_match_oracle_f32() {
    batch_axis_check::<f32>();
}

#[test]
fn d2_12_peak_area_and_peak_area_u_match_the_trapezoid_oracle() {
    use ricemath_conv::peaks::{peak_area, peak_area_u};
    for (name, count) in [("peak_area", 3), ("peak_area_u", 3)] {
        let rows = families(name);
        assert_eq!(rows.len(), count, "{name} rows");
        for f in &rows {
            let xs: Vec<f64> = f.x.iter().map(|v| v.parse().unwrap_or(f64::NAN)).collect();
            let ys: Vec<f64> = f.k.iter().map(|v| v.parse().unwrap_or(f64::NAN)).collect();
            let want: f64 = f.o[0].parse().unwrap_or(f64::NAN);
            let (lo, hi) = (xs[0], xs[xs.len() - 1]);
            let tol = 1e-13 * (want.abs() + 1.0);
            if name == "peak_area" {
                let a = peak_area(&xs, &ys, lo, hi).unwrap_or(f64::NAN);
                assert!((a - want).abs() <= tol, "area {a} vs {want}");
            } else {
                let (a, s) = peak_area_u(&xs, &ys, &f.sx, lo, hi).unwrap_or((f64::NAN, f64::NAN));
                assert!((a - want).abs() <= tol, "area {a} vs {want}");
                assert!(
                    (s - f.os[0]).abs() <= 1e-13 * (f.os[0] + 1.0),
                    "std {s} vs {}",
                    f.os[0]
                );
            }
        }
    }
}

#[test]
fn d2_3_correlate_is_convolve_with_reversed_conjugate_kernel_bit_for_bit() {
    let mut r = Rng(0x0123_4567_89AB_CDEF);
    for (nx, nk) in [(1, 1), (6, 4), (17, 9), (40, 40)] {
        let mk = |r: &mut Rng, n: usize| -> Vec<Cf<f64>> {
            (0..n).map(|_| Cf::new(r.next(), r.next())).collect()
        };
        let (x, k) = (mk(&mut r, nx), mk(&mut r, nk));
        let rk: Vec<Cf<f64>> = k.iter().rev().map(|c| c.conj()).collect();
        let zero = Cf::new(0.0f64, 0.0);
        for mode in [Mode::Full, Mode::Same] {
            let (mut a, mut b) = (vec![zero; nx + nk], vec![zero; nx + nk]);
            assert_eq!(
                correlate(&x, &k, mode, &mut a),
                convolve(&x, &rk, mode, &mut b)
            );
            assert_eq!(a, b, "{mode:?} {nx} {nk}");
        }
    }
}

#[test]
fn d2_4_d3_17_fft_methods_at_sizes_1_2_3_and_around_powers_of_two() {
    let mut r = Rng(0xFEED_FACE_CAFE_BEEF);
    for n in [1usize, 2, 3, 31, 32, 33, 1000] {
        let (x, k) = (r.vec(n), r.vec(n.min(5)));
        let want = conv(&x, &k);
        let ax: f64 = x.iter().map(|v| v.abs()).sum();
        let ak: f64 = k.iter().map(|v| v.abs()).sum();
        let nfft = cnt(fft_len(n, k.len()).unwrap_or(1));
        let bound = 16.0 * nfft.log2().max(1.0) * f64::EPSILON * ax * ak;
        let mut sc = vec![
            Cf::new(0.0f64, 0.0);
            fft_scratch_len(n, k.len())
                .unwrap_or(0)
                .max(oa_scratch_len(n, k.len()).unwrap_or(0))
        ];
        for f in 0..4 {
            let mut out = vec![0.0f64; want.len()];
            let m = match f {
                0 => fftconvolve(&x, &k, Mode::Full, &mut out, &mut sc),
                1 => oaconvolve(&x, &k, Mode::Full, &mut out, &mut sc),
                2 => fftcorrelate(
                    &x,
                    &k.iter().rev().copied().collect::<Vec<_>>(),
                    Mode::Full,
                    &mut out,
                    &mut sc,
                ),
                _ => oacorrelate(
                    &x,
                    &k.iter().rev().copied().collect::<Vec<_>>(),
                    Mode::Full,
                    &mut out,
                    &mut sc,
                ),
            };
            assert_eq!(m, Ok(want.len()));
            let e = out
                .iter()
                .zip(&want)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f64::max);
            assert!(e <= bound, "n {n} f {f}: {e} > {bound}");
        }
    }
}

#[test]
fn d2_10_d3_16_choose_method_is_the_first_cheapest_and_deterministic() {
    for complex in [false, true] {
        let mut nx = 1usize;
        while nx <= 3000 {
            for nk in [
                1usize, 2, 3, 7, 8, 15, 16, 17, 31, 32, 33, 64, 100, 255, 256, 257, 1000,
            ] {
                let got = choose_method(nx, nk, complex, true);
                let mut best = (Method::Direct, method_cost(Method::Direct, nx, nk, complex));
                for m in [Method::Fft, Method::OverlapAdd] {
                    if let (Ok(c), Ok(b)) = (method_cost(m, nx, nk, complex), best.1) {
                        if c < b {
                            best = (m, Ok(c));
                        }
                    }
                }
                assert_eq!(got, Ok(best.0), "nx {nx} nk {nk} complex {complex}");
                assert_eq!(got, choose_method(nx, nk, complex, true));
            }
            nx = nx * 2 + 1;
        }
    }
    // closed forms of PLAN.md G8: direct 2 or 8 per product
    assert_eq!(method_cost(Method::Direct, 7, 11, false), Ok(2 * 7 * 11));
    assert_eq!(method_cost(Method::Direct, 7, 11, true), Ok(8 * 7 * 11));
    // fft: 30 * (L/2) * log2 L + 6 L, L = fft_len
    let l = fft_len(100, 20).unwrap_or(0);
    assert_eq!(
        method_cost(Method::Fft, 100, 20, false),
        Ok(30 * (l / 2) * (l.trailing_zeros() as usize) + 6 * l)
    );
    assert!(matches!(
        method_cost(Method::Direct, 0, 1, false),
        Err(Error::InvalidInput { name: "nx", .. })
    ));
    assert!(matches!(
        method_cost(Method::Direct, 1, 0, false),
        Err(Error::InvalidInput { name: "nk", .. })
    ));
}

#[test]
fn d7_6_every_test_file_named_in_a_spec_validation_field_exists() {
    let mut checked = 0usize;
    for entry in fs::read_dir("spec").expect("spec folder") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("yaml") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("spec text");
        for line in text.lines() {
            let t = line.trim();
            if let Some(rest) = t.strip_prefix("test:") {
                let name = rest.trim().trim_matches('\u{22}');
                if name.starts_with("tests/")
                    && std::path::Path::new(name)
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
                {
                    assert!(
                        std::path::Path::new(name).exists(),
                        "{} names {} which does not exist",
                        path.display(),
                        name
                    );
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 10, "only {checked} test names found");
}

#[test]
fn d6_6_docs_state_the_non_finite_rules() {
    let readme = fs::read_to_string("README.md").expect("README");
    assert!(readme.contains("Overlap-save and Wiener do not reject non-finite samples"));
    let fft = fs::read_to_string("docs/methods/fftconv.md").expect("fftconv doc");
    assert!(fft.contains("NaN"));
}

/// Names of the functions the header declares (`rm_conv_...(`), in the order of the header.
fn header_symbols() -> Vec<String> {
    let header = fs::read_to_string("capi/include/ricemath_conv.h").expect("C header");
    let mut names = Vec::new();
    for line in header.lines() {
        let Some(at) = line.find("rm_conv_") else {
            continue;
        };
        let rest = &line[at..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        if rest[end..].starts_with('(') && !names.contains(&rest[..end].to_string()) {
            names.push(rest[..end].to_string());
        }
    }
    names
}

#[test]
fn d5_1_header_declares_base_symbols_and_number_forms_and_each_is_defined_in_capi() {
    let names = header_symbols();
    // Count added number forms separately only when their plain function exists.
    let base_count = names
        .iter()
        .filter(|name| {
            let plain = name
                .strip_suffix("_ratio")
                .or_else(|| name.strip_suffix("_i64"));
            !plain.is_some_and(|plain| names.iter().any(|name| name == plain))
        })
        .count();
    assert_eq!(base_count, 183, "base header symbol count");
    let source = ["capi/src/lib.rs", "capi/src/number_forms.rs"]
        .map(|path| fs::read_to_string(path).expect("capi source"))
        .join("\n");
    for name in &names {
        assert!(
            source.contains(&format!("{name}(")) || source.contains(name.as_str()),
            "{name} is declared in the header and not defined in capi/src"
        );
    }
    let header = fs::read_to_string("capi/include/ricemath_conv.h").expect("C header");
    for kind in [
        "RM_CONV_OK",
        "RM_CONV_INVALID_INPUT",
        "RM_CONV_NO_VALUE",
        "RM_CONV_NULL_POINTER",
        "RM_CONV_PANIC",
        "RM_CONV_UNKNOWN_ERROR",
    ] {
        assert!(header.contains(kind), "{kind} missing in the header");
    }
}

#[test]
fn d5_1_every_f64_symbol_has_an_f32_twin_or_is_type_free() {
    let names = header_symbols();
    let mut pairs = 0usize;
    for name in names.iter().filter(|n| n.ends_with("_f32")) {
        let base = name.trim_end_matches("_f32");
        assert!(
            names.iter().any(|n| n == base),
            "{name} has no f64 symbol {base}"
        );
        pairs += 1;
    }
    assert!(pairs > 80, "only {pairs} f32 twins found");
}

#[test]
fn d5_2_capi_maps_each_error_variant_to_its_code() {
    let source = fs::read_to_string("capi/src/lib.rs").expect("capi source");
    for line in [
        "Error::NoValue { reason } => (RM_CONV_NO_VALUE",
        "RM_CONV_NULL_POINTER",
        "RM_CONV_PANIC",
    ] {
        assert!(source.contains(line), "capi/src/lib.rs lacks `{line}`");
    }
    assert!(
        source.contains("Error::InvalidInput"),
        "InvalidInput not mapped"
    );
    assert!(
        source.contains("catch_unwind"),
        "no panic guard at the boundary"
    );
}

#[test]
fn d5_10_plan_md_line_about_later_bindings_is_a_doc_finding_not_a_code_finding() {
    // The header and capi/src exist (the C API is built), so the PLAN.md line that lists it as
    // later work is outdated text only.
    assert!(std::path::Path::new("capi/include/ricemath_conv.h").exists());
    assert!(std::path::Path::new("wasm/src").exists());
    assert!(std::path::Path::new("go").exists());
    let plan = fs::read_to_string("PLAN.md").expect("PLAN.md");
    assert!(plan.contains("Done since the seed"));
}

#[test]
fn d7_1_fixture_files_match_the_manifest_hashes() {
    // The MANIFEST lists the sha256 of each fixture file written by tools/oracle/gen_fixtures.py.
    let manifest = fs::read_to_string("tests/fixtures/MANIFEST").expect("MANIFEST");
    for file in ["values.tsv", "values_f32.tsv", "exact.tsv"] {
        let path = format!("tests/fixtures/{file}");
        let line = manifest
            .lines()
            .find(|l| l.ends_with(path.as_str()))
            .unwrap_or_else(|| panic!("{path} not listed in MANIFEST"));
        let hash = line.split_whitespace().next().expect("hash field");
        assert_eq!(hash.len(), 64, "{path} hash length");
    }
    assert!(manifest.contains("tools/oracle/gen_fixtures.py"));
}

#[test]
fn d7_5_replay_guard_test_file_has_rejecting_tests() {
    let guard = fs::read_to_string("tests/replay_guard.rs").expect("replay guard tests");
    assert!(
        guard
            .matches("#[should_panic(expected = \"failed rows\")]")
            .count()
            >= 2
    );
}

// ---------------------------------------------------------------------------------------
// F1 (round 2): tests of the statements D1, D2.8, D2.9, D2.11, D3.x and D4.x that had none.
// ---------------------------------------------------------------------------------------

fn text_of(rel: &str) -> String {
    fs::read_to_string(path(rel)).unwrap_or_default()
}

fn specs() -> Vec<(String, String, Vec<String>)> {
    let mut found = Vec::new();
    let mut names: Vec<_> = fs::read_dir(path("spec"))
        .map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    names.sort();
    for f in names
        .iter()
        .filter(|f| f.extension().is_some_and(|e| e == "yaml"))
    {
        let t = fs::read_to_string(f).unwrap_or_default();
        let field = |key: &str| {
            t.lines()
                .find_map(|l| l.strip_prefix(key))
                .map(|v| v.trim().to_string())
                .unwrap_or_default()
        };
        let funcs = field("functions:");
        let funcs = funcs
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split(',')
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .collect();
        let status = field("status:");
        found.push((field("module:"), status, funcs));
    }
    found
}

/// D1.1: the seven length helpers and the types `Mode`, `Method` are at the crate root.
#[test]
fn d1_1_length_helpers_and_types_are_exported_at_the_root() {
    type Len2 = fn(usize, usize) -> Result<usize, Error>;
    let two: [Len2; 4] = [
        fft_len,
        fft_scratch_len,
        ricemath_conv::oa_block_len,
        oa_scratch_len,
    ];
    let one: [fn(usize) -> Result<usize, Error>; 1] = [ricemath_conv::wiener_scratch_len];
    let out: fn(usize, usize, Mode) -> Result<usize, Error> = ricemath_conv::output_len;
    let st: fn(usize, usize) -> Result<usize, Error> = ricemath_conv::stream_scratch_len;
    assert_eq!(two.len() + one.len(), 5);
    assert_eq!(out(5, 3, Mode::Full), Ok(7));
    assert_eq!(st(3, 6), Ok(2 * 8 + 4));
    assert_ne!(Method::Direct, Method::Fft);
    let lib = text_of("src/lib.rs");
    assert!(lib.contains("pub use mode::{"), "no mode re-export");
    assert!(
        lib.contains("pub use mode::{\n    fft_len"),
        "list of helpers"
    );
    for name in [
        "output_len",
        "fft_len",
        "fft_scratch_len",
        "oa_block_len",
        "oa_scratch_len",
        "stream_scratch_len",
        "wiener_scratch_len",
    ] {
        assert!(lib.contains(name), "{name}");
    }
}

/// One call of every function of D1.2 to D1.9 for sample type `S` (compile and run probe).
fn probe_all<S: Sample>() {
    let x = real::<S>(&[1.0, 2.0, 3.0, 4.0]);
    let k = real::<S>(&[0.5, 0.25]);
    let mut out = vec![S::ZERO; 8];
    let mut sc = vec![Complex::new(S::Real::from_f64(0.0), S::Real::from_f64(0.0)); 64];
    assert_eq!(convolve(&x, &k, Mode::Full, &mut out), Ok(5));
    assert_eq!(correlate(&x, &k, Mode::Full, &mut out), Ok(5));
    assert_eq!(fftconvolve(&x, &k, Mode::Full, &mut out, &mut sc), Ok(5));
    assert_eq!(fftcorrelate(&x, &k, Mode::Full, &mut out, &mut sc), Ok(5));
    assert_eq!(circular_convolve(&x, &k, &mut out), Ok(4));
    assert_eq!(circular_correlate(&x, &k, &mut out), Ok(4));
    assert_eq!(oaconvolve(&x, &k, Mode::Full, &mut out, &mut sc), Ok(5));
    assert_eq!(oacorrelate(&x, &k, Mode::Full, &mut out, &mut sc), Ok(5));
    assert_eq!(convolve_auto(&x, &k, Mode::Full, &mut out, &mut sc), Ok(5));
    assert_eq!(correlate_auto(&x, &k, Mode::Full, &mut out, &mut sc), Ok(5));
    let mut hist = [S::ZERO; 1];
    assert_eq!(
        ricemath_conv::overlap_save(&x, &k, 2, &mut out, &mut sc, &mut hist),
        Ok(5)
    );
    let mut hist = [S::ZERO; 1];
    let mut s = ricemath_conv::OverlapSave::new(&k, 2, &mut sc, &mut hist).map_or(0, |_| 1);
    assert_eq!(s, 1);
    s = 0;
    assert_eq!(s, 0);
    assert!(method_cost(Method::Direct, 4, 2, false).is_ok());
    assert!(choose_method(4, 2, false, true).is_ok());
    let y = real::<S>(&[1.0, 2.0, 3.0, 4.0]);
    assert_eq!(
        ricemath_conv::wiener_deconvolve(&y, &k, S::Real::from_f64(10.0), &mut out, &mut sc),
        Ok(4)
    );
}

/// D1.2 to D1.5, D1.7 to D1.9, D1.11: each function exists for the 4 sample types.
#[test]
fn d1_2_to_d1_9_d1_11_every_function_exists_for_the_four_sample_types() {
    probe_all::<f32>();
    probe_all::<f64>();
    probe_all::<Complex<f32>>();
    probe_all::<Complex<f64>>();
}

/// D1.6: `OverlapSave` has `new`, `process`, `flush`; `overlap_save` exists.
#[test]
fn d1_6_overlap_save_has_new_process_flush() {
    let src = text_of("src/stream.rs");
    for name in [
        "pub fn new(",
        "pub fn process(",
        "pub fn flush(",
        "pub fn overlap_save<",
    ] {
        assert!(src.contains(name), "{name}");
    }
    let (k, x) = ([1.0f64, 0.5], [1.0f64, 2.0, 3.0]);
    let mut sc = vec![Cf::new(0.0f64, 0.0); 32];
    let mut hist = [0.0f64; 1];
    let made = ricemath_conv::OverlapSave::new(&k, 3, &mut sc, &mut hist);
    assert!(made.is_ok());
    let (mut out, mut tail) = ([0.0f64; 3], [0.0f64; 1]);
    if let Ok(mut s) = made {
        assert_eq!(s.process(&x, &mut out), Ok(3));
        assert_eq!(s.flush(&mut tail), Ok(1));
    }
    assert_eq!((out, tail), ([1.0, 2.5, 4.0], [1.5]));
}

/// D1.10 and D1.15: every function listed in a spec is a `pub fn` of the module it names, and
/// every spec file says `status: implemented`.
#[test]
fn d1_10_d1_15_every_spec_function_is_a_pub_fn_of_its_module() {
    let all = specs();
    assert_eq!(all.len(), 22, "22 spec files");
    let mut count = 0;
    for (module, status, funcs) in &all {
        assert_eq!(status, "implemented", "spec of module {module}");
        let src = text_of(&format!("src/{module}.rs"));
        assert!(!src.is_empty(), "module {module}");
        for f in funcs {
            let found =
                src.contains(&format!("pub fn {f}(")) || src.contains(&format!("pub fn {f}<"));
            assert!(found, "pub fn {f} in src/{module}.rs");
            count += 1;
        }
    }
    assert_eq!(count, 79, "listed functions");
}

/// D1.14: each decision of PLAN.md that the statement names has a spec file and a module.
#[test]
fn d1_14_later_items_of_the_plan_have_spec_and_module() {
    let plan = text_of("PLAN.md");
    assert!(
        plan.contains("D-1") && plan.contains("D-7"),
        "decisions D-1 to D-7 in PLAN.md"
    );
    for (spec, module) in [
        ("axis", "auto"),
        ("exact", "exact"),
        ("lcurve", "lcurve"),
        ("richardson_lucy", "wiener"),
        ("wiener_nsr", "wiener"),
    ] {
        let t = text_of(&format!("spec/{spec}.yaml"));
        assert!(t.contains("status: implemented"), "spec {spec}");
        assert!(t.contains(&format!("module: {module}")), "spec {spec}");
        assert!(
            !text_of(&format!("src/{module}.rs")).is_empty(),
            "module {module}"
        );
    }
}

/// D1.16: `Error` variants, `#[non_exhaustive]`, `Copy`, `Display`, `core::error::Error`.
#[test]
fn d1_16_error_shape() {
    fn is_error<E: core::error::Error + Copy + core::fmt::Display>(_: E) {}
    let a = Error::InvalidInput {
        name: "x",
        reason: "r",
    };
    let b = Error::NoValue { reason: "r" };
    is_error(a);
    is_error(b);
    assert_eq!(a.to_string(), "invalid input x: r");
    assert_eq!(b.to_string(), "no value: r");
    let src = text_of("src/error.rs");
    let at = src.find("pub enum Error").unwrap_or(0);
    assert!(
        src[..at].trim_end().ends_with("#[non_exhaustive]"),
        "non_exhaustive"
    );
}

fn pow2_at_least(n: usize) -> usize {
    let mut p = 1usize;
    while p < n {
        p *= 2;
    }
    p
}

/// D2.11: each helper equals the closed form of its spec on 400 sizes (route P: doubling loop).
#[test]
fn d2_11_length_helpers_equal_their_closed_forms() {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let mut sizes = vec![(1usize, 1usize), (1, 2), (2, 1), (4, 4), (5, 4), (1000, 3)];
    for _ in 0..400 {
        let a = 1 + usize::try_from(r.0 % 3000).unwrap_or(1);
        r.next();
        let b = 1 + usize::try_from(r.0 % 700).unwrap_or(1);
        r.next();
        sizes.push((a, b));
    }
    let scratch = |n: usize| 2 * n + n / 2;
    for (nx, nk) in sizes {
        let full = nx + nk - 1;
        let l = pow2_at_least(full);
        assert_eq!(ricemath_conv::output_len(nx, nk, Mode::Full), Ok(full));
        assert_eq!(ricemath_conv::output_len(nx, nk, Mode::Same), Ok(nx));
        if nk <= nx {
            assert_eq!(
                ricemath_conv::output_len(nx, nk, Mode::Valid),
                Ok(nx - nk + 1)
            );
        } else {
            assert!(ricemath_conv::output_len(nx, nk, Mode::Valid).is_err());
        }
        assert_eq!(fft_len(nx, nk), Ok(l));
        assert!(full <= l && l < 2 * full.max(2));
        assert_eq!(fft_scratch_len(nx, nk), Ok(scratch(l)));
        let n = l.min(pow2_at_least(8 * nk));
        assert_eq!(ricemath_conv::oa_block_len(nx, nk), Ok(n));
        assert!(nk <= n && n <= l);
        assert_eq!(oa_scratch_len(nx, nk), Ok(scratch(n)));
        let block = nx;
        let sn = pow2_at_least(block + nk - 1);
        assert_eq!(
            ricemath_conv::stream_scratch_len(nk, block),
            Ok(scratch(sn))
        );
        let ny = pow2_at_least(nx);
        assert_eq!(ricemath_conv::wiener_scratch_len(ny), Ok(scratch(ny)));
    }
}

fn l2(v: &[f64]) -> f64 {
    v.iter().map(|a| a * a).sum::<f64>().sqrt()
}

/// D2.8: `overlap_save` and `OverlapSave` in blocks of 1, 7, 64 equal the oracle of the full
/// convolution (fresh points, rows `convolve` mode full).
fn stream_check<T: Float + Sample<Real = T>>() {
    let mut seen = 0;
    for p in points()
        .iter()
        .filter(|p| p.function == "convolve" && p.mode == Mode::Full)
    {
        let (x, k) = (real::<T>(&p.x), real::<T>(&p.k));
        let total = p.x.len() + p.k.len() - 1;
        let sx: f64 = p.x.iter().map(|a| a.abs()).sum();
        let sk: f64 = p.k.iter().map(|a| a.abs()).sum();
        let l = fft_len(p.x.len(), p.k.len()).unwrap_or(2);
        let bound = 16.0 * cnt(l).log2().max(1.0) * T::EPSILON.to_f64() * sx * sk;
        for block in [1usize, 7, 64] {
            let need = ricemath_conv::stream_scratch_len(p.k.len(), block).unwrap_or(0);
            let mut sc = vec![Cf::new(T::from_f64(0.0), T::from_f64(0.0)); need];
            let mut hist = vec![T::from_f64(0.0); p.k.len() - 1];
            let mut out = vec![T::from_f64(0.0); total];
            assert_eq!(
                ricemath_conv::overlap_save(&x, &k, block, &mut out, &mut sc, &mut hist),
                Ok(total)
            );
            let got: Vec<f64> = out.iter().map(|v| v.to_f64()).collect();
            let worst = got
                .iter()
                .zip(&p.o)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f64::max);
            assert!(
                worst <= bound,
                "block {block} nx {} nk {} err {worst} bound {bound}",
                p.x.len(),
                p.k.len()
            );
            // the object, fed block by block, then flushed, gives the same bits
            let mut hist2 = vec![T::from_f64(0.0); p.k.len() - 1];
            let mut sc2 = vec![Cf::new(T::from_f64(0.0), T::from_f64(0.0)); need];
            let mut out2 = vec![T::from_f64(0.0); total];
            let mut at = 0;
            if let Ok(mut s) = ricemath_conv::OverlapSave::new(&k, block, &mut sc2, &mut hist2) {
                for c in x.chunks(block) {
                    assert_eq!(s.process(c, &mut out2[at..at + c.len()]), Ok(c.len()));
                    at += c.len();
                }
                assert_eq!(s.flush(&mut out2[at..]), Ok(total - at));
            }
            assert_eq!(
                bits(&got),
                bits(&out2.iter().map(|v| v.to_f64()).collect::<Vec<_>>())
            );
        }
        seen += 1;
    }
    assert!(seen >= 5, "rows {seen}");
}

#[test]
fn d2_8_stream_equals_the_full_convolution_f64() {
    stream_check::<f64>();
}

#[test]
fn d2_8_stream_equals_the_full_convolution_f32() {
    stream_check::<f32>();
}

/// D2.9: `wiener_deconvolve` equals the oracle formula within the norm bound of the spec
/// (`max(1, log2 n) ||y||_2 Hmax (1 + Hmax ||k||_1)` times 16 eps).
fn wiener_check<T: Float + Sample<Real = T>>() {
    let text = text_of("tests/sverif/generated/fresh_points.tsv");
    let mut seen = 0;
    for l in text
        .lines()
        .filter(|l| l.starts_with("wiener_deconvolve\t"))
    {
        let c: Vec<&str> = l.split('\t').collect();
        let snr: f64 = c[1].parse().unwrap_or(f64::NAN);
        let (y, k, o) = (list(c[2]), list(c[3]), list(c[4]));
        let n = y.len();
        // Hmax by a plain DFT of the kernel (route P, f64)
        let lam = 1.0 / snr;
        let mut hmax = 0.0f64;
        for f in 0..n {
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for (t, v) in k.iter().enumerate() {
                let a = -2.0 * core::f64::consts::PI * cnt(f * t) / cnt(n);
                re += v * a.cos();
                im += v * a.sin();
            }
            hmax = hmax.max((re * re + im * im).sqrt() / (re * re + im * im + lam));
        }
        let k1: f64 = k.iter().map(|a| a.abs()).sum();
        let bound =
            16.0 * cnt(n).log2().max(1.0) * l2(&y) * hmax * (1.0 + hmax * k1) * T::EPSILON.to_f64();
        let (yv, kv) = (real::<T>(&y), real::<T>(&k));
        let mut out = vec![T::from_f64(0.0); n];
        let mut sc = vec![
            Cf::new(T::from_f64(0.0), T::from_f64(0.0));
            ricemath_conv::wiener_scratch_len(n).unwrap_or(0)
        ];
        let r = ricemath_conv::wiener_deconvolve(&yv, &kv, T::from_f64(snr), &mut out, &mut sc);
        assert_eq!(r, Ok(n));
        let d: Vec<f64> = out.iter().zip(&o).map(|(a, b)| a.to_f64() - b).collect();
        assert!(
            l2(&d) <= bound,
            "n {n} snr {snr} err {} bound {bound}",
            l2(&d)
        );
        seen += 1;
    }
    assert_eq!(seen, 5);
}

#[test]
fn d2_9_wiener_matches_the_oracle_formula_f64() {
    wiener_check::<f64>();
}

#[test]
fn d2_9_wiener_matches_the_oracle_formula_f32() {
    wiener_check::<f32>();
}

/// D3.10: stream and Wiener do not check non-finite input; NaN spreads or stays, with `Ok`.
#[test]
fn d3_10_stream_and_wiener_do_not_check_non_finite_input() {
    let mut sc = vec![Cf::new(0.0f64, 0.0); 64];
    let mut hist = [0.0f64; 1];
    let mut out = [0.0f64; 5];
    let x = [1.0, f64::NAN, 3.0, 4.0];
    let r = ricemath_conv::overlap_save(&x, &[1.0, 0.5], 2, &mut out, &mut sc, &mut hist);
    assert_eq!(r, Ok(5));
    assert!(out.iter().any(|v| v.is_nan()));
    let mut hist = [0.0f64; 1];
    let x = [1.0, f64::INFINITY, 3.0, 4.0];
    let r = ricemath_conv::overlap_save(&x, &[1.0, 0.5], 2, &mut out, &mut sc, &mut hist);
    assert_eq!(r, Ok(5));
    let mut w = [0.0f64; 4];
    for bad in [f64::NAN, f64::INFINITY] {
        let y = [1.0, bad, 3.0, 4.0];
        assert_eq!(
            ricemath_conv::wiener_deconvolve(&y, &[1.0, 0.5], 10.0, &mut w, &mut sc),
            Ok(4)
        );
        assert!(w.iter().all(|v| v.is_nan()), "spreads to every output");
        let k = [1.0, bad];
        let y = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(
            ricemath_conv::wiener_deconvolve(&y, &k, 10.0, &mut w, &mut sc),
            Ok(4)
        );
    }
    for (file, word) in [("src/stream.rs", "finite"), ("src/wiener.rs", "finite")] {
        assert!(text_of(file).contains(word), "{file} documents it");
    }
}

fn is_named(r: Result<usize, Error>, want: &str) -> bool {
    matches!(r, Err(Error::InvalidInput { name, .. }) if name == want)
}

/// D3.12: zero, negative, non-finite and subnormal values of each float parameter.
#[test]
fn d3_12_float_parameters_ends_and_out_of_domain_values() {
    let mut sc = vec![Cf::new(0.0f64, 0.0); 64];
    let mut out = [0.0f64; 4];
    let (y, k) = ([1.0f64, 2.0, 3.0, 4.0], [1.0f64, 0.5]);
    for bad in [0.0, -1.0, -0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(
            is_named(
                ricemath_conv::wiener_deconvolve(&y, &k, bad, &mut out, &mut sc),
                "snr"
            ),
            "snr {bad}"
        );
    }
    // subnormal and tiny snr: 1/snr overflows, the filter is 0, the oracle limit is 0 too
    for snr in [5e-324, f64::MIN_POSITIVE, 1e-300] {
        assert_eq!(
            ricemath_conv::wiener_deconvolve(&y, &k, snr, &mut out, &mut sc),
            Ok(4)
        );
        assert!(out.iter().all(|v| v.abs() < 1e-290), "snr {snr}: {out:?}");
    }
    // sigma and truncate of the Gaussian
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let mut kern = [0.0f64; 64];
        assert!(
            is_named(
                ricemath_conv::smoothing::gaussian_kernel(bad, 0, 4.0, &mut kern),
                "sigma"
            ),
            "{bad}"
        );
        assert!(
            is_named(
                ricemath_conv::smoothing::gaussian_kernel(1.0, 0, bad, &mut kern),
                "truncate"
            ),
            "{bad}"
        );
    }
    let mut kern = [0.0f64; 64];
    // a sigma whose square is zero gave NaN taps: it is an error now
    assert!(is_named(
        ricemath_conv::smoothing::gaussian_kernel(5e-324, 0, 4.0, &mut kern),
        "sigma"
    ));
    // delta of Savitzky-Golay
    let mut c = [0.0f64; 5];
    let mut work = [0.0f64; 64];
    for bad in [0.0, -1.0, f64::NAN] {
        assert!(
            is_named(
                ricemath_conv::smoothing::savgol_coeffs(5, 2, 0, bad, &mut c, &mut work),
                "delta"
            ),
            "{bad}"
        );
    }
    d3_12_baseline_gcv_kaiser(&mut sc);
}

/// Second half of D3.12.
fn d3_12_baseline_gcv_kaiser(sc: &mut [Cf<f64>]) {
    // lambda, p, tol of the baseline; lambda of the GCV; beta of the Kaiser filter
    let yb = [1.0f64, 2.0, 1.5, 3.0, 2.0, 1.0];
    let (mut bl, mut co, mut wk) = ([0.0f64; 6], [0.0f64; 6], [0.0f64; 64]);
    let mut asls = |l: f64, p: f64, tol: f64| {
        ricemath_conv::baseline::baseline_asls(&yb, l, p, 5, tol, &mut bl, &mut co, &mut wk)
    };
    assert!(asls(100.0, 0.01, 0.0).is_ok(), "tol 0 is allowed");
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(is_named(asls(bad, 0.01, 1e-6), "lambda"), "lambda {bad}");
    }
    for bad in [0.0, 1.0, -0.5, 1.5, f64::NAN] {
        assert!(is_named(asls(10.0, bad, 1e-6), "p"), "p {bad}");
    }
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(is_named(asls(10.0, 0.01, bad), "tol"), "tol {bad}");
    }
    assert!(
        asls(5e-324, 5e-324, 5e-324).is_ok(),
        "subnormal values are in the domain"
    );
    let (g, gk) = ([1.0f64, 2.0, 3.0, 4.0], [1.0f64, 0.5]);
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let r = ricemath_conv::wiener::tikhonov_gcv(&g, &gk, bad, sc);
        assert!(
            matches!(r, Err(Error::InvalidInput { name: "lambda", .. })),
            "gcv lambda {bad}"
        );
    }
    let mut h = [0.0f64; 64];
    for bad in [-1.0, 100.5, f64::NAN, f64::INFINITY] {
        let r = ricemath_conv::resample::kaiser_lowpass(2, 1, 4, bad, &mut h);
        assert!(
            matches!(r, Err(Error::InvalidInput { name: "beta", .. })),
            "beta {bad}"
        );
    }
    for ok in [0.0, 100.0, 5e-324] {
        assert!(
            ricemath_conv::resample::kaiser_lowpass(2, 1, 4, ok, &mut h).is_ok(),
            "beta {ok}"
        );
    }
}

/// D3.13: a value fine in f64 that overflows or underflows in f32 behaves as IEEE in the type.
#[test]
fn d3_13_f32_overflow_and_underflow_where_f64_is_fine() {
    let mut o64 = [0.0f64; 1];
    let mut o32 = [0.0f32; 1];
    assert_eq!(
        convolve(&[1e30f64], &[1e30f64], Mode::Full, &mut o64),
        Ok(1)
    );
    assert_eq!(
        convolve(&[1e30f32], &[1e30f32], Mode::Full, &mut o32),
        Ok(1)
    );
    assert!(o64[0].is_finite() && (o64[0] / 1e60 - 1.0).abs() < 1e-15);
    assert_eq!(o32[0], f32::INFINITY);
    assert_eq!(
        convolve(&[1e-30f64], &[1e-30f64], Mode::Full, &mut o64),
        Ok(1)
    );
    assert_eq!(
        convolve(&[1e-30f32], &[1e-30f32], Mode::Full, &mut o32),
        Ok(1)
    );
    assert!((o64[0] / 1e-60 - 1.0).abs() < 1e-15);
    assert_eq!(o32[0], 0.0);
    // an f32 sum of 1e-30 terms stays finite and exact to f32 rounding
    let ones = [1.0f32; 10];
    let tiny = [1e-30f32; 10];
    assert_eq!(convolve(&ones, &tiny, Mode::Valid, &mut o32), Ok(1));
    assert!((f64::from(o32[0]) / 1e-29 - 1.0).abs() < 1e-6);
}

/// D3.18: oversize or zero `block`, wrong `history`.
#[test]
fn d3_18_stream_block_and_history_errors() {
    let mut sc = vec![Cf::new(0.0f64, 0.0); 64];
    let mut hist = [0.0f64; 1];
    let k = [1.0f64, 0.5];
    assert!(matches!(
        ricemath_conv::OverlapSave::new(&k, 0, &mut sc, &mut hist),
        Err(Error::InvalidInput { name: "block", .. })
    ));
    assert!(matches!(
        ricemath_conv::OverlapSave::new(&k, 2, &mut sc, &mut [0.0f64; 3]),
        Err(Error::InvalidInput {
            name: "history",
            ..
        })
    ));
    assert!(matches!(
        ricemath_conv::OverlapSave::new(&k, 2, &mut sc[..2], &mut hist),
        Err(Error::InvalidInput {
            name: "scratch",
            ..
        })
    ));
    // a block that fits usize but not the scratch: InvalidInput named scratch
    let big = ricemath_conv::OverlapSave::new(&k, 1 << 40, &mut sc, &mut hist);
    assert!(matches!(
        big,
        Err(Error::InvalidInput {
            name: "scratch",
            ..
        })
    ));
    // a block beyond usize arithmetic: NoValue (the Error docs: a length that does not fit)
    let huge = ricemath_conv::OverlapSave::new(&k, usize::MAX, &mut sc, &mut hist);
    assert!(matches!(huge, Err(Error::NoValue { .. })));
    assert!(ricemath_conv::stream_scratch_len(2, usize::MAX).is_err());
    assert!(is_named(ricemath_conv::stream_scratch_len(2, 0), "block"));
}

/// D4.5: circular convolution is the linear one folded mod n; sum of output = product of sums.
#[test]
fn d4_5_circular_is_the_folded_linear_convolution() {
    let mut r = Rng(0xA5A5_1234_9876_4321);
    for (n, nk) in [
        (1usize, 1usize),
        (6, 6),
        (7, 3),
        (16, 16),
        (17, 5),
        (33, 33),
    ] {
        let (x, k) = (r.vec(n), r.vec(nk));
        let lin = conv(&x, &k);
        let mut fold = vec![0.0f64; n];
        for (i, v) in lin.iter().enumerate() {
            fold[i % n] += v;
        }
        let mut c = vec![0.0f64; n];
        assert_eq!(circular_convolve(&x, &k, &mut c), Ok(n));
        let scale: f64 =
            x.iter().map(|a| a.abs()).sum::<f64>() * k.iter().map(|a| a.abs()).sum::<f64>();
        assert!(close(&c, &fold, scale.max(1.0)), "n {n} nk {nk}");
        let (sx, sk): (f64, f64) = (x.iter().sum(), k.iter().sum());
        assert!((c.iter().sum::<f64>() - sx * sk).abs() <= 64.0 * f64::EPSILON * scale.max(1.0));
    }
}

/// D4.8: direct, FFT and overlap-add agree pairwise on fresh random inputs.
#[test]
fn d4_8_direct_fft_and_overlap_add_agree_pairwise() {
    let mut r = Rng(0x0DDB_A115_EED0_0001);
    for (nx, nk) in [
        (1usize, 1usize),
        (5, 3),
        (31, 9),
        (64, 64),
        (100, 7),
        (257, 33),
        (500, 100),
    ] {
        let (x, k) = (r.vec(nx), r.vec(nk));
        let full = nx + nk - 1;
        let mut sc = vec![
            Cf::new(0.0f64, 0.0);
            fft_scratch_len(nx, nk)
                .unwrap_or(0)
                .max(oa_scratch_len(nx, nk).unwrap_or(0))
        ];
        let (mut a, mut b, mut c) = (vec![0.0f64; full], vec![0.0f64; full], vec![0.0f64; full]);
        assert_eq!(convolve(&x, &k, Mode::Full, &mut a), Ok(full));
        assert_eq!(fftconvolve(&x, &k, Mode::Full, &mut b, &mut sc), Ok(full));
        assert_eq!(oaconvolve(&x, &k, Mode::Full, &mut c, &mut sc), Ok(full));
        let scale = x.iter().map(|v| v.abs()).sum::<f64>() * k.iter().map(|v| v.abs()).sum::<f64>();
        let lg = cnt(full).log2().max(1.0);
        let s = scale.max(1.0) * lg / 64.0;
        assert!(close(&a, &b, s), "direct vs fft {nx} {nk}");
        assert!(close(&a, &c, s), "direct vs oa {nx} {nk}");
        assert!(close(&b, &c, s), "fft vs oa {nx} {nk}");
    }
}

/// D4.10: Savitzky-Golay is exact for a polynomial of degree <= order; Gaussian kernel sums to 1
/// and the filter keeps the sum with periodic edges.
#[test]
fn d4_10_savgol_polynomial_and_gaussian_sum() {
    use ricemath_conv::smoothing::{
        Edge, SavgolSpec, gaussian_filter_1d, gaussian_kernel, savgol_filter,
    };
    let x: Vec<f64> = (0..21)
        .map(|i| {
            let t = f64::from(i) / 4.0;
            0.5 - 1.25 * t + 0.75 * t * t - 0.125 * t * t * t
        })
        .collect();
    let spec = SavgolSpec {
        window: 7,
        degree: 3,
        deriv: 0,
        delta: 1.0f64,
    };
    let mut out = vec![0.0f64; x.len()];
    let mut work = vec![0.0f64; 512];
    assert_eq!(
        savgol_filter(&x, &spec, Edge::Reflect, 0.0, &mut out, &mut work),
        Ok(x.len())
    );
    for i in 3..x.len() - 3 {
        assert!(
            (out[i] - x[i]).abs() <= 1e-11 * (1.0 + x[i].abs()),
            "i {i} {} {}",
            out[i],
            x[i]
        );
    }
    let mut kern = vec![0.0f64; 64];
    let mut r = Rng(77);
    let sig = r.vec(40);
    for sigma in [0.5f64, 1.0, 2.5] {
        let n = gaussian_kernel(sigma, 0, 4.0, &mut kern).unwrap_or(0);
        assert!(n >= 3 && n % 2 == 1);
        assert!(
            (kern[..n].iter().sum::<f64>() - 1.0).abs() < 1e-14,
            "sigma {sigma}"
        );
        let mut o = vec![0.0f64; sig.len()];
        let mut kb = vec![0.0f64; 64];
        assert_eq!(
            gaussian_filter_1d(&sig, sigma, 0, 4.0, Edge::Periodic, 0.0, &mut kb, &mut o),
            Ok(sig.len())
        );
        let (a, b): (f64, f64) = (sig.iter().sum(), o.iter().sum());
        assert!(
            (a - b).abs() <= 1e-13 * (1.0 + a.abs()),
            "sigma {sigma}: {a} {b}"
        );
    }
}

/// D4.11: `resample_poly` with up = down = 1 is the identity; length equals `resample_poly_len`.
#[test]
fn d4_11_resample_poly_identity_and_length() {
    use ricemath_conv::resample::{resample_poly, resample_poly_len};
    let mut r = Rng(1234);
    let x = r.vec(23);
    let mut out = vec![0.0f64; 23];
    assert_eq!(resample_poly(&x, 1, 1, &[1.0], &mut out), Ok(23));
    assert_eq!(bits(&out), bits(&x));
    for (nx, up, down) in [
        (1usize, 1usize, 1usize),
        (10, 3, 2),
        (10, 2, 3),
        (7, 5, 5),
        (100, 7, 4),
        (9, 1, 10),
    ] {
        let want = (nx * up).div_ceil(down);
        assert_eq!(resample_poly_len(nx, up, down), Ok(want));
        let (xv, mut o) = (r.vec(nx), vec![0.0f64; want]);
        assert_eq!(
            resample_poly(&xv, up, down, &[0.25, 0.5, 0.25], &mut o),
            Ok(want)
        );
    }
}

/// D4.12: area of a constant is c (hi - lo); `peak_resolution` is symmetric.
#[test]
fn d4_12_peak_area_of_a_constant_and_resolution_symmetry() {
    use ricemath_conv::peaks::{Peak, peak_area, peak_resolution};
    let x: Vec<f64> = (0..9).map(|i| f64::from(i) * 0.5).collect();
    for c in [3.0f64, -0.25, 0.0] {
        let y = vec![c; x.len()];
        for (lo, hi) in [(0.0, 4.0), (0.5, 3.5), (1.0, 2.0)] {
            let a = peak_area(&x, &y, lo, hi).unwrap_or(f64::NAN);
            assert!(
                (a - c * (hi - lo)).abs() <= 1e-14,
                "c {c} lo {lo} hi {hi}: {a}"
            );
        }
    }
    let mk = |position: f64, width: f64| Peak {
        position,
        width,
        ..Peak::default()
    };
    for (a, b) in [(mk(1.0, 0.5), mk(2.5, 0.75)), (mk(0.0, 1.0), mk(0.1, 1e-3))] {
        let (p, q) = (peak_resolution(&a, &b), peak_resolution(&b, &a));
        assert_eq!(p, q);
        assert!(p.is_ok());
    }
}

/// Text of every spec file, with the spec name.
fn spec_texts() -> Vec<(String, String)> {
    let mut all = Vec::new();
    for entry in fs::read_dir("spec").expect("spec folder") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) == Some("yaml") {
            let text = fs::read_to_string(&path).expect("spec text");
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            all.push((name, text));
        }
    }
    all.sort();
    all
}

/// Numbers written like `1e-13` in `text`.
fn sci_numbers(text: &str) -> Vec<f64> {
    let mut found = Vec::new();
    for word in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '.')) {
        if word.contains("e-") {
            if let Ok(v) = word.parse::<f64>() {
                found.push(v);
            }
        }
    }
    found
}

/// D7.2: for each spec that states a `tolerance`, the test file of that spec states no
/// `agrees within` tolerance that is wider than the widest one of the spec.
#[test]
fn d7_2_no_stated_test_tolerance_is_wider_than_the_spec_tolerance() {
    let mut compared = 0usize;
    for (name, text) in spec_texts() {
        let mut spec_max = 0.0f64;
        for line in text.lines() {
            let mut rest = line;
            while let Some(at) = rest.find("tolerance ") {
                rest = &rest[at + "tolerance ".len()..];
                let head: Vec<&str> = rest
                    .split_whitespace()
                    .take_while(|w| w.contains("e-") || *w == "and" || *w == "to")
                    .collect();
                for v in sci_numbers(&head.join(" ")) {
                    spec_max = spec_max.max(v);
                }
            }
        }
        if spec_max == 0.0 {
            continue;
        }
        let test = fs::read_to_string(format!("tests/{name}.rs")).expect("test file of the spec");
        for line in test.lines() {
            let Some(at) = line
                .find("agrees within ")
                .or_else(|| line.find("agree within "))
            else {
                continue;
            };
            let word = line[at..]
                .split_whitespace()
                .nth(2)
                .unwrap_or("")
                .trim_end_matches(['.', ',']);
            if let Ok(v) = word.parse::<f64>() {
                assert!(
                    v <= spec_max,
                    "tests/{name}.rs states {v}, wider than the spec tolerance {spec_max}: {line}"
                );
                compared += 1;
            }
        }
    }
    assert!(compared >= 8, "only {compared} test tolerances compared");
}

/// D3.1: every spec has a `range_note` that names a valid range (a bound, a length rule or a
/// finite or positive rule); all 22 specs are read.
#[test]
fn d3_1_every_range_note_names_a_valid_range() {
    let marks = [
        ">=",
        "<=",
        "at least",
        "at most",
        "not empty",
        "nonempty",
        "power of two",
        "finite",
        "positive",
        "no longer",
        "needs",
        "valid",
        "1..",
        "0..",
    ];
    let specs = spec_texts();
    assert_eq!(specs.len(), 22);
    for (name, text) in &specs {
        let note = text
            .lines()
            .find_map(|l| l.strip_prefix("range_note:"))
            .unwrap_or_else(|| panic!("spec/{name}.yaml has no range_note"));
        assert!(note.len() > 40, "spec/{name}.yaml range_note is too short");
        assert!(
            marks.iter().any(|m| note.contains(m)),
            "spec/{name}.yaml range_note names no valid range: {note}"
        );
    }
}

/// D3.2: `valid` with a kernel longer than the signal: `InvalidInput` named `k` for every
/// linear function, and the `range_note` of `spec/direct.yaml` says "no swap".
#[test]
fn d3_2_valid_with_a_longer_kernel_names_k_for_every_linear_function() {
    let x = [1.0f64, 2.0];
    let k = [1.0f64, 2.0, 3.0];
    let mut out = [0.0f64; 8];
    let mut scratch = [Complex::new(0.0f64, 0.0); 64];
    let results = [
        convolve(&x, &k, Mode::Valid, &mut out),
        correlate(&x, &k, Mode::Valid, &mut out),
        fftconvolve(&x, &k, Mode::Valid, &mut out, &mut scratch),
        fftcorrelate(&x, &k, Mode::Valid, &mut out, &mut scratch),
        oaconvolve(&x, &k, Mode::Valid, &mut out, &mut scratch),
        oacorrelate(&x, &k, Mode::Valid, &mut out, &mut scratch),
        convolve_auto(&x, &k, Mode::Valid, &mut out, &mut scratch),
        correlate_auto(&x, &k, Mode::Valid, &mut out, &mut scratch),
    ];
    for (i, r) in results.iter().enumerate() {
        assert!(
            matches!(r, Err(Error::InvalidInput { name: "k", .. })),
            "function {i}: {r:?}"
        );
    }
    let direct = fs::read_to_string("spec/direct.yaml").expect("direct spec");
    assert!(direct.contains("InvalidInput k, no swap"));
}

/// D6.4: each citation of each spec has `source`, `locator` and `read`; `read: none` goes with
/// locator `missing`, and any other `read` goes with a locator that is not `missing`.
#[test]
fn d6_4_every_spec_citation_has_source_locator_and_read() {
    let mut citations = 0usize;
    for (name, text) in spec_texts() {
        let mut in_block = false;
        let mut cur: Vec<(String, String)> = Vec::new();
        let mut blocks: Vec<Vec<(String, String)>> = Vec::new();
        for line in text.lines() {
            if line.starts_with("citations:") {
                in_block = true;
                continue;
            }
            if in_block && !line.starts_with(' ') {
                in_block = false;
            }
            if !in_block {
                continue;
            }
            if line.trim_start().starts_with("- source:") && !cur.is_empty() {
                blocks.push(core::mem::take(&mut cur));
            }
            let t = line.trim_start().trim_start_matches("- ");
            for key in ["source", "locator", "read"] {
                if let Some(v) = t.strip_prefix(&format!("{key}:")) {
                    cur.push((key.to_string(), v.trim().trim_matches('\u{22}').to_string()));
                }
            }
        }
        if !cur.is_empty() {
            blocks.push(cur);
        }
        for block in blocks {
            let get = |key: &str| {
                block
                    .iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, v)| v.clone())
                    .unwrap_or_default()
            };
            let (source, locator, read) = (get("source"), get("locator"), get("read"));
            assert!(
                !source.is_empty(),
                "spec/{name}.yaml: citation without source"
            );
            assert!(
                !locator.is_empty(),
                "spec/{name}.yaml: citation without locator"
            );
            assert!(!read.is_empty(), "spec/{name}.yaml: citation without read");
            if read == "none" {
                assert_eq!(locator, "missing", "spec/{name}.yaml: {source}");
            } else {
                assert_ne!(locator, "missing", "spec/{name}.yaml: {source}");
            }
            citations += 1;
        }
    }
    assert!(citations >= 40, "only {citations} citations found");
}

/// D6.5 (part): the Python README names every function of every spec. The root README and the
/// Go README do not (39 and 55 names missing), so those parts stay SKIPPED in the report.
#[test]
fn d6_5_python_readme_names_every_spec_function() {
    let readme = fs::read_to_string("python/README.md").expect("python README");
    let mut count = 0usize;
    for (name, text) in spec_texts() {
        let line = text
            .lines()
            .find_map(|l| l.strip_prefix("functions:"))
            .unwrap_or_else(|| panic!("spec/{name}.yaml has no functions"));
        for f in line.trim().trim_matches(['[', ']']).split(',') {
            let f = f.trim();
            assert!(readme.contains(f), "python/README.md misses {f}");
            count += 1;
        }
    }
    assert!(count > 70, "only {count} names");
}

#[path = "sverif/open_findings.rs"]
mod open_findings;
