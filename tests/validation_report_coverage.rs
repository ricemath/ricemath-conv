//! Every function that has a section in `docs/pages/functions.md` is in
//! `docs/validation-report.json`, or in `NOT_IN_REPORT` with a reason.

use std::fs;
use std::path::Path;

/// Documented functions that have no entry in the report, each with the reason.
///
/// A function with no reference rows (checked only by a property, or a helper) is not in the
/// report and is not called "checked against reference values" on a page. A name that is in the
/// report too is an error. An "open fault" would be listed here with the numbers.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "convolve_batch",
        "reference rows exist in tests/data/batch.tsv; not in the list of the row that added the entries, so no entry yet",
    ),
    (
        "correlate_batch",
        "reference rows exist in tests/data/batch.tsv; not in the list of the row that added the entries, so no entry yet",
    ),
    (
        "OverlapSave::new",
        "stream object method: its rows are checked through overlap_save and direct_fir, it has no reference rows of its own",
    ),
    (
        "OverlapSave::process",
        "stream object method: its rows are checked through overlap_save and direct_fir, it has no reference rows of its own",
    ),
    (
        "OverlapSave::flush",
        "stream object method: its rows are checked through overlap_save and direct_fir, it has no reference rows of its own",
    ),
    (
        "DirectFir::new",
        "stream object method: its rows are checked through overlap_save and direct_fir, it has no reference rows of its own",
    ),
    (
        "DirectFir::process",
        "stream object method: its rows are checked through overlap_save and direct_fir, it has no reference rows of its own",
    ),
    (
        "DirectFir::flush",
        "stream object method: its rows are checked through overlap_save and direct_fir, it has no reference rows of its own",
    ),
    (
        "tikhonov_lcurve",
        "no reference rows: checked only by a direct definition written in its test file (route P)",
    ),
    (
        "tikhonov_lcurve_u",
        "no reference rows: checked only by a direct definition written in its test file (route P)",
    ),
    (
        "convolve_exact",
        "no reference rows: checked only by a direct definition written in its test file (route P)",
    ),
    (
        "exact_scratch_len",
        "no reference rows: checked only by a direct definition written in its test file (route P)",
    ),
    (
        "circular_convolve_3d",
        "no reference rows: checked only by a direct definition written in its test file (route P)",
    ),
    (
        "convolve_3d",
        "no reference rows: checked only by a direct definition written in its test file (route P)",
    ),
    (
        "convolve_3d_u",
        "no reference rows: checked only by a direct definition written in its test file (route P)",
    ),
    (
        "output_len_3d",
        "no reference rows: checked only by a direct definition written in its test file (route P)",
    ),
    (
        "u3_work_len",
        "no reference rows: checked only by a direct definition written in its test file (route P)",
    ),
    (
        "Complex::new",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Complex::conj",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Complex::scale",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Complex::norm_sqr",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Complex::abs",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Complex::is_finite",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Float::from_f64",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Float::to_f64",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Float::abs",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Float::sqrt",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Float::hypot",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Float::is_finite",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Sample::conj",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Sample::to_complex",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Sample::from_complex",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Sample::scale",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Sample::modulus",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "Sample::is_finite",
        "number type method: checked by properties in the test file, no reference rows",
    ),
    (
        "convolve_u",
        "no reference rows: the uncertainty is checked by a property (sum of squares of a perturbation), not by reference values",
    ),
    (
        "correlate_u",
        "no reference rows: the uncertainty is checked by a property (sum of squares of a perturbation), not by reference values",
    ),
    (
        "fftconvolve_u",
        "no reference rows: the uncertainty is checked by a property (sum of squares of a perturbation), not by reference values",
    ),
    (
        "fftcorrelate_u",
        "no reference rows: the uncertainty is checked by a property (sum of squares of a perturbation), not by reference values",
    ),
    (
        "oaconvolve_u",
        "no reference rows: the uncertainty is checked by a property (sum of squares of a perturbation), not by reference values",
    ),
    (
        "oacorrelate_u",
        "no reference rows: the uncertainty is checked by a property (sum of squares of a perturbation), not by reference values",
    ),
    (
        "circular_convolve_u",
        "no reference rows: the uncertainty is checked by a property (sum of squares of a perturbation), not by reference values",
    ),
    (
        "circular_correlate_u",
        "no reference rows: the uncertainty is checked by a property (sum of squares of a perturbation), not by reference values",
    ),
    (
        "u_work_len",
        "no reference rows: the uncertainty is checked by a property (sum of squares of a perturbation), not by reference values",
    ),
    (
        "wiener_deconvolve_u",
        "no reference rows: the uncertainty is checked by a property (sum of squares of a perturbation), not by reference values",
    ),
    (
        "wiener_deconvolve_nsr_u",
        "no reference rows: the uncertainty is checked by a property (sum of squares of a perturbation), not by reference values",
    ),
    (
        "tikhonov_gcv_u",
        "no reference rows: the uncertainty is checked by a property (sum of squares of a perturbation), not by reference values",
    ),
    (
        "upfirdn_len",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "upfirdn_u",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "resample_poly_len",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "kaiser_filter_len",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "resample_poly_u",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "resample_fourier_u",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "savgol_coeffs_work_len",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "savgol_filter_work_len",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "savgol_filter_u",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "gaussian_kernel_len",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "gaussian_kernel",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "gaussian_filter_1d_u",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "baseline_asls_work_len",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "baseline_blank_u",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "find_peaks_work_len",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "peak_area_u",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "peak_area_baseline_u",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "peak_resolution_u",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
    (
        "peak_snr_u",
        "reference rows exist in its tests/data file; this is a length helper or an uncertainty form of a listed function and has no entry yet",
    ),
];

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// The names of the `###` sections of the function page.
fn documented(page: &str) -> Vec<String> {
    page.lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|l| l.trim().to_string())
        .collect()
}

/// The function names of the report.
fn reported(json: &str) -> Vec<String> {
    json.split("\"name\":\"")
        .skip(1)
        .filter_map(|p| p.split_once('"').map(|(n, _)| n.to_string()))
        .collect()
}

/// The problems of a documented list, a report and a not-in-report list.
fn problems(docs: &[String], report: &[String], skipped: &[(&str, &str)]) -> Vec<String> {
    let mut found = Vec::new();
    for name in docs {
        let listed = skipped.iter().any(|(n, _)| n == name);
        if !listed && !report.contains(name) {
            found.push(format!(
                "{name}: not in the report and not in NOT_IN_REPORT"
            ));
        }
    }
    for (name, reason) in skipped {
        if report.iter().any(|n| n == name) {
            found.push(format!("{name}: in the report and in NOT_IN_REPORT"));
        }
        if !docs.iter().any(|n| n == name) {
            found.push(format!("{name}: in NOT_IN_REPORT but has no section"));
        }
        if reason.trim().is_empty() {
            found.push(format!("{name}: no reason"));
        }
    }
    found
}

// Given the page and the report of the repository, when they are compared, then each documented
// function is in the report or in NOT_IN_REPORT, and no name is in both.
#[test]
fn each_documented_function_is_in_the_report_or_in_the_list() {
    let docs = documented(&read("docs/pages/functions.md"));
    let report = reported(&read("docs/validation-report.json"));
    assert!(docs.len() > 100 && report.len() > 40);
    let found = problems(&docs, &report, NOT_IN_REPORT);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

// Given a function with a section and no entry, when it is not in the list, then the check fails;
// given a name in both places, then the check fails too.
#[test]
fn a_missing_function_and_a_name_in_both_places_fail() {
    let docs = vec!["alpha".to_string(), "beta".to_string()];
    let report = vec!["alpha".to_string()];
    assert_eq!(problems(&docs, &report, &[]).len(), 1);
    assert_eq!(
        problems(&docs, &report, &[("beta", "property only")]).len(),
        0
    );
    let both = problems(&docs, &report, &[("alpha", "x"), ("beta", "y")]);
    assert_eq!(both.len(), 1);
    assert!(both.iter().all(|p| p.contains("alpha")));
    assert_eq!(problems(&docs, &report, &[("beta", " ")]).len(), 1);
}

// Given the sections of the report, when two entries have the same name and type, then the
// report is wrong; each entry has rows.
#[test]
fn report_entries_are_unique_and_have_rows() {
    let json = read("docs/validation-report.json");
    let lines: Vec<&str> = json.lines().filter(|l| l.starts_with("  {")).collect();
    let mut keys: Vec<&str> = lines
        .iter()
        .map(|l| l.split_once(",\"rows\":").unwrap().0)
        .collect();
    let total = keys.len();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), total);
    assert!(lines.iter().all(|l| !l.contains("\"rows\":0,")));
}

// Given the user pages, when they speak of the report, then no page gives a count of rows or of
// comparisons (a number with a thousands comma) that the report could contradict.
#[test]
fn pages_give_no_count_of_report_rows() {
    for path in ["README.md", "python/README.md"] {
        let text = read(path);
        let lines: Vec<&str> = text.lines().collect();
        let at = lines
            .iter()
            .position(|l| l.contains("docs/validation-report.json"))
            .unwrap();
        for line in lines.iter().skip(at).take(8) {
            let bytes = line.as_bytes();
            let grouped = bytes.windows(5).any(|w| {
                w.first().is_some_and(u8::is_ascii_digit)
                    && w.get(1) == Some(&b',')
                    && w.iter().skip(2).all(u8::is_ascii_digit)
            });
            assert!(!grouped, "{path}: a count of rows: {line}");
        }
    }
}
