//! Fixture rows replayed through the exported C functions: bits of the Rust core, expected codes.
#![cfg(test)]

use ricemath_conv::{Complex, Error, Float, Mode};
use ricemath_conv_capi::*;

const VALUES: &str = include_str!("../../tests/fixtures/values.tsv");
const VALUES_F32: &str = include_str!("../../tests/fixtures/values_f32.tsv");
const EXACT: &str = include_str!("../../tests/fixtures/exact.tsv");
/// A written count that no call produces; it shows an untouched `*out`.
const UNTOUCHED: usize = usize::MAX;

/// Expected codes: (function, core error name, C code). Code = (C parameter position + 1) * 256
/// + 1 (invalid input); a slice is a pointer and a length, so `k` is position 2. A core
/// `NoValue` gives code 2 with no position.
#[rustfmt::skip]
const CODES: [(&str, &str, i32); 31] = [
    ("convolve", "x", 257), ("convolve", "k", 769), ("convolve", "out", 1537),
    ("correlate", "x", 257), ("correlate", "k", 769), ("correlate", "out", 1537),
    ("fftconvolve", "x", 257), ("fftconvolve", "k", 769), ("fftconvolve", "out", 2049),
    ("fftcorrelate", "x", 257), ("fftcorrelate", "k", 769), ("fftcorrelate", "out", 2049),
    ("circular_convolve", "x", 257), ("circular_convolve", "k", 769), ("circular_convolve", "out", 1281),
    ("circular_correlate", "x", 257), ("circular_correlate", "k", 769), ("circular_correlate", "out", 1281),
    ("output_len", "nx", 257), ("output_len", "nk", 513),
    ("fft_len", "nx", 257), ("fft_len", "nk", 513),
    ("fft_scratch_len", "nx", 257), ("fft_scratch_len", "nk", 513),
    ("oa_block_len", "nx", 257), ("oa_block_len", "nk", 513),
    ("oa_scratch_len", "nx", 257), ("oa_scratch_len", "nk", 513),
    ("stream_scratch_len", "nk", 257), ("stream_scratch_len", "block", 513),
    ("wiener_scratch_len", "ny", 257),
];

/// The core error name (empty for `NoValue`) and the code that C must give.
fn expected(function: &str, error: &Error) -> (String, Option<i32>) {
    let name = match error {
        Error::InvalidInput { name, .. } => (*name).to_string(),
        Error::NoValue { .. } => return (String::new(), Some(2)),
        _ => return (String::new(), None),
    };
    let found = CODES.iter().find(|(f, n, _)| *f == function && *n == name);
    (name, found.map(|(_, _, code)| *code))
}

/// One decoded float row.
struct Case<T> {
    x: Vec<T>,
    k: Vec<T>,
    mode: i32,
    out: usize,
}
/// What C gave back: the code, the written count and the detail field.
#[derive(Debug, PartialEq)]
struct CSide {
    code: i32,
    written: usize,
    field: String,
}
/// Core and C results of one call, with separate buffers.
struct Pair<T> {
    core: Result<usize, Error>,
    core_buf: Vec<T>,
    c: CSide,
    c_buf: Vec<T>,
}
/// The C side buffers of one call.
struct Cs<T> {
    buf: Vec<T>,
    written: usize,
    detail: RmConvErrorDetail,
}
type Run<T> = fn(&Case<T>) -> Pair<T>;

impl<T: Float> Cs<T> {
    fn new(n: usize) -> Self {
        let detail = RmConvErrorDetail::default();
        Self { buf: sentinel(n), written: UNTOUCHED, detail }
    }
    fn o(&mut self) -> *mut T {
        self.buf.as_mut_ptr()
    }
    fn w(&mut self) -> *mut usize {
        &raw mut self.written
    }
    fn d(&mut self) -> *mut RmConvErrorDetail {
        &raw mut self.detail
    }
    fn pair(self, core: Result<usize, Error>, core_buf: Vec<T>, code: i32) -> Pair<T> {
        let bytes: Vec<u8> = self
            .detail
            .field
            .iter()
            .map(|c| c.to_ne_bytes()[0])
            .take_while(|b| *b != 0)
            .collect();
        let field = String::from_utf8_lossy(&bytes).into_owned();
        Pair {
            core,
            core_buf,
            c: CSide {
                code,
                written: self.written,
                field,
            },
            c_buf: self.buf,
        }
    }
}
fn sentinel<T: Float>(n: usize) -> Vec<T> {
    vec![T::from_f64(7.0); n]
}
fn mode_of(code: i32) -> Mode {
    [Mode::Full, Mode::Same, Mode::Valid][usize::try_from(code).unwrap_or(0).min(2)]
}
fn lens<T: Float>(c: &Case<T>) -> (*const T, usize, *const T, usize) {
    (c.x.as_ptr(), c.x.len(), c.k.as_ptr(), c.k.len())
}
fn scratch_len<T: Float>(c: &Case<T>) -> usize {
    ricemath_conv::mode::fft_scratch_len(c.x.len().max(1), c.k.len().max(1)).unwrap_or(0)
}

/// Shape of `f(x, k, mode, out)`.
macro_rules! shape_mode {
    ($core:path, $c:ident, $t:ty) => {
        |c: &Case<$t>| {
            let mut core_buf = sentinel::<$t>(c.out);
            let core = $core(&c.x, &c.k, mode_of(c.mode), &mut core_buf);
            let (mut s, (xp, xn, kp, kn)) = (Cs::<$t>::new(c.out), lens(c));
            // SAFETY: the pointers and lengths come from live vectors that do not overlap.
            let code = unsafe { $c(xp, xn, kp, kn, c.mode, s.out(), c.out, s.w(), s.d()) };
            s.pair(core, core_buf, code)
        }
    };
}
/// Shape of `f(x, k, mode, out, scratch)`.
macro_rules! shape_scratch {
    ($core:path, $c:ident, $t:ty) => {
        |c: &Case<$t>| {
            let zero = <$t as Float>::from_f64(0.0);
            let mut core_buf = sentinel::<$t>(c.out);
            let mut cx = vec![Complex::new(zero, zero); scratch_len(c)];
            let core = $core(&c.x, &c.k, mode_of(c.mode), &mut core_buf, &mut cx);
            let mut sc = vec![RmConvComplex { re: zero, im: zero }; scratch_len(c)];
            let (mut s, (xp, xn, kp, kn)) = (Cs::<$t>::new(c.out), lens(c));
            // SAFETY: the pointers and lengths come from live vectors that do not overlap.
            let code = unsafe {
                $c(
                    xp,
                    xn,
                    kp,
                    kn,
                    c.mode,
                    sc.as_mut_ptr(),
                    sc.len(),
                    s.out(),
                    c.out,
                    s.w(),
                    s.d(),
                )
            };
            s.pair(core, core_buf, code)
        }
    };
}
/// Shape of `f(x, k, out)`.
macro_rules! shape_plain {
    ($core:path, $c:ident, $t:ty) => {
        |c: &Case<$t>| {
            let mut core_buf = sentinel::<$t>(c.out);
            let core = $core(&c.x, &c.k, &mut core_buf);
            let (mut s, (xp, xn, kp, kn)) = (Cs::<$t>::new(c.out), lens(c));
            // SAFETY: the pointers and lengths come from live vectors that do not overlap.
            let code = unsafe { $c(xp, xn, kp, kn, s.out(), c.out, s.w(), s.d()) };
            s.pair(core, core_buf, code)
        }
    };
}
/// A float function: the core and the C export of each type, named here once.
struct Entry {
    name: &'static str,
    f64: Run<f64>,
    f32: Run<f32>,
}
macro_rules! entry {
    ($shape:ident, $name:literal, $core:path, $c64:ident, $c32:ident) => {
        Entry {
            name: $name,
            f64: $shape!($core, $c64, f64),
            f32: $shape!($core, $c32, f32),
        }
    };
}
#[rustfmt::skip]
const FLOATS: [Entry; 6] = [
    entry!(shape_mode, "convolve", ricemath_conv::direct::convolve, rm_conv_convolve, rm_conv_convolve_f32),
    entry!(shape_mode, "correlate", ricemath_conv::direct::correlate, rm_conv_correlate, rm_conv_correlate_f32),
    entry!(shape_scratch, "fftconvolve", ricemath_conv::fftconv::fftconvolve, rm_conv_fftconvolve, rm_conv_fftconvolve_f32),
    entry!(shape_scratch, "fftcorrelate", ricemath_conv::fftconv::fftcorrelate, rm_conv_fftcorrelate, rm_conv_fftcorrelate_f32),
    entry!(shape_plain, "circular_convolve", ricemath_conv::circular::circular_convolve, rm_conv_circular_convolve, rm_conv_circular_convolve_f32),
    entry!(shape_plain, "circular_correlate", ricemath_conv::circular::circular_correlate, rm_conv_circular_correlate, rm_conv_circular_correlate_f32),
];

/// An exact function: `a` holds its arguments (a mode is 0, 1 or 2); `f32` picks the C export.
macro_rules! exact {
    ($name:literal, $core:path, $c64:ident, $c32:ident, $args:tt) => {
        Exact { name: $name, run: |a: &[usize], f32: bool| {
            let core = exact!(@core $core, a, $args);
            let mut s = Cs::<f64>::new(0);
            let cf = if f32 { $c32 } else { $c64 };
            // SAFETY: the pointers are those of live locals and do not overlap.
            let code = unsafe { exact!(@call cf, a, s, $args) };
            s.pair(core, Vec::new(), code)
        } }
    };
    (@core $core:path, $a:ident, (1)) => { $core($a[0]) };
    (@core $core:path, $a:ident, (2)) => { $core($a[0], $a[1]) };
    (@core $core:path, $a:ident, (mode)) => { $core($a[0], $a[1], mode_of(i32::try_from($a[2]).unwrap_or(0))) };
    (@call $cf:ident, $a:ident, $s:ident, (1)) => { $cf($a[0], $s.w(), $s.d()) };
    (@call $cf:ident, $a:ident, $s:ident, (2)) => { $cf($a[0], $a[1], $s.w(), $s.d()) };
    (@call $cf:ident, $a:ident, $s:ident, (mode)) => { $cf($a[0], $a[1], i32::try_from($a[2]).unwrap_or(0), $s.w(), $s.d()) };
}
struct Exact {
    name: &'static str,
    run: fn(&[usize], bool) -> Pair<f64>,
}
#[rustfmt::skip]
const EXACTS: [Exact; 7] = [
    exact!("output_len", ricemath_conv::output_len, rm_conv_output_len, rm_conv_output_len_f32, (mode)),
    exact!("fft_len", ricemath_conv::mode::fft_len, rm_conv_fft_len, rm_conv_fft_len_f32, (2)),
    exact!("fft_scratch_len", ricemath_conv::mode::fft_scratch_len, rm_conv_fft_scratch_len, rm_conv_fft_scratch_len_f32, (2)),
    exact!("oa_block_len", ricemath_conv::mode::oa_block_len, rm_conv_oa_block_len, rm_conv_oa_block_len_f32, (2)),
    exact!("oa_scratch_len", ricemath_conv::mode::oa_scratch_len, rm_conv_oa_scratch_len, rm_conv_oa_scratch_len_f32, (2)),
    exact!("stream_scratch_len", ricemath_conv::mode::stream_scratch_len, rm_conv_stream_scratch_len, rm_conv_stream_scratch_len_f32, (2)),
    exact!("wiener_scratch_len", ricemath_conv::mode::wiener_scratch_len, rm_conv_wiener_scratch_len, rm_conv_wiener_scratch_len_f32, (1)),
];

fn bits<T: Float>(v: &[T]) -> Vec<u64> {
    v.iter().map(|a| a.to_f64().to_bits()).collect()
}
/// The differences between the core and the C side of one call (empty when they agree).
fn compare<T: Float>(function: &str, at: &str, p: &Pair<T>) -> Vec<String> {
    let mut out = Vec::new();
    match &p.core {
        Ok(n) => {
            if p.c.code != 0 || p.c.written != *n {
                out.push(format!(
                    "{function} {at}: core Ok({n}), C code {} written {}",
                    p.c.code, p.c.written
                ));
            }
            if bits(&p.core_buf) != bits(&p.c_buf) {
                out.push(format!("{function} {at}: output bits differ"));
            }
        }
        Err(e) => {
            let (name, want) = expected(function, e);
            if want != Some(p.c.code) || p.c.written != UNTOUCHED || p.c.field != name {
                let got = (p.c.code, p.c.written, &p.c.field);
                out.push(format!(
                    "{function} {at}: core {e:?}; expected code {want:?}, got {got:?}"
                ));
            }
        }
    }
    out
}

fn list<T: Float>(field: &str) -> Vec<T> {
    let values = field.split(',').filter(|v| *v != "empty");
    values.map(|v| T::from_f64(v.parse().unwrap())).collect()
}
fn index(names: &[&str], f: &str) -> Option<usize> {
    names.iter().position(|m| *m == f)
}
fn case_of<T: Float>(f: &[&str]) -> Case<T> {
    let mode = index(&["full", "same", "valid"], f[3]).map_or(0, |m| i32::try_from(m).unwrap());
    Case {
        x: list(f[5]),
        k: list(f[6]),
        mode,
        out: f[7].parse().unwrap(),
    }
}
fn data_rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    let rows = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"));
    rows.map(|l| l.split('\t').collect())
}
type FloatJob<T> = (&'static Entry, Case<T>, String);
type ExactJob = (&'static Exact, Vec<usize>, String);
/// The rows of functions with a C export (real samples only), and the count of skipped rows.
fn float_jobs<T: Float>(text: &str) -> (Vec<FloatJob<T>>, usize) {
    let (mut jobs, mut skipped) = (Vec::new(), 0);
    for (i, f) in data_rows(text).enumerate() {
        match FLOATS.iter().find(|e| e.name == f[0]) {
            Some(e) if f[2] == "r" => jobs.push((e, case_of::<T>(&f), format!("row {i} {}", f[1]))),
            _ => skipped += 1,
        }
    }
    (jobs, skipped)
}
fn exact_jobs() -> (Vec<ExactJob>, usize) {
    let (mut jobs, mut skipped) = (Vec::new(), 0);
    for (i, f) in data_rows(EXACT).enumerate() {
        let arg =
            |v: &str| index(&["full", "same", "valid"], v).unwrap_or_else(|| v.parse().unwrap());
        match EXACTS.iter().find(|e| e.name == f[0]) {
            Some(e) => jobs.push((e, f[1].split(',').map(arg).collect(), format!("row {i}"))),
            None => skipped += 1,
        }
    }
    (jobs, skipped)
}

fn replay_floats<T: Float>(
    file: &str,
    text: &str,
    pick: fn(&Entry) -> Run<T>,
    fails: &mut Vec<String>,
) {
    let (jobs, skipped) = float_jobs::<T>(text);
    let pairs: Vec<Pair<T>> = jobs.iter().map(|(e, c, _)| pick(e)(c)).collect();
    let errors = pairs.iter().filter(|p| p.core.is_err()).count();
    for ((e, _, at), p) in jobs.iter().zip(&pairs) {
        fails.extend(compare(e.name, at, p));
    }
    println!(
        "{file}: {} rows replayed ({errors} core errors), {skipped} skipped",
        jobs.len()
    );
}

#[test]
fn every_row_gives_the_core_bits_or_the_expected_code() {
    let mut fails = Vec::new();
    replay_floats::<f64>("values.tsv", VALUES, |e| e.f64, &mut fails);
    replay_floats::<f32>("values_f32.tsv", VALUES_F32, |e| e.f32, &mut fails);
    let (jobs, skipped) = exact_jobs();
    for f32 in [false, true] {
        for (e, a, at) in &jobs {
            fails.extend(compare(e.name, at, &(e.run)(a, f32)));
        }
    }
    println!(
        "exact.tsv: {} rows replayed through both C types, {skipped} skipped",
        jobs.len()
    );
    let shown = fails
        .iter()
        .take(20)
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    assert!(fails.is_empty(), "{} differences:\n{shown}", fails.len());
}

#[test]
fn a_wrong_binding_is_reported_with_its_name() {
    // The C result of `correlate` stands in for the C result of `convolve`.
    let (jobs, _) = float_jobs::<f64>(VALUES);
    let swapped = jobs
        .iter()
        .filter(|(e, _, _)| e.name == "convolve")
        .flat_map(|(e, c, at)| {
            let mut p = (e.f64)(c);
            p.c_buf = (FLOATS[1].f64)(c).c_buf;
            compare(e.name, at, &p)
        });
    assert!(
        swapped
            .into_iter()
            .any(|l| l.starts_with("convolve ") && l.contains("output bits differ"))
    );
}

/// What one C call gave: code, count, field and the bits of the output.
#[derive(Debug, PartialEq)]
struct Summary(CSide, Vec<u64>);
enum Job {
    Float(&'static Entry, Case<f64>),
    Exact(&'static Exact, Vec<usize>),
}
fn run_job(j: &Job) -> Summary {
    match j {
        Job::Float(e, c) => {
            let p = (e.f64)(c);
            Summary(p.c, bits(&p.c_buf))
        }
        Job::Exact(e, a) => Summary((e.run)(a, false).c, Vec::new()),
    }
}

#[test]
fn four_threads_give_the_serial_codes_and_bits() {
    let wanted = ["convolve", "fftconvolve", "circular_convolve"];
    let (floats, _) = float_jobs::<f64>(VALUES);
    let float_jobs = floats
        .into_iter()
        .filter(|(e, _, _)| wanted.contains(&e.name));
    let mut jobs: Vec<Job> = float_jobs.map(|(e, c, _)| Job::Float(e, c)).collect();
    let (exacts, _) = exact_jobs();
    jobs.extend(
        exacts
            .into_iter()
            .filter(|(e, _, _)| e.name == "fft_len")
            .map(|(e, a, _)| Job::Exact(e, a)),
    );
    let serial: Vec<Summary> = jobs.iter().map(run_job).collect();
    let n = jobs.len();
    let bad: Vec<String> = std::thread::scope(|s| {
        let (jobs, serial) = (&jobs, &serial);
        let handles: Vec<_> = (0..4)
            .map(|t| {
                s.spawn(move || {
                    let mut bad = Vec::new();
                    for pass in 0..3 {
                        let start = (t * 37 + pass * 11) % n;
                        for i in (0..n)
                            .map(|i| (start + i) % n)
                            .filter(|i| run_job(&jobs[*i]) != serial[*i])
                        {
                            bad.push(format!(
                                "thread {t} pass {pass} job {i} differs from the serial run"
                            ));
                        }
                    }
                    bad
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    println!("thread test: {n} jobs, 4 threads, 3 passes");
    assert!(
        bad.is_empty(),
        "{}",
        bad.iter().take(20).cloned().collect::<Vec<_>>().join("\n")
    );
}
