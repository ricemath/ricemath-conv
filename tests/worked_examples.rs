//! Worked examples page: each Rust block of docs/pages/examples.md is copied here, runs, and
//! must print exactly the result block that the page shows after it.

use core::cell::RefCell;
use std::fs;
use std::path::PathBuf;

thread_local! {
    static PRINTED: RefCell<String> = const { RefCell::new(String::new()) };
}

// Each example prints with `println!`; in this file the macro keeps the text for the check.
macro_rules! println {
    ($($t:tt)*) => {
        PRINTED.with(|p| {
            use core::fmt::Write as _;
            let _ = writeln!(p.borrow_mut(), $($t)*);
        })
    };
}

/// One example of the page: its Rust block and the result block of the page.
struct Example {
    rust: String,
    result: String,
}

/// Returns the text inside each fenced block with the given info string, in page order.
fn fenced(text: &str, info: &str) -> Vec<String> {
    let open = format!("```{info}\n");
    text.split(open.as_str())
        .skip(1)
        .filter_map(|rest| rest.split("```").next().map(str::to_string))
        .collect()
}

/// Reads the page, or returns `None` when the folder docs/pages is not in this copy of the crate.
fn page_text() -> Option<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs").join("pages").is_dir() {
        eprintln!("docs/pages is not in this copy; the worked examples check is skipped");
        return None;
    }
    let path = root.join("docs").join("pages").join("examples.md");
    Some(fs::read_to_string(path).unwrap_or_else(|error| format!("unreadable: {error}")))
}

/// Reads this test file, the place where the copied example code must be found.
fn this_source() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("worked_examples.rs");
    fs::read_to_string(path).unwrap_or_default()
}

/// Lists the faults of a page: an example whose code is not in this file, or whose printed
/// result differs from the result block of the page.
fn faults(text: &str, source: &str, run: &[fn() -> String]) -> Vec<String> {
    let found: Vec<Example> = fenced(text, "rust")
        .into_iter()
        .zip(fenced(text, "text"))
        .map(|(rust, result)| Example { rust, result })
        .collect();
    let mut out = Vec::new();
    if found.len() < 3 {
        out.push(format!("only {} examples", found.len()));
    }
    for (index, (example, printed)) in found.iter().zip(run).enumerate() {
        let copy: String = example
            .rust
            .lines()
            .map(|line| {
                if line.is_empty() {
                    "\n".to_string()
                } else {
                    format!("    {line}\n")
                }
            })
            .collect();
        if !source.contains(&copy) {
            out.push(format!(
                "example {} code is not in tests/worked_examples.rs",
                index + 1
            ));
        }
        let got = printed();
        if got != example.result {
            out.push(format!(
                "example {} prints {got:?}, the page shows {:?}",
                index + 1,
                example.result
            ));
        }
    }
    out
}

const RUN: [fn() -> String; 4] = [
    example_1::run,
    example_2::run,
    example_3::run,
    example_4::run,
];

#[test]
fn worked_examples_print_the_results_of_the_page() {
    let Some(text) = page_text() else {
        return;
    };
    let problems = faults(&text, &this_source(), &RUN);
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn a_wrong_number_in_an_example_fails_the_check() {
    let Some(text) = page_text() else {
        return;
    };
    let wrong = text.replacen("```text\n", "```text\n9 ", 1);
    let problems = faults(&wrong, &this_source(), &RUN);
    assert_ne!(
        problems,
        Vec::<String>::new(),
        "a wrong number must be reported"
    );
}

/// Runs one example program and returns its printed text.
fn capture(program: fn() -> Result<(), ricemath_conv::Error>) -> String {
    PRINTED.with(|p| p.borrow_mut().clear());
    program().expect("example runs");
    PRINTED.with(|p| p.borrow().clone())
}

mod example_1 {
    use super::PRINTED;
    use ricemath_conv::{Mode, convolve, output_len};

    fn main() -> Result<(), ricemath_conv::Error> {
        let x = [2.0_f64, 3.0, 9.0, 4.0, 5.0];
        let k = [0.25_f64, 0.5, 0.25];
        let n = output_len(x.len(), k.len(), Mode::Same)?;
        let mut out = [0.0_f64; 5];
        let written = convolve(&x, &k, Mode::Same, &mut out)?;
        assert_eq!(written, n);
        println!("{n} {out:?}");
        Ok(())
    }

    pub(super) fn run() -> String {
        super::capture(main)
    }
}

#[rustfmt::skip] // Must stay byte-equal to the page block of the second example.
mod example_2 {
    use super::PRINTED;

    use ricemath_conv::{Mode, correlate, output_len};

    fn main() -> Result<(), ricemath_conv::Error> {
        let echo = [0.0_f64, 0.0, 1.0, 3.0, 1.0, 0.0, 0.0, 0.0];
        let pulse = [1.0_f64, 3.0, 1.0];
        let n = output_len(echo.len(), pulse.len(), Mode::Full)?;
        let mut out = [0.0_f64; 10];
        let written = correlate(&echo, &pulse, Mode::Full, &mut out)?;
        assert_eq!(written, n);
        let (peak, value) = out[..n]
            .iter()
            .copied()
            .enumerate()
            .fold((0, f64::MIN), |best, (i, v)| if v > best.1 { (i, v) } else { best });
        println!("{peak} {value:?}");
        Ok(())
    }

    pub(super) fn run() -> String {
        super::capture(main)
    }
}

mod example_3 {
    use super::PRINTED;
    use ricemath_conv::{Complex, Mode, convolve, oa_scratch_len, oaconvolve};

    fn main() -> Result<(), ricemath_conv::Error> {
        let x: Vec<f64> = (0..1000_u32).map(|i| f64::from(i % 7)).collect();
        let k = [0.2_f64; 5];
        let n = x.len() + k.len() - 1;
        let mut fast = vec![0.0_f64; n];
        let mut slow = vec![0.0_f64; n];
        let mut scratch = vec![Complex::ZERO; oa_scratch_len(x.len(), k.len())?];
        let a = oaconvolve(&x, &k, Mode::Full, &mut fast, &mut scratch)?;
        let b = convolve(&x, &k, Mode::Full, &mut slow)?;
        let worst = fast
            .iter()
            .zip(&slow)
            .map(|(p, q)| (p - q).abs())
            .fold(0.0_f64, f64::max);
        println!("{a} {b} {worst:.1e}");
        Ok(())
    }

    pub(super) fn run() -> String {
        super::capture(main)
    }
}

mod example_4 {
    use super::PRINTED;
    use ricemath_conv::{Mode, output_len};

    fn main() -> Result<(), ricemath_conv::Error> {
        let record = [0.0_f64; 10];
        let taps = [0.25_f64; 4];
        let n = output_len(record.len(), taps.len(), Mode::Valid)?;
        println!("{n}");
        Ok(())
    }

    pub(super) fn run() -> String {
        super::capture(main)
    }
}
