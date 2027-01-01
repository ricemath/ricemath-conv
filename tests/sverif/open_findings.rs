//! Regression evidence for the remaining independent-verification findings.
use super::*;

// Given the remaining families, when the fresh oracle is read, then none can pass vacuously.
#[test]
fn remaining_fresh_families_are_present() {
    for name in [
        "baseline_two_ranges",
        "baseline_polynomial",
        "baseline_asls",
        "resample_fourier_u",
        "resample_poly_kaiser",
        "gaussian_filter_2d",
        "gaussian_filter_3d",
        "circular_convolve_3d",
        "correlate_batch",
        "correlate_axis",
        "wiener_deconvolve_u",
        "wiener_deconvolve_nsr_u",
        "tikhonov_gcv_u",
        "peak_area_baseline_u",
        "peak_resolution_u",
        "peak_snr_u",
    ] {
        assert!(families(name).len() >= 3, "missing fresh rows for {name}");
    }
}

fn dim(v: f64) -> usize {
    format!("{v:.0}").parse().unwrap()
}

fn converted<T: Float>(v: &[f64]) -> Vec<T> {
    v.iter().map(|&v| T::from_f64(v)).collect()
}

fn assert_values<T: Float>(got: &[T], expected: &[String], bound: f64, what: &str) {
    assert_eq!(got.len(), expected.len(), "{what}");
    for (g, e) in got.iter().zip(expected) {
        near(*g, e, bound, what);
    }
}

fn baseline<T: Float>() {
    use ricemath_conv::baseline::{
        baseline_asls, baseline_asls_work_len, baseline_polynomial, baseline_two_ranges,
    };
    for name in [
        "baseline_polynomial",
        "baseline_two_ranges",
        "baseline_asls",
    ] {
        let rows = families(name);
        assert!(rows.len() >= 3);
        for f in rows {
            let (x, y) = (conv_vec::<T>(&f.x), conv_vec::<T>(&f.k));
            let (mut b, mut c) = (vec![T::ZERO; x.len()], vec![T::ZERO; x.len()]);
            match name {
                "baseline_polynomial" => {
                    baseline_polynomial(&x, &y, dim(f.sx[0]), dim(f.sx[1]), &mut b, &mut c)
                        .unwrap();
                }
                "baseline_two_ranges" => {
                    let p = converted::<T>(&f.sx);
                    baseline_two_ranges(&x, &y, [p[0], p[1]], [p[2], p[3]], &mut b, &mut c)
                        .unwrap();
                }
                _ => {
                    let mut work = vec![0.0; baseline_asls_work_len(y.len()).unwrap()];
                    baseline_asls(
                        &y,
                        T::from_f64(f.sx[0]),
                        T::from_f64(f.sx[1]),
                        200,
                        T::from_f64(1e-10),
                        &mut b,
                        &mut c,
                        &mut work,
                    )
                    .unwrap();
                }
            }
            // spec/baseline.yaml: 1e-12 line, 1e-8 polynomial/ASLS; f32 follows within 1e-3.
            let bound = if T::EPSILON.to_f64() > 1e-10 {
                1e-3
            } else if name == "baseline_two_ranges" {
                1e-12
            } else {
                1e-8
            };
            assert_values(&b, &f.o, bound, name);
            for ((actual, y), b) in c.iter().zip(&y).zip(&b) {
                assert_eq!(actual.to_f64().to_bits(), (*y - *b).to_f64().to_bits());
            }
        }
    }
}

fn resampling<T: Float>() {
    use ricemath_conv::resample::{kaiser_filter_len, resample_fourier_u, resample_poly_kaiser};
    for name in ["resample_fourier_u", "resample_poly_kaiser"] {
        for f in families(name) {
            let x = conv_vec::<T>(&f.x);
            let (mut out, mut std) = (vec![T::ZERO; f.o.len()], vec![T::ZERO; f.o.len()]);
            let n = if name == "resample_fourier_u" {
                resample_fourier_u(&x, &converted::<T>(&f.sx), &mut out, &mut std).unwrap()
            } else {
                let mut filter = vec![T::ZERO; kaiser_filter_len(3, 2, 3).unwrap()];
                resample_poly_kaiser(&x, 3, 2, 3, T::from_f64(5.0), &mut out, &mut filter).unwrap()
            };
            assert_eq!(n, out.len());
            // spec/resample.yaml uses 1e-13 times sum|x| (times sum|h| for Kaiser).
            // The Kaiser sum|h| exceeds one here, so sum|x| alone is stricter.
            let unit = if T::EPSILON.to_f64() > 1e-10 {
                32.0 * T::EPSILON.to_f64()
            } else {
                1e-13
            };
            let bound = unit * x.iter().map(|v| v.to_f64().abs()).sum::<f64>().max(1.0);
            assert_values(&out, &f.o, bound, name);
            for (s, expected) in std.iter().zip(&f.os) {
                assert!((s.to_f64() - expected).abs() <= bound, "{name}: std");
            }
        }
    }
}

fn spatial<T: Float + Sample<Real = T>>() {
    use ricemath_conv::smoothing::{Edge, GaussianSpec, gaussian_filter_2d, gaussian_filter_3d};
    for name in [
        "gaussian_filter_2d",
        "gaussian_filter_3d",
        "circular_convolve_3d",
    ] {
        for f in families(name) {
            let (x, k) = (conv_vec::<T>(&f.x), conv_vec::<T>(&f.k));
            let mut out = vec![<T as Float>::ZERO; f.o.len()];
            let shape: Vec<usize> = f.sx.iter().map(|v| dim(*v)).collect();
            let mut kernel = vec![<T as Float>::ZERO; 5];
            let mut work = vec![<T as Float>::ZERO; x.len() * 2];
            let (a, b, z) = (T::from_f64(1.0), T::from_f64(2.0), <T as Float>::ZERO);
            let n = match name {
                "gaussian_filter_2d" => gaussian_filter_2d(
                    &x,
                    [shape[0], shape[1]],
                    &GaussianSpec {
                        sigma: [a; 2],
                        order: [0; 2],
                        truncate: b,
                    },
                    Edge::Periodic,
                    z,
                    &mut kernel,
                    &mut work,
                    &mut out,
                ),
                "gaussian_filter_3d" => gaussian_filter_3d(
                    &x,
                    [shape[0], shape[1], shape[2]],
                    &GaussianSpec {
                        sigma: [a; 3],
                        order: [0; 3],
                        truncate: b,
                    },
                    Edge::Periodic,
                    z,
                    &mut kernel,
                    &mut work,
                    &mut out,
                ),
                _ => ricemath_conv::volume::circular_convolve_3d(
                    &x,
                    [shape[0], shape[1], shape[2]],
                    &k,
                    [2; 3],
                    &mut out,
                ),
            }
            .unwrap();
            assert_eq!(n, out.len());
            // Gaussian spec absolute f64 bound; f32 rounds each separable pass.
            let bound = if name == "circular_convolve_3d" {
                // Eight products of multiples of 1/16: each product and sum fits f32 exactly.
                0.0
            } else if T::EPSILON.to_f64() > 1e-10 {
                32.0 * T::EPSILON.to_f64()
            } else {
                1e-13
            };
            assert_values(&out, &f.o, bound, name);
        }
    }
}

fn correlations<T: Float + Sample<Real = T>>() {
    use ricemath_conv::auto::{correlate_axis, correlate_batch};
    for name in ["correlate_batch", "correlate_axis"] {
        for f in families(name) {
            let (x, k) = (conv_vec::<T>(&f.x), conv_vec::<T>(&f.k));
            let z = <T as Float>::ZERO;
            let mut out = vec![z; f.o.len()];
            let mut scratch = vec![Complex::new(z, z); fft_scratch_len(x.len(), k.len()).unwrap()];
            let dims: Vec<usize> = f.sx.iter().map(|v| dim(*v)).collect();
            let n = if name == "correlate_batch" {
                correlate_batch(&x, &dims, &k, Mode::Full, &mut out, &mut scratch)
            } else {
                let mut lane = vec![z; x.len() + out.len()];
                correlate_axis(
                    &x,
                    [dims[0], dims[1]],
                    dims[2],
                    &k,
                    Mode::Full,
                    &mut out,
                    &mut scratch,
                    &mut lane,
                )
            }
            .unwrap();
            assert_eq!(n, out.len());
            // At most three dyadic products: these small exact sums have zero rounding error.
            assert_values(&out, &f.o, 0.0, name);
        }
    }
}

fn deconvolution<T: Float + Sample<Real = T>>() {
    use ricemath_conv::uncertainty::{
        tikhonov_gcv_u, wiener_deconvolve_nsr_u, wiener_deconvolve_u,
    };
    for name in [
        "wiener_deconvolve_u",
        "wiener_deconvolve_nsr_u",
        "tikhonov_gcv_u",
    ] {
        for f in families(name) {
            let (x, k) = (conv_vec::<T>(&f.x), conv_vec::<T>(&f.k));
            let (sd, p) = (converted::<T>(&f.sx), converted::<T>(&f.sk));
            let z = <T as Float>::ZERO;
            let mut work = vec![z; 2 * x.len()];
            let mut scratch =
                vec![Complex::new(z, z); ricemath_conv::wiener_scratch_len(x.len()).unwrap()];
            let (out, std) = if name == "tikhonov_gcv_u" {
                let (v, s) = tikhonov_gcv_u(&x, &k, p[0], &sd, &mut work, &mut scratch).unwrap();
                (vec![v], vec![s])
            } else {
                let (mut out, mut std) = (vec![z; x.len()], vec![z; x.len()]);
                let n = if name == "wiener_deconvolve_u" {
                    wiener_deconvolve_u(
                        &x,
                        &k,
                        p[0],
                        &sd,
                        &mut out,
                        &mut std,
                        &mut work,
                        &mut scratch,
                    )
                } else {
                    wiener_deconvolve_nsr_u(
                        &x,
                        &k,
                        &p,
                        &sd,
                        &mut out,
                        &mut std,
                        &mut work,
                        &mut scratch,
                    )
                }
                .unwrap();
                assert_eq!(n, out.len());
                (out, std)
            };
            // Stronger than the base Wiener norm bound for these well-conditioned short filters:
            // 32 eps times max(1, ||y||_1), allowing the two FFT passes for uncertainty.
            let bound = 32.0
                * T::EPSILON.to_f64()
                * x.iter().map(|v| v.to_f64().abs()).sum::<f64>().max(1.0);
            assert_values(&out, &f.o, bound, name);
            for (g, e) in std.iter().zip(&f.os) {
                assert!(
                    (g.to_f64() - e).abs() <= bound,
                    "{name}: {} vs {e}",
                    g.to_f64()
                );
            }
        }
    }
}

fn peaks<T: Float>() {
    use ricemath_conv::peaks::{Peak, peak_area_baseline_u, peak_resolution_u, peak_snr_u};
    for name in ["peak_area_baseline_u", "peak_resolution_u", "peak_snr_u"] {
        for f in families(name) {
            let (x, k) = (conv_vec::<T>(&f.x), conv_vec::<T>(&f.k));
            let (sx, sk) = (converted::<T>(&f.sx), converted::<T>(&f.sk));
            let (v, s) = match name {
                "peak_area_baseline_u" => peak_area_baseline_u(&x, &k, &sx, x[0], x[x.len() - 1]),
                "peak_resolution_u" => {
                    let a = Peak {
                        position: x[0],
                        width: k[0],
                        ..Peak::default()
                    };
                    let b = Peak {
                        position: x[1],
                        width: k[1],
                        ..Peak::default()
                    };
                    peak_resolution_u(&a, &b, [sx[0], sx[1]], [sk[0], sk[1]])
                }
                _ => peak_snr_u(
                    &Peak {
                        prominence: x[0],
                        ..Peak::default()
                    },
                    k[0],
                    sx[0],
                    sk[0],
                ),
            }
            .unwrap();
            // spec/peaks.yaml: 1e-12; f32 arithmetic incurs relative rounding in derivatives.
            let bound = if T::EPSILON.to_f64() > 1e-10 {
                16.0 * T::EPSILON.to_f64() * (max_abs(&f.o) + 1.0)
            } else {
                1e-12
            };
            assert_values(&[v], &f.o, bound, name);
            assert!((s.to_f64() - f.os[0]).abs() <= bound, "{name}: std");
        }
    }
}

// Given fresh independent definitions, when f64 families run, then values and propagated std agree.
#[test]
fn remaining_fresh_points_f64() {
    baseline::<f64>();
    resampling::<f64>();
    spatial::<f64>();
    correlations::<f64>();
    deconvolution::<f64>();
    peaks::<f64>();
}

// Given the same exactly representable inputs, when f32 families run, then their rounding is bounded.
#[test]
fn remaining_fresh_points_f32() {
    baseline::<f32>();
    resampling::<f32>();
    spatial::<f32>();
    correlations::<f32>();
    deconvolution::<f32>();
    peaks::<f32>();
}

fn independent_family_evidence(spec: &str, family: &str) -> bool {
    let fixture = spec
        .lines()
        .find_map(|l| l.strip_prefix("fixture:"))
        .and_then(|s| s.split_whitespace().next())
        .unwrap_or("none");
    let tests: Vec<_> = spec
        .lines()
        .filter_map(|l| l.trim().strip_prefix("test: "))
        .collect();
    if tests.is_empty() {
        return false;
    }
    tests.iter().any(|test| {
        let source = text_of(test);
        if !source.contains("#[test]") {
            return false;
        }
        if fixture == "none" {
            // These independent definitions were read: integer scatter, dense DFT curvature,
            // and explicit 3D coordinate sums. Other fixture-free families require an audit.
            return match family {
                "exact" => source.contains("fn definition(") && source.contains("i128::from"),
                "lcurve" => source.contains("fn power(") && source.contains("fn reference_corner("),
                "volume" => {
                    source.contains("fn definition(")
                        && source.contains("circular_matches_the_definition")
                }
                _ => false,
            };
        }
        let file = std::path::Path::new(fixture)
            .file_name()
            .unwrap()
            .to_str()
            .unwrap();
        let fixture_path = path("tests/fixtures").join(fixture);
        let values = fs::read_to_string(fixture_path).unwrap();
        let has_data = values
            .lines()
            .any(|l| !l.starts_with('#') && !l.starts_with("function"));
        // common::replay reads the shared fixtures; other modules embed their own generated data.
        has_data && (source.contains(&format!("/{file}")) || source.contains("common::replay"))
    })
}

// Given every spec family, when its named tests are audited, then it has an independent value route.
#[test]
fn every_family_has_an_independent_value_test() {
    let all = spec_texts();
    assert_eq!(all.len(), 22);
    for (family, text) in all {
        assert!(
            independent_family_evidence(&text, &family),
            "{family}: no independent evidence"
        );
    }
}

// Given a source with no independent data route, when the audit runs, then a crate-only check is rejected.
#[test]
fn family_audit_rejects_missing_and_unreviewed_routes() {
    assert!(!independent_family_evidence("fixture: none\n", "missing"));
    assert!(!independent_family_evidence(
        "fixture: none\n  test: tests/auto.rs\n",
        "unknown"
    ));
}

// Given a corrupt expected value, when the fresh comparison runs, then the mismatch is rejected.
#[test]
#[should_panic(expected = "corrupt oracle")]
fn fresh_comparison_rejects_corrupt_reference() {
    assert_values(&[0.0_f64], &["1.0".to_string()], 0.0, "corrupt oracle");
}

// Given unproved statements, when the follow-ups are read, then each has a disposition.
#[test]
fn every_skipped_statement_has_a_repair_disposition() {
    let report = text_of("docs/sverif/report.md");
    let followups = text_of("docs/sverif/followups.md");
    let mut count = 0;
    for line in report
        .lines()
        .filter(|l| l.contains(" | SKIPPED | ") || l.contains(" | no | "))
    {
        let id = line.split('|').nth(1).unwrap().trim();
        assert!(followups.contains(id), "missing follow-up: {id}");
        count += 1;
    }
    assert!(count > 0, "the remaining limits must not disappear");
}

// Given graded open findings, when the last line is read, then it uses the lowest grade.
#[test]
fn final_grade_is_the_lowest_open_finding() {
    let report = text_of("docs/sverif/report.md");
    let mut lowest = "A";
    let mut count = 0;
    for line in report.lines().filter(|l| l.starts_with("| F")) {
        let fields: Vec<_> = line.split('|').map(str::trim).collect();
        assert!(fields.len() >= 6, "finding needs grade and state: {line}");
        if fields[3] == "open" || fields[3] == "limit" {
            let grade = fields[2];
            assert!(["A", "B", "C", "D", "F"].contains(&grade));
            lowest = lowest.max(grade);
            count += 1;
        }
    }
    assert!(count > 0, "expected an explicit open-finding register");
    let last = report.lines().last().unwrap();
    let fields: Vec<_> = last.split_whitespace().collect();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0], "SVERIF:");
    assert_eq!(fields[1], lowest);
    assert_eq!(fields[2], "2027-01-01");
    assert_eq!(fields[3], "9533914502e9c044a44db42175f76209e4a4a0cb");
}

// Given spec functions, when Go spellings are mapped, then all 79 have public declarations.
#[test]
fn go_exports_cover_every_spec_function() {
    let mut source = String::new();
    for entry in fs::read_dir(path("go")).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        let name = name.to_str().unwrap();
        if entry
            .path()
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("go"))
            && !name.ends_with("_test.go")
        {
            source.push_str(&fs::read_to_string(entry.path()).unwrap());
        }
    }
    let mut count = 0;
    for entry in fs::read_dir(path("spec")).unwrap() {
        let entry = entry.unwrap();
        let spec = fs::read_to_string(entry.path()).unwrap();
        let names = spec
            .lines()
            .find_map(|l| l.strip_prefix("functions:"))
            .unwrap();
        for name in names
            .trim()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split(',')
        {
            let name = name.trim();
            let mut go = String::new();
            if name == "direct_fir" || name == "overlap_save" {
                go.push_str("Compute");
            }
            for word in name.split('_') {
                let mut chars = word.chars();
                go.extend(chars.next().unwrap().to_uppercase());
                go.push_str(chars.as_str());
            }
            assert!(
                source.lines().any(|l| l.starts_with(&format!("func {go}["))
                    || l.starts_with(&format!("func {go}("))),
                "missing Go mapping: {name} -> {go}"
            );
            count += 1;
        }
    }
    assert_eq!(count, 79);
    assert!(source.contains("type DirectFir["));
    assert!(source.contains("func NewDirectFir["));
}
