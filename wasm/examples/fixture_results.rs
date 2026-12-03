//! Native replay of every fixture row through `call`. Stdout: one `R` line per row
//! (`R`, type, function, case, arguments, results, status, detail field or `-`; arguments
//! and results as 16 hex digits of `to_bits`, comma-separated, `-` when empty), then `END <count>`.
//! Rows that the module cannot take are left out and counted on stderr: complex rows (the
//! argument slots are real) and indexes above 2^53 (not exact in an f64 slot).
use core::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;

use ricemath_conv::Error;
use ricemath_conv_capi::fault_of;
use ricemath_conv_wasm::{FUNCTION_NAMES, Fault, call};

const LIMIT: u64 = 1 << 53;

#[derive(Clone, Copy)]
enum Layout {
    Values,
    Circular2d,
    WienerNsr,
    RichardsonLucy,
    Exact,
}

enum Parsed {
    Row(Box<Row>),
    Skip,
}

struct Row {
    function: String,
    case: String,
    args: Vec<f64>,
    error: String,
}

fn num(t: &str) -> Result<f64, String> {
    t.parse().map_err(|e| format!("bad number {t:?}: {e}"))
}

/// An index field: `None` above 2^53.
fn idx(t: &str) -> Result<Option<f64>, String> {
    let v: u64 = t.parse().map_err(|e| format!("bad index {t:?}: {e}"))?;
    if v > LIMIT {
        Ok(None)
    } else {
        num(t).map(Some)
    }
}

fn list(t: &str) -> Result<Vec<f64>, String> {
    if t == "empty" || t == "-" {
        Ok(Vec::new())
    } else {
        t.split(',').map(num).collect()
    }
}

fn count(v: &[f64]) -> Result<f64, String> {
    u32::try_from(v.len())
        .map(f64::from)
        .map_err(|e| e.to_string())
}

fn code(t: &str) -> Result<Option<f64>, String> {
    match t {
        "full" | "direct" => Ok(Some(0.0)),
        "same" | "fft" => Ok(Some(1.0)),
        "valid" | "overlap_add" => Ok(Some(2.0)),
        _ => idx(t),
    }
}

fn exact_row(line: &str) -> Result<Parsed, String> {
    let f: Vec<&str> = line.split('\t').collect();
    let at = |i: usize| f.get(i).copied().ok_or(format!("short row {line:?}"));
    let mut args = Vec::new();
    for t in at(1)?.split(',') {
        let Some(v) = code(t)? else {
            return Ok(Parsed::Skip);
        };
        args.push(v);
    }
    if at(3)?.parse::<u64>().is_ok_and(|v| v > LIMIT) {
        return Ok(Parsed::Skip);
    }
    Ok(Parsed::Row(Box::new(Row {
        function: at(0)?.to_string(),
        case: at(1)?.to_string(),
        args,
        error: at(2)?.to_string(),
    })))
}

fn row_of(layout: Layout, line: &str) -> Result<Parsed, String> {
    if matches!(layout, Layout::Exact) {
        return exact_row(line);
    }
    let f: Vec<&str> = line.split('\t').collect();
    let at = |i: usize| f.get(i).copied().ok_or(format!("short row {line:?}"));
    let function = at(0)?;
    let (kind, error) = match layout {
        Layout::RichardsonLucy => ("r", at(7)?),
        _ => (at(2)?, at(8)?),
    };
    if kind == "c" {
        return Ok(Parsed::Skip);
    }
    let (x, k) = match layout {
        Layout::Circular2d | Layout::Values => (list(at(5)?)?, list(at(6)?)?),
        Layout::WienerNsr | Layout::RichardsonLucy => (list(at(4)?)?, list(at(5)?)?),
        Layout::Exact => (Vec::new(), Vec::new()),
    };
    let (x, k) = if matches!(layout, Layout::RichardsonLucy) {
        (list(at(3)?)?, list(at(4)?)?)
    } else {
        (x, k)
    };
    let mut head: Vec<Option<f64>> = Vec::new();
    let mut tail: Vec<f64> = Vec::new();
    let mut middle = |v: &[f64]| tail.extend_from_slice(v);
    match (layout, function) {
        (Layout::Circular2d, _) => {
            head.extend([idx(at(3)?)?, idx(at(4)?)?]);
        }
        (Layout::WienerNsr, "wiener_deconvolve_nsr") => {
            head.push(Some(count(&x)?));
            head.push(Some(count(&k)?));
            let mut all = x.clone();
            all.extend(&k);
            all.extend(list(at(3)?)?);
            let args = head.iter().flatten().copied().chain(all).collect();
            return Ok(Parsed::Row(Box::new(Row {
                function: function.to_string(),
                case: at(1)?.to_string(),
                args,
                error: error.to_string(),
            })));
        }
        (Layout::WienerNsr, _) => head.push(Some(num(at(3)?)?)),
        (Layout::RichardsonLucy, _) => head.push(Some(num(at(2)?)?)),
        (Layout::Values, "convolve_batch" | "correlate_batch") => {
            let lens: Vec<f64> = list(at(13)?)?;
            if at(13)?
                .split(',')
                .any(|t| t.parse::<u64>().is_ok_and(|v| v > LIMIT))
            {
                return Ok(Parsed::Skip);
            }
            head.extend([code(at(3)?)?, Some(count(&x)?), Some(count(&lens)?)]);
            middle(&x);
            middle(&lens);
            middle(&k);
            return Ok(finish(function, at(1)?, error, head, tail));
        }
        (Layout::Values, "convolve_axis" | "correlate_axis") => {
            head.extend([idx(at(13)?)?, idx(at(14)?)?, idx(at(15)?)?, code(at(3)?)?]);
        }
        (Layout::Values, "overlap_save" | "wiener_deconvolve") => {
            head.push(Some(num(at(4)?)?));
        }
        (Layout::Values, "circular_convolve" | "circular_correlate" | "direct_fir")
        | (Layout::Exact, _) => {}
        (Layout::Values, _) => head.push(code(at(3)?)?),
    }
    head.push(Some(count(&x)?));
    middle(&x);
    middle(&k);
    Ok(finish(function, at(1)?, error, head, tail))
}

fn finish(
    function: &str,
    case: &str,
    error: &str,
    head: Vec<Option<f64>>,
    tail: Vec<f64>,
) -> Parsed {
    let mut args = Vec::new();
    for h in head {
        let Some(v) = h else {
            return Parsed::Skip;
        };
        args.push(v);
    }
    args.extend(tail);
    Parsed::Row(Box::new(Row {
        function: function.to_string(),
        case: case.to_string(),
        args,
        error: error.to_string(),
    }))
}

fn hex(v: &[f64]) -> String {
    if v.is_empty() {
        return "-".to_string();
    }
    let mut s = String::new();
    for (i, x) in v.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        let _ = write!(s, "{:016x}", x.to_bits());
    }
    s
}

fn field_of(e: &Error) -> String {
    let d = fault_of(e, &[]).detail();
    let bytes: Vec<u8> = d
        .field
        .iter()
        .map(|c| c.to_ne_bytes()[0])
        .take_while(|&b| b != 0)
        .collect();
    if bytes.is_empty() {
        "-".to_string()
    } else {
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// The failure text when the outcome differs from the error column, else `None`.
fn mismatch(want: &str, got: &Result<(), Fault>) -> Option<String> {
    // The module sizes every buffer itself and names a length by `nx`, `nk` or `ny`, so the
    // column names of the slice API (`x`, `k`, `y`, buffers) match by kind of error only; a
    // row about a caller-supplied buffer has no error here.
    let buffer = [
        "out", "output", "input", "scratch", "history", "lane", "real",
    ];
    let name = want.strip_prefix("InvalidInput:").unwrap_or(want);
    let ok = match got {
        Ok(()) => want == "-" || buffer.contains(&name),
        Err(Fault::Core(Error::NoValue { .. })) => want == "NoValue",
        Err(Fault::Core(Error::InvalidInput { .. })) => want != "-" && want != "NoValue",
        Err(_) => false,
    };
    (!ok).then(|| format!("expected error {want:?}, got {got:?}"))
}

struct Run {
    text: String,
    lines: usize,
    skipped: usize,
    failures: Vec<String>,
}

fn replay(name: &str, text: &str, layout: Layout, f32_type: bool, run: &mut Run) {
    let mut out = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let row = match row_of(layout, line) {
            Ok(Parsed::Row(r)) => r,
            Ok(Parsed::Skip) => {
                run.skipped += 1;
                continue;
            }
            Err(e) => {
                run.failures.push(format!("{name}: {e}"));
                continue;
            }
        };
        let Some(function) = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_str() == Ok(row.function.as_str()))
            .and_then(|i| u32::try_from(i).ok())
        else {
            run.failures
                .push(format!("{name}: no function {}", row.function));
            continue;
        };
        let got = if f32_type {
            call::<f32>(function, &row.args, &mut out)
        } else {
            call::<f64>(function, &row.args, &mut out)
        };
        let at = format!("{name} {} {}", row.function, row.case);
        if let Some(why) = mismatch(&row.error, &got) {
            run.failures.push(format!("{at}: {why}"));
        }
        let (status, detail) = match &got {
            Ok(()) => (0, "-".to_string()),
            Err(Fault::Core(e)) => (fault_of(e, &[]).detail().code, field_of(e)),
            Err(Fault::BadCall(_)) => (ricemath_conv_wasm::RM_CONV_WASM_BAD_CALL, "-".to_string()),
        };
        let ty = if f32_type { "f32" } else { "f64" };
        let _ = writeln!(
            run.text,
            "R\t{ty}\t{}\t{}\t{}\t{}\t{status}\t{detail}",
            row.function,
            row.case,
            hex(&row.args),
            hex(&out)
        );
        run.lines += 1;
    }
}

const FILES: [(&str, &str, Layout, bool); 15] = [
    (
        "exact.tsv",
        include_str!("../../tests/fixtures/exact.tsv"),
        Layout::Exact,
        false,
    ),
    (
        "values.tsv",
        include_str!("../../tests/fixtures/values.tsv"),
        Layout::Values,
        false,
    ),
    (
        "values_f32.tsv",
        include_str!("../../tests/fixtures/values_f32.tsv"),
        Layout::Values,
        true,
    ),
    (
        "axis.tsv",
        include_str!("../../tests/data/axis.tsv"),
        Layout::Values,
        false,
    ),
    (
        "axis_f32.tsv",
        include_str!("../../tests/data/axis_f32.tsv"),
        Layout::Values,
        true,
    ),
    (
        "batch.tsv",
        include_str!("../../tests/data/batch.tsv"),
        Layout::Values,
        false,
    ),
    (
        "batch_f32.tsv",
        include_str!("../../tests/data/batch_f32.tsv"),
        Layout::Values,
        true,
    ),
    (
        "circular_2d.tsv",
        include_str!("../../tests/data/circular_2d.tsv"),
        Layout::Circular2d,
        false,
    ),
    (
        "circular_2d_f32.tsv",
        include_str!("../../tests/data/circular_2d_f32.tsv"),
        Layout::Circular2d,
        true,
    ),
    (
        "direct_fir.tsv",
        include_str!("../../tests/data/direct_fir.tsv"),
        Layout::Values,
        false,
    ),
    (
        "direct_fir_f32.tsv",
        include_str!("../../tests/data/direct_fir_f32.tsv"),
        Layout::Values,
        true,
    ),
    (
        "richardson_lucy.tsv",
        include_str!("../../tests/data/richardson_lucy.tsv"),
        Layout::RichardsonLucy,
        false,
    ),
    (
        "richardson_lucy_f32.tsv",
        include_str!("../../tests/data/richardson_lucy_f32.tsv"),
        Layout::RichardsonLucy,
        true,
    ),
    (
        "wiener_nsr.tsv",
        include_str!("../../tests/data/wiener_nsr.tsv"),
        Layout::WienerNsr,
        false,
    ),
    (
        "wiener_nsr_f32.tsv",
        include_str!("../../tests/data/wiener_nsr_f32.tsv"),
        Layout::WienerNsr,
        true,
    ),
];

fn main() -> ExitCode {
    let mut run = Run {
        text: String::new(),
        lines: 0,
        skipped: 0,
        failures: Vec::new(),
    };
    for (name, text, layout, f32_type) in FILES {
        replay(name, text, layout, f32_type, &mut run);
    }
    let mut err = String::new();
    let _ = writeln!(
        err,
        "fixture_results: {} rows left out (complex or index above 2^53)",
        run.skipped
    );
    let ok = run.failures.is_empty();
    if ok {
        let _ = writeln!(run.text, "END {}", run.lines);
    } else {
        let _ = writeln!(err, "fixture_results: {} failures", run.failures.len());
        for f in run.failures.iter().take(20) {
            let _ = writeln!(err, "{f}");
        }
    }
    let _ = std::io::stderr().write_all(err.as_bytes());
    if ok && std::io::stdout().write_all(run.text.as_bytes()).is_ok() {
        return ExitCode::SUCCESS;
    }
    ExitCode::FAILURE
}
