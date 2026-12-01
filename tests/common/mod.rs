//! The fixture reader, the decoders and the replay helper, shared by every test file
//! (`mod common;`).
//!
//! [`replay`] runs one function over all its rows: the rows of `tests/fixtures/values.tsv`
//! (f64) or `values_f32.tsv` (f32) for a float function, and the rows of
//! `tests/fixtures/exact.tsv` for an exact function (call it with `T = f64`). The rules of the
//! routes O, X and P are written in the header of each fixture file and in the doc of
//! [`replay`]. The helper collects every failed check and panics at the end with the text
//! `failed rows` and the list. `tests/replay_guard.rs` proves that the helper rejects wrong
//! results.
//!
//! A function under test is given as a type that implements [`Run`]: `run` for a float row
//! (it gets the decoded [`Case`] of the sample type `S`: `T` for a real row, `Complex<T>` for
//! a complex row, and returns the outputs), `exact` for an exact row (it gets the argument
//! fields and returns the text of the result). Example:
//!
//! ```text
//! struct Conv;
//! impl common::Run for Conv {
//!     fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
//!         let mut out = vec![S::ZERO; c.out];
//!         convolve(&c.x, &c.k, c.mode, &mut out).map(|n| { out.truncate(n); out })
//!     }
//! }
//! let r = common::replay::<f64, _>("convolve", &Conv);
//! ```
//!
//! Every item here is reachable from [`replay`] (it checks the decoders on a fixed probe), so
//! a test file that calls it uses them all (no dead code in any test crate).

use std::fs;
use std::path::PathBuf;

use ricemath_conv::{Complex, Error, Float, Method, Mode, Sample};

/// One data row of a float fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    /// The function name.
    pub(crate) function: String,
    /// The case name (for messages).
    pub(crate) case: String,
    /// `r` (real samples) or `c` (complex samples, re and im interleaved).
    pub(crate) kind: String,
    /// The mode text (`full`, `same`, `valid`) or `-`.
    pub(crate) mode: String,
    /// The block size, the snr, or `-`.
    pub(crate) param: String,
    /// The signal (or the observed `y`) as `f64` values (exact values of the type).
    pub(crate) x: Vec<f64>,
    /// The kernel.
    pub(crate) k: Vec<f64>,
    /// The length of the output slice that the test passes.
    pub(crate) out: usize,
    /// `None`, or the expected error `InvalidInput:<name>`.
    pub(crate) error: Option<String>,
    /// Route O: the expected outputs (rounded to f64; nan and inf where not finite).
    pub(crate) o: Vec<f64>,
    /// `elem` or `norm`.
    pub(crate) tol: String,
    /// The tolerance factor `K`.
    pub(crate) factor: f64,
    /// The scales: one per output (`elem`) or one value (`norm`).
    pub(crate) scale: Vec<f64>,
    /// Route X, where the row has one.
    pub(crate) xr: Option<Vec<f64>>,
}

/// The decoded inputs of a float row in the sample type `S`.
#[derive(Clone, Debug)]
pub(crate) struct Case<S: Sample> {
    /// The signal (or the observed `y` of Wiener deconvolution).
    pub(crate) x: Vec<S>,
    /// The kernel.
    pub(crate) k: Vec<S>,
    /// The mode (`Full` when the row has none).
    pub(crate) mode: Mode,
    /// The length of the output slice to pass.
    pub(crate) out: usize,
    /// The parameter text of the row.
    pub(crate) param: String,
}

impl<S: Sample> Case<S> {
    /// The block size of an `overlap_save` row.
    pub(crate) fn block(&self) -> usize {
        usize_of(&self.param)
    }

    /// The snr of a `wiener_deconvolve` row, in the type.
    pub(crate) fn snr(&self) -> S::Real {
        S::Real::from_f64(num(&self.param))
    }
}

/// A function under test. Implement `run` for a float function, `exact` for an exact one.
pub(crate) trait Run {
    /// The outputs of a float row (the slice `out[..n]` that the function wrote).
    fn run<S: Sample>(&self, c: &Case<S>) -> Result<Vec<S>, Error> {
        panic!("no float function: {} samples", c.x.len())
    }
    /// The text of the result of an exact row, from its argument fields.
    fn exact(&self, args: &[&str]) -> Result<String, Error> {
        panic!("no exact function: {args:?}")
    }
}

fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

fn list(field: &str) -> Vec<f64> {
    if field == "empty" {
        Vec::new()
    } else {
        field.split(',').map(num).collect()
    }
}

/// A `usize` field.
pub(crate) fn usize_of(field: &str) -> usize {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad usize {field:?}: {e}"))
}

/// The mode of a mode text (`full`, `same`, `valid`).
pub(crate) fn mode_of(field: &str) -> Mode {
    match field {
        "full" | "-" => Mode::Full,
        "same" => Mode::Same,
        "valid" => Mode::Valid,
        other => panic!("bad mode {other:?}"),
    }
}

/// The method of a method text (`direct`, `fft`, `overlap_add`).
pub(crate) fn method_of(field: &str) -> Method {
    match field {
        "direct" => Method::Direct,
        "fft" => Method::Fft,
        "overlap_add" => Method::OverlapAdd,
        other => panic!("bad method {other:?}"),
    }
}

/// The text of a method, as in the fixtures.
pub(crate) fn method_name(m: Method) -> &'static str {
    match m {
        Method::Direct => "direct",
        Method::Fft => "fft",
        Method::OverlapAdd => "overlap_add",
    }
}

/// The name of the fixture file of the float type `T`.
pub(crate) fn file_of<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    }
}

fn read(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn float_row(name: &str, l: &str) -> Row {
    let f: Vec<&str> = l.split('\t').collect();
    assert_eq!(f.len(), 13, "{name}: bad row {l:?}");
    let (tol, factor) = f[10].split_once(':').unwrap_or(("-", "0"));
    Row {
        function: f[0].to_string(),
        case: f[1].to_string(),
        kind: f[2].to_string(),
        mode: f[3].to_string(),
        param: f[4].to_string(),
        x: list(f[5]),
        k: list(f[6]),
        out: usize_of(f[7]),
        error: (f[8] != "-").then(|| f[8].to_string()),
        o: if f[9] == "-" { Vec::new() } else { list(f[9]) },
        tol: tol.to_string(),
        factor: num(factor),
        scale: if f[11] == "-" {
            Vec::new()
        } else {
            list(f[11])
        },
        xr: (f[12] != "-").then(|| list(f[12])),
    }
}

/// Reads every data row of the float fixture file of the type `T` (the `#` lines are the
/// header).
pub(crate) fn rows<T: Float>() -> Vec<Row> {
    let name = file_of::<T>();
    let text = read(name);
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\tcase\tkind\tmode\tparam\tx\tk\tout\terror\to\ttol\tscale\txr";
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    lines.map(|l| float_row(name, l)).collect()
}

/// One data row of `exact.tsv`: `(function, args, error, value, x)`.
pub(crate) type ExactRow = (String, String, Option<String>, String, Option<String>);

/// Reads every data row of `exact.tsv`.
pub(crate) fn exact_rows() -> Vec<ExactRow> {
    let text = read("exact.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\targs\terror\tvalue\tx"),
        "exact.tsv: column line"
    );
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 5, "exact.tsv: bad row {l:?}");
            (
                f[0].to_string(),
                f[1].to_string(),
                (f[2] != "-").then(|| f[2].to_string()),
                f[3].to_string(),
                (f[4] != "-").then(|| f[4].to_string()),
            )
        })
        .collect()
}

/// The samples of a list of values: real (one value each) or complex (re, im pairs).
fn samples<S: Sample>(v: &[f64], complex: bool) -> Vec<S> {
    let r = |a: f64| S::Real::from_f64(a);
    if complex {
        v.chunks_exact(2)
            .map(|p| S::from_complex(Complex::new(r(p[0]), r(p[1]))))
            .collect()
    } else {
        v.iter()
            .map(|&a| S::from_complex(Complex::new(r(a), r(0.0))))
            .collect()
    }
}

/// The values of a list as complex `f64` pairs.
fn pairs(v: &[f64], complex: bool) -> Vec<(f64, f64)> {
    if complex {
        v.chunks_exact(2).map(|p| (p[0], p[1])).collect()
    } else {
        v.iter().map(|&a| (a, 0.0)).collect()
    }
}

fn case_of<S: Sample>(r: &Row) -> Case<S> {
    let complex = r.kind == "c";
    Case {
        x: samples(&r.x, complex),
        k: samples(&r.k, complex),
        mode: mode_of(&r.mode),
        out: r.out,
        param: r.param.clone(),
    }
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error.
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest route O error of a float function in units of `eps scale + tiny` (the bound
    /// is `K` of the row); 0 for an exact function.
    pub(crate) worst: f64,
}

impl Report {
    /// `(rows, error_rows, x_rows)`: the counts that a test compares with the fixture.
    pub(crate) fn counts(&self) -> (usize, usize, usize) {
        (self.rows, self.error_rows, self.x_rows)
    }
}

/// `err <= bound`, false for NaN: the form of every bound check of the helper.
fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// The 2-norm of a list of differences, without overflow of the squares.
fn norm(d: &[(f64, f64)]) -> f64 {
    let m = d
        .iter()
        .fold(0.0_f64, |m, (a, b)| m.max(a.abs()).max(b.abs()));
    if m <= 0.0 || !m.is_finite() {
        return m;
    }
    m * d
        .iter()
        .map(|(a, b)| (a / m) * (a / m) + (b / m) * (b / m))
        .sum::<f64>()
        .sqrt()
}

/// True when the output `y` has the IEEE class of the non-finite expected value `o`.
fn same_class(y: (f64, f64), o: (f64, f64), complex: bool) -> bool {
    if complex {
        !(y.0.is_finite() && y.1.is_finite())
    } else if o.0.is_nan() {
        y.0.is_nan()
    } else {
        y.0.to_bits() == o.0.to_bits()
    }
}

fn diff(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (a.0 - b.0, a.1 - b.1)
}

/// The checks of one float value row; failures go to `failures`.
fn float_checks<T: Float>(
    r: &Row,
    y: &[(f64, f64)],
    report: &mut Report,
    failures: &mut Vec<String>,
    at: &str,
) {
    let complex = r.kind == "c";
    let o = pairs(&r.o, complex);
    if y.len() != o.len() {
        failures.push(format!("{at}: {} outputs, expected {}", y.len(), o.len()));
        return;
    }
    let unit = |s: f64| T::EPSILON.to_f64() * s + T::MIN_POSITIVE.to_f64();
    let fin = |v: (f64, f64)| v.0.is_finite() && v.1.is_finite();
    for (i, (&yi, &oi)) in y.iter().zip(o.iter()).enumerate() {
        if !fin(oi) && !same_class(yi, oi, complex) {
            failures.push(format!(
                "{at}: output {i}: got {yi:?}, expected class {oi:?}"
            ));
        }
    }
    let xr = r.xr.as_ref().map(|v| pairs(v, complex));
    if xr.is_some() {
        report.x_rows += 1;
    }
    if r.tol == "elem" {
        for (i, (&yi, &oi)) in y
            .iter()
            .zip(o.iter())
            .enumerate()
            .filter(|(_, (_, o))| fin(**o))
        {
            let bound = r.factor * unit(r.scale[i]);
            let e = norm(&[diff(yi, oi)]);
            report.worst = report.worst.max(e / unit(r.scale[i]));
            if !within(e, bound) {
                failures.push(format!(
                    "{at}: route O: output {i}: got {yi:?}, oracle {oi:?}, error {e:e}, bound {bound:e}"
                ));
            }
            if let Some(xv) = &xr {
                let lim = bound + norm(&[diff(xv[i], oi)]);
                if !within(norm(&[diff(yi, xv[i])]), lim) {
                    failures.push(format!(
                        "{at}: route X: output {i}: got {yi:?}, x {:?}",
                        xv[i]
                    ));
                }
            }
        }
    } else {
        let keep: Vec<usize> = (0..o.len()).filter(|&i| fin(o[i])).collect();
        let d: Vec<(f64, f64)> = keep.iter().map(|&i| diff(y[i], o[i])).collect();
        let bound = r.factor * unit(r.scale[0]);
        let e = norm(&d);
        report.worst = report.worst.max(e / unit(r.scale[0]));
        if !within(e, bound) {
            failures.push(format!("{at}: route O: norm error {e:e}, bound {bound:e}"));
        }
        if let Some(xv) = &xr {
            let dx: Vec<(f64, f64)> = keep.iter().map(|&i| diff(xv[i], o[i])).collect();
            let dy: Vec<(f64, f64)> = keep.iter().map(|&i| diff(y[i], xv[i])).collect();
            if !within(norm(&dy), bound + norm(&dx)) {
                failures.push(format!("{at}: route X: norm {:e}", norm(&dy)));
            }
        }
    }
}

fn error_matches<V: core::fmt::Debug>(want: &str, got: &Result<V, Error>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
        None => matches!(got, Err(Error::NoValue { .. })),
    }
}

fn outputs<S: Sample>(v: &[S]) -> Vec<(f64, f64)> {
    v.iter()
        .map(|s| {
            let c = s.to_complex();
            (c.re.to_f64(), c.im.to_f64())
        })
        .collect()
}

fn run_row<T, R>(r: &Row, f: &R) -> Result<Vec<(f64, f64)>, Error>
where
    T: Float + Sample<Real = T>,
    Complex<T>: Sample<Real = T>,
    R: Run,
{
    if r.kind == "c" {
        f.run(&case_of::<Complex<T>>(r)).map(|v| outputs(&v))
    } else {
        f.run(&case_of::<T>(r)).map(|v| outputs(&v))
    }
}

/// Checks the decoders on a fixed probe (this keeps every decoder in use in each test crate).
fn probe() {
    let c = Case::<f64> {
        x: samples(&[1.0, 2.0], false),
        k: samples(&[0.5, -1.0], true),
        mode: mode_of("same"),
        out: 2,
        param: "4".to_string(),
    };
    assert_eq!(
        (c.block(), c.snr().to_bits(), c.k.len(), c.out),
        (4, 4.0_f64.to_bits(), 1, 2)
    );
    assert_eq!(c.mode, Mode::Same);
    assert_eq!(method_name(method_of("overlap_add")), "overlap_add");
    assert_eq!(Report::default().counts(), (0, 0, 0));
    assert!((norm(&[(3.0e300, 0.0), (0.0, 4.0e300)]) / 5.0e300 - 1.0).abs() < 1e-15);
}

fn replay_exact<R: Run>(function: &str, f: &R, report: &mut Report, failures: &mut Vec<String>) {
    for (_, args, error, value, x) in exact_rows().iter().filter(|r| r.0 == function) {
        report.rows += 1;
        let fields: Vec<&str> = args.split(',').collect();
        let got = f.exact(&fields);
        let at = format!("exact.tsv {function}({args})");
        if let Some(want) = error {
            report.error_rows += 1;
            if !error_matches(want, &got) {
                failures.push(format!("{at}: expected {want}, got {got:?}"));
            }
            continue;
        }
        match got {
            Ok(s) => {
                if &s != value {
                    failures.push(format!("{at}: route O: got {s:?}, oracle {value:?}"));
                }
                if let Some(xv) = x {
                    report.x_rows += 1;
                    if &s != xv {
                        failures.push(format!("{at}: route X: got {s:?}, independent {xv:?}"));
                    }
                }
            }
            Err(e) => failures.push(format!("{at}: unexpected error {e:?}")),
        }
    }
}

/// Replays every row of `function` through `f`, in the type `T`.
///
/// - Column `error`: `InvalidInput:<name>` must give `Error::InvalidInput` with that name;
///   `NoValue` must give `Error::NoValue`.
/// - A float row, route O: `elem:K`: `|y_i - o_i| <= K (eps scale_i + tiny)` for each finite
///   `o_i`; `norm:K`: `||y - o||_2 <= K (eps scale + tiny)` over the finite `o_i`; a non-finite
///   `o_i` needs the same IEEE class in `y_i`. Route X (where the row has `xr`): `|y - xr| <=
///   bound + |xr - o|`, elementwise or in norm. The number of outputs must equal the number of
///   expected values.
/// - An exact row (`exact.tsv`, used when the float file has no row of `function`): route O:
///   the text equals the column `value`; route X: the text equals the column `x`.
/// - Route P is in the test files.
pub(crate) fn replay<T, R>(function: &str, f: &R) -> Report
where
    T: Float + Sample<Real = T>,
    Complex<T>: Sample<Real = T>,
    R: Run,
{
    probe();
    let all: Vec<Row> = rows::<T>()
        .into_iter()
        .filter(|r| r.function == function)
        .collect();
    let mut report = Report::default();
    let mut failures = Vec::new();
    if all.is_empty() {
        replay_exact(function, f, &mut report, &mut failures);
    }
    for r in &all {
        report.rows += 1;
        let at = format!(
            "{} {function}({}, {}, {})",
            file_of::<T>(),
            r.case,
            r.mode,
            r.param
        );
        let got = run_row::<T, R>(r, f);
        if let Some(want) = &r.error {
            report.error_rows += 1;
            if !error_matches(want, &got) {
                failures.push(format!("{at}: expected {want}, got {got:?}"));
            }
            continue;
        }
        match got {
            Ok(y) => float_checks::<T>(r, &y, &mut report, &mut failures, &at),
            Err(e) => failures.push(format!("{at}: unexpected error {e:?}")),
        }
    }
    assert!(report.rows > 0, "no rows of {function}");
    assert!(
        failures.is_empty(),
        "{function}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}
