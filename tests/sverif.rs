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
        .filter(|l| !l.starts_with('#') && !l.starts_with("function") && !l.starts_with("complex_"))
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
    for l in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function") && !l.starts_with("complex_"))
    {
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
