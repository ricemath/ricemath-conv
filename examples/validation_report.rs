//! Replay all public functions and write a deterministic JSON validation report.

#[path = "../tests/common/mod.rs"]
mod common;

use std::io::{self, Write};

#[path = "validation_report_more/mod.rs"]
mod more;

use ricemath_conv::{
    Complex, Error, Sample, choose_method, fft_len, fft_scratch_len, method_cost, oa_block_len,
    oa_scratch_len, output_len, stream_scratch_len, wiener_scratch_len,
};

// These adapters use the same buffers, calls and output truncation as tests/<module>.rs.
macro_rules! runner {
    ($name:ident, $function:ident $(, $scratch:ident)?) => {
        struct $name;
        impl common::Run for $name {
            fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
                let mut out = vec![S::ZERO; c.out];
                $(let mut scratch = vec![Complex::ZERO;
                    $scratch(c.x.len().max(1), c.k.len().max(1))?];)?
                ricemath_conv::$function(&c.x, &c.k, c.mode, &mut out $(, {
                    let _ = stringify!($scratch);
                    &mut scratch
                })?).map(|n| { out.truncate(n); out })
            }
        }
    };
}
runner!(Conv, convolve);
runner!(Corr, correlate);
runner!(FftConv, fftconvolve, fft_scratch_len);
runner!(FftCorr, fftcorrelate, fft_scratch_len);
runner!(OaConv, oaconvolve, oa_scratch_len);
runner!(OaCorr, oacorrelate, oa_scratch_len);
runner!(AutoConv, convolve_auto, fft_scratch_len);
runner!(AutoCorr, correlate_auto, fft_scratch_len);

struct Circular(bool);
impl common::Run for Circular {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let mut out = vec![S::ZERO; c.out];
        let f = if self.0 {
            ricemath_conv::circular_correlate
        } else {
            ricemath_conv::circular_convolve
        };
        f(&c.x, &c.k, &mut out).map(|n| {
            out.truncate(n);
            out
        })
    }
}

struct Stream;
impl common::Run for Stream {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let (nk, block) = (c.k.len(), c.block());
        let mut scratch = vec![Complex::ZERO; stream_scratch_len(nk, block).unwrap_or(1)];
        let mut history = vec![S::ZERO; nk.saturating_sub(1)];
        let mut out = vec![S::ZERO; c.out];
        ricemath_conv::overlap_save(&c.x, &c.k, block, &mut out, &mut scratch, &mut history).map(
            |n| {
                out.truncate(n);
                out
            },
        )
    }
}

struct Wiener;
impl common::Run for Wiener {
    fn run<S: Sample>(&self, c: &common::Case<S>) -> Result<Vec<S>, Error> {
        let n = wiener_scratch_len(c.x.len()).or_else(|_| wiener_scratch_len(1))?;
        let mut scratch = vec![Complex::ZERO; n];
        let mut out = vec![S::ZERO; c.out];
        ricemath_conv::wiener_deconvolve(&c.x, &c.k, c.snr(), &mut out, &mut scratch).map(|n| {
            out.truncate(n);
            out
        })
    }
}

struct Exact(&'static str);
impl common::Run for Exact {
    fn exact(&self, args: &[&str]) -> Result<String, Error> {
        let value = match (self.0, args) {
            ("output_len", [nx, nk, mode]) => output_len(
                common::usize_of(nx),
                common::usize_of(nk),
                common::mode_of(mode),
            ),
            ("wiener_scratch_len", [ny]) => wiener_scratch_len(common::usize_of(ny)),
            ("method_cost", [method, nx, nk, complex]) => method_cost(
                common::method_of(method),
                common::usize_of(nx),
                common::usize_of(nk),
                common::usize_of(complex) != 0,
            ),
            ("choose_method", [nx, nk, complex, finite]) => {
                return choose_method(
                    common::usize_of(nx),
                    common::usize_of(nk),
                    common::usize_of(complex) != 0,
                    common::usize_of(finite) != 0,
                )
                .map(|m| common::method_name(m).to_string());
            }
            (name, [a, b]) => {
                let f = match name {
                    "fft_len" => fft_len,
                    "fft_scratch_len" => fft_scratch_len,
                    "oa_block_len" => oa_block_len,
                    "oa_scratch_len" => oa_scratch_len,
                    "stream_scratch_len" => stream_scratch_len,
                    _ => {
                        return Err(Error::InvalidInput {
                            name: "function",
                            reason: "unknown exact function",
                        });
                    }
                };
                f(common::usize_of(a), common::usize_of(b))
            }
            _ => {
                return Err(Error::InvalidInput {
                    name: "args",
                    reason: "invalid fixture arguments",
                });
            }
        };
        value.map(|v| v.to_string())
    }
}

fn entry(
    out: &mut impl Write,
    name: &str,
    kind: &str,
    r: common::Report,
    comma: &str,
) -> io::Result<()> {
    writeln!(
        out,
        "  {{\"name\":\"{name}\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}{comma}",
        r.rows, r.error_rows, r.x_rows, r.worst
    )
}

fn float(out: &mut impl Write, name: &str, runner: &impl common::Run) -> io::Result<()> {
    entry(
        out,
        name,
        "f64",
        common::replay::<f64, _>(name, runner),
        ",",
    )?;
    entry(
        out,
        name,
        "f32",
        common::replay::<f32, _>(name, runner),
        ",",
    )
}

fn report(out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "[")?;
    // Module declaration order in src/lib.rs; f64 precedes f32 within each function.
    for name in [
        "output_len",
        "fft_len",
        "fft_scratch_len",
        "oa_block_len",
        "oa_scratch_len",
        "stream_scratch_len",
        "wiener_scratch_len",
    ] {
        entry(
            out,
            name,
            "exact",
            common::replay::<f64, _>(name, &Exact(name)),
            ",",
        )?;
    }
    float(out, "convolve_auto", &AutoConv)?;
    float(out, "correlate_auto", &AutoCorr)?;
    float(out, "circular_convolve", &Circular(false))?;
    float(out, "circular_correlate", &Circular(true))?;
    float(out, "convolve", &Conv)?;
    float(out, "correlate", &Corr)?;
    float(out, "fftconvolve", &FftConv)?;
    float(out, "fftcorrelate", &FftCorr)?;
    for name in ["method_cost", "choose_method"] {
        entry(
            out,
            name,
            "exact",
            common::replay::<f64, _>(name, &Exact(name)),
            ",",
        )?;
    }
    float(out, "oaconvolve", &OaConv)?;
    float(out, "oacorrelate", &OaCorr)?;
    float(out, "overlap_save", &Stream)?;
    entry(
        out,
        "wiener_deconvolve",
        "f64",
        common::replay::<f64, _>("wiener_deconvolve", &Wiener),
        ",",
    )?;
    entry(
        out,
        "wiener_deconvolve",
        "f32",
        common::replay::<f32, _>("wiener_deconvolve", &Wiener),
        ",",
    )?;
    // The functions whose reference rows are in tests/data/, after the first release entries.
    let more = more::entries();
    let last = more.len().saturating_sub(1);
    for (i, (name, kind, r)) in more.into_iter().enumerate() {
        entry(out, name, kind, r, if i == last { "" } else { "," })?;
    }
    writeln!(out, "]")
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected output path as first argument")?;
    // Finish every replay before creating the output file: failures cannot leave a report.
    let mut bytes = Vec::new();
    report(&mut bytes)?;
    std::fs::write(path, bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::report;

    #[test]
    fn report_has_33_unique_entries_and_matches_committed_bytes() {
        // Given the fixture runners, when replayed twice, then both reports match the artifact.
        let mut first = Vec::new();
        report(&mut first).unwrap();
        let mut second = Vec::new();
        report(&mut second).unwrap();
        assert_eq!(first, second);
        assert_eq!(first, include_bytes!("../docs/validation-report.json"));
        let text = String::from_utf8(first).unwrap();
        let entries: Vec<_> = text
            .lines()
            .filter(|line| line.starts_with("  {"))
            .collect();
        assert_eq!(entries.len(), 33);
        for (kind, count) in [("exact", 9), ("f64", 12), ("f32", 12)] {
            let marker = format!("\"type\":\"{kind}\"");
            assert_eq!(
                entries.iter().filter(|line| line.contains(&marker)).count(),
                count
            );
        }
        let keys: std::collections::BTreeSet<_> = entries
            .iter()
            .map(|line| line.split_once(",\"rows\":").unwrap().0)
            .collect();
        assert_eq!(keys.len(), 33);
        // Every float function has exactly one adjacent f64/f32 pair.
        let floats: Vec<_> = entries
            .iter()
            .filter(|line| !line.contains("\"exact\""))
            .map(|line| line.split_once(",\"rows\":").unwrap().0)
            .collect();
        for pair in floats.chunks_exact(2) {
            let (name64, _) = pair[0].split_once(",\"type\":").unwrap();
            let (name32, _) = pair[1].split_once(",\"type\":").unwrap();
            assert_eq!(name64, name32);
            assert!(pair[0].ends_with("\"f64\""));
            assert!(pair[1].ends_with("\"f32\""));
        }
    }
}
