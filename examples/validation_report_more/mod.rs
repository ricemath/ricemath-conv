//! Report entries for the functions whose reference rows are in `tests/data/`.
//!
//! Each entry reads the rows of the data file that the test of the function reads, calls the
//! function as that test does, and applies the tolerance of that test. A row outside its
//! tolerance stops the run. `worst` is the largest error in the unit of the test: the unit
//! `eps * scale + tiny` for a row with a scale column, and the absolute or relative tolerance
//! of the test (so a value of 1 or less) for a row of the other files.

mod scalar;
mod typed;

use core::fmt::Debug;

use crate::common::Report;
use ricemath_conv::{Complex, Float, Sample};

/// One line of the report: function name, type name, counts.
pub(crate) type Entry = (&'static str, &'static str, Report);

/// The counts of one function and one type, built row by row.
#[derive(Default)]
pub(crate) struct Tally(pub(crate) Report);

impl Tally {
    /// Counts one data row.
    pub(crate) fn row(&mut self) {
        self.0.rows += 1;
    }

    /// Counts one row that must give an error.
    pub(crate) fn error_row(&mut self) {
        self.0.error_rows += 1;
    }

    /// Counts one row with an independent (route X) value.
    pub(crate) fn x_row(&mut self) {
        self.0.x_rows += 1;
    }

    /// Checks `err <= limit * unit` and keeps the largest `err / unit`.
    pub(crate) fn seen(&mut self, err: f64, unit: f64, limit: f64, at: &str) {
        assert!(
            err <= limit * unit,
            "{at}: error {err:e} is outside the bound {:e}",
            limit * unit
        );
        self.0.worst = self.0.worst.max(err / unit);
    }

    /// Like `seen`, and for a route X comparison (`track` false) only checks the bound.
    pub(crate) fn bounded(&mut self, err: f64, unit: f64, limit: f64, track: bool, at: &str) {
        if track {
            self.seen(err, unit, limit, at);
        } else {
            assert!(err <= limit * unit, "{at}: route X error {err:e} is outside the bound");
        }
    }

    /// Checks two lists of equal length, value by value, with an absolute tolerance.
    pub(crate) fn close(&mut self, got: &[f64], want: &[f64], tol: f64, at: &str) {
        assert_eq!(got.len(), want.len(), "{at}: length");
        for (g, w) in got.iter().zip(want) {
            self.seen((g - w).abs(), tol, 1.0, at);
        }
    }

    /// Checks one value with a tolerance relative to `1 + |want|`.
    pub(crate) fn near(&mut self, got: f64, want: f64, tol: f64, at: &str) {
        self.seen((got - want).abs(), tol * (1.0 + want.abs()), 1.0, at);
    }
}

/// The value of an `Ok`, or a stop with the text `at` and the error.
pub(crate) fn ok<T: Default, E: Debug>(r: Result<T, E>, at: &str) -> T {
    assert!(r.is_ok(), "{at}: {:?}", r.as_ref().err());
    r.unwrap_or_default()
}

/// A number field.
pub(crate) fn num(s: &str) -> f64 {
    ok(s.parse::<f64>(), s)
}

/// A whole number field, with or without the text `.0`.
pub(crate) fn whole(s: &str) -> usize {
    ok(s.trim_end_matches(".0").parse::<usize>(), s)
}

/// A comma list; `-`, `empty` and the empty text give no value.
pub(crate) fn list(s: &str) -> Vec<f64> {
    if matches!(s, "-" | "empty" | "") {
        Vec::new()
    } else {
        s.split(',').map(num).collect()
    }
}

/// Field `i` of a row, or `-` when the row is short.
pub(crate) fn col<'a>(r: &[&'a str], i: usize) -> &'a str {
    r.get(i).copied().unwrap_or("-")
}

/// The data rows (no `#` line) of a file, split into fields.
pub(crate) fn data(text: &'static str) -> Vec<Vec<&'static str>> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect())
        .collect()
}

/// The data rows of one function.
pub(crate) fn named(text: &'static str, name: &str) -> Vec<Vec<&'static str>> {
    data(text)
        .into_iter()
        .filter(|r| col(r, 0) == name)
        .collect()
}

/// The samples of a list: real, or complex when `complex` (re, im pairs).
pub(crate) fn samples<S: Sample>(s: &str, complex: bool) -> Vec<S> {
    let step = if complex { 2 } else { 1 };
    list(s)
        .chunks(step)
        .map(|p| {
            let re = p.first().copied().unwrap_or(0.0);
            let im = if complex {
                p.get(1).copied().unwrap_or(0.0)
            } else {
                0.0
            };
            S::from_complex(Complex::new(
                S::Real::from_f64(re),
                S::Real::from_f64(im),
            ))
        })
        .collect()
}

/// A sample as a complex `f64`.
pub(crate) fn wide<S: Sample>(s: &S) -> Complex<f64> {
    let z = s.to_complex();
    Complex::new(z.re.to_f64(), z.im.to_f64())
}

/// The unit `eps * scale + tiny` of the real type of `S`.
pub(crate) fn unit<S: Sample>(scale: f64) -> f64 {
    S::Real::EPSILON.to_f64() * scale + S::Real::MIN_POSITIVE.to_f64()
}

/// The entries of one function for `f64` and `f32` from a row runner.
pub(crate) fn both(
    name: &'static str,
    files: [&'static str; 2],
    run: fn(&[&str], bool, &mut Tally),
) -> Vec<Entry> {
    let mut out = Vec::new();
    for (small, text) in [(false, files[0]), (true, files[1])] {
        let mut t = Tally::default();
        for r in named(text, name) {
            t.row();
            run(&r, small, &mut t);
        }
        assert!(t.0.rows > 0, "no rows of {name}");
        out.push((name, if small { "f32" } else { "f64" }, t.0));
    }
    out
}

/// All entries that this module adds, in the order of the modules in `src/lib.rs`.
pub(crate) fn entries() -> Vec<Entry> {
    let mut all = typed::axis();
    all.extend(scalar::baseline());
    all.extend(typed::circular_2d());
    all.extend(scalar::peaks());
    all.extend(scalar::resample());
    all.extend(scalar::smoothing());
    all.extend(typed::stream());
    all.extend(typed::wiener());
    all
}

/// Runs `$f::<T>(args)` for the sample type of a row.
macro_rules! by_type {
    ($small:expr, $complex:expr, $f:ident($($a:expr),*)) => {
        match ($small, $complex) {
            (false, false) => $f::<f64>($($a),*),
            (false, true) => $f::<ricemath_conv::Complex<f64>>($($a),*),
            (true, false) => $f::<f32>($($a),*),
            (true, true) => $f::<ricemath_conv::Complex<f32>>($($a),*),
        }
    };
}
pub(crate) use by_type;
