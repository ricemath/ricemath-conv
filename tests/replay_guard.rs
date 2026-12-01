//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds of the fixtures hold for exact data, for every function of the
//! plan.

mod common;

use std::collections::HashMap;

use ricemath_conv::direct::convolve;
use ricemath_conv::fftconv::fftconvolve;
use ricemath_conv::mode::{fft_scratch_len, output_len};
use ricemath_conv::{Complex, Error, Float, Sample};

/// `convolve` with every output multiplied by `1 + rel`.
struct Scaled(f64);
impl common::Run for Scaled {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        let n = convolve(&c.x, &c.k, c.mode, &mut out)?;
        let f = S::Real::ONE + S::Real::from_f64(self.0);
        Ok(out.into_iter().take(n).map(|v| v.scale(f)).collect())
    }
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("convolve", &Scaled(1e-12));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("convolve", &Scaled(1e-5));
}

/// Zeros of the right length, and no input check.
struct NoChecks;
impl common::Run for NoChecks {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        Ok(vec![S::ZERO; c.out])
    }
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("correlate", &NoChecks);
}

/// `convolve` with every error renamed.
struct WrongName;
impl common::Run for WrongName {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        match convolve(&c.x, &c.k, c.mode, &mut out) {
            Ok(n) => Ok(out.into_iter().take(n).collect()),
            Err(_) => Err(Error::InvalidInput {
                name: "q",
                reason: "test",
            }),
        }
    }
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("convolve", &WrongName);
}

/// The FFT method in place of the direct sums: the elementwise bound of the direct rows rejects
/// it (the rows with a large dynamic range and the non-finite rows).
struct FftForDirect;
impl common::Run for FftForDirect {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        let len = fft_scratch_len(c.x.len().max(1), c.k.len().max(1))?;
        let mut s = vec![Complex::ZERO; len];
        let n = fftconvolve(&c.x, &c.k, c.mode, &mut out, &mut s)?;
        out.truncate(n);
        Ok(out)
    }
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_fft_method_on_the_direct_rows() {
    common::replay::<f64, _>("convolve", &FftForDirect);
}

/// `output_len` plus one.
struct WrongLen;
impl common::Run for WrongLen {
    fn exact(&self, a: &[&str]) -> Result<String, Error> {
        let u = |i: usize| common::usize_of(a[i]);
        output_len(u(0), u(1), common::mode_of(a[2])).map(|v| v.wrapping_add(1).to_string())
    }
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_exact_value() {
    common::replay::<f64, _>("output_len", &WrongLen);
}

/// The argument names of the error rows.
const NAMES: [&str; 9] = ["x", "k", "out", "block", "y", "snr", "nx", "nk", "ny"];

fn error_of(e: &str) -> Error {
    match e.strip_prefix("InvalidInput:") {
        Some(name) => Error::InvalidInput {
            name: NAMES.iter().find(|n| **n == name).copied().unwrap_or("?"),
            reason: "fixture",
        },
        None => Error::NoValue { reason: "fixture" },
    }
}

/// The key of a float row: its inputs as bits, the mode, the parameter and the output length.
fn key(x: &[(f64, f64)], k: &[(f64, f64)], mode: &str, param: &str, out: usize) -> String {
    let b = |v: &[(f64, f64)]| {
        v.iter()
            .map(|(a, c)| format!("{:x}:{:x}", a.to_bits(), c.to_bits()))
            .collect::<Vec<_>>()
            .join(",")
    };
    format!("{}|{}|{mode}|{param}|{out}", b(x), b(k))
}

fn pairs<S: Sample>(v: &[S]) -> Vec<(f64, f64)> {
    v.iter()
        .map(|s| {
            let c = s.to_complex();
            (c.re.to_f64(), c.im.to_f64())
        })
        .collect()
}

fn row_pairs(v: &[f64], complex: bool) -> Vec<(f64, f64)> {
    if complex {
        v.chunks_exact(2).map(|p| (p[0], p[1])).collect()
    } else {
        v.iter().map(|&a| (a, 0.0)).collect()
    }
}

/// The oracle of one function: the value or the error of each row.
struct Oracle {
    rows: HashMap<String, Result<Vec<(f64, f64)>, String>>,
    exact: HashMap<String, Result<String, String>>,
}

impl Oracle {
    fn new<T: Float>(function: &str) -> Self {
        let mut rows = HashMap::new();
        for r in common::rows::<T>()
            .into_iter()
            .filter(|r| r.function == function)
        {
            let c = r.kind == "c";
            let mode = if r.mode == "-" {
                "full"
            } else {
                r.mode.as_str()
            };
            let k = key(
                &row_pairs(&r.x, c),
                &row_pairs(&r.k, c),
                mode,
                &r.param,
                r.out,
            );
            rows.insert(k, r.error.clone().map_or(Ok(row_pairs(&r.o, c)), Err));
        }
        let mut exact = HashMap::new();
        for (f, args, error, value, _) in common::exact_rows() {
            if f == function {
                exact.insert(args, error.map_or(Ok(value), Err));
            }
        }
        Self { rows, exact }
    }
}

impl common::Run for Oracle {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mode = format!("{:?}", c.mode).to_lowercase();
        let k = key(&pairs(&c.x), &pairs(&c.k), &mode, &c.param, c.out);
        match self.rows.get(&k) {
            Some(Ok(v)) => Ok(v
                .iter()
                .map(|&(a, b)| {
                    let r = |t: f64| S::Real::from_f64(t);
                    S::from_complex(Complex::new(r(a), r(b)))
                })
                .collect()),
            Some(Err(e)) => Err(error_of(e)),
            None => panic!("no row for {k}"),
        }
    }

    fn exact(&self, args: &[&str]) -> Result<String, Error> {
        match self.exact.get(&args.join(",")) {
            Some(Ok(v)) => Ok(v.clone()),
            Some(Err(e)) => Err(error_of(e)),
            None => panic!("no row for {args:?}"),
        }
    }
}

fn names(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v.dedup();
    v
}

fn accepts<T>(functions: &[String]) -> (usize, usize, usize)
where
    T: Float + Sample<Real = T>,
    Complex<T>: Sample<Real = T>,
{
    let mut total = (0, 0, 0);
    for f in functions {
        let (rows, errors, x) = common::replay::<T, _>(f, &Oracle::new::<T>(f)).counts();
        total = (total.0 + rows, total.1 + errors, total.2 + x);
    }
    total
}

#[test]
fn helper_accepts_the_f64_oracle() {
    let f = names(
        common::rows::<f64>()
            .into_iter()
            .map(|r| r.function)
            .collect(),
    );
    assert_eq!(f.len(), 12);
    assert_eq!(accepts::<f64>(&f), (702, 61, 635));
}

#[test]
fn helper_accepts_the_f32_oracle() {
    let f = names(
        common::rows::<f32>()
            .into_iter()
            .map(|r| r.function)
            .collect(),
    );
    assert_eq!(accepts::<f32>(&f), (702, 61, 637));
}

#[test]
fn helper_accepts_the_exact_oracle() {
    let f = names(common::exact_rows().into_iter().map(|r| r.0).collect());
    assert_eq!(f.len(), 9);
    assert_eq!(accepts::<f64>(&f), (1991, 139, 164));
}
