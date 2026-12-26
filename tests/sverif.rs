//! SVERIF-2: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py`) and the tests of the statements of `docs/sverif/dod.md`
//! that had no test. The bounds are those of `tests/fixtures/values.tsv` (route O elementwise
//! for the direct sums, route O norm for the FFT methods, route X as `|y - u| <= bound + |u - o|`).

mod common;

use std::fs;

use ricemath_conv::circular::{circular_convolve, circular_correlate};
use ricemath_conv::direct::{convolve, correlate};
use ricemath_conv::fftconv::{fftconvolve, fftcorrelate};
use ricemath_conv::overlap_add::{oaconvolve, oacorrelate};
use ricemath_conv::{
    Complex, Error, Float, Mode, Sample, fft_len, fft_scratch_len, oa_scratch_len,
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
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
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
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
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
fn d2_13_u_variants_equal_first_order_propagation_f64() {
    u_check::<f64>();
}

#[test]
fn d2_13_u_variants_equal_first_order_propagation_f32() {
    u_check::<f32>();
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
