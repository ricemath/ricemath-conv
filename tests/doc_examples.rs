//! README examples and documentation acceptance checks.

use core::cell::RefCell;
use core::error::Error;
use std::fs;

thread_local! {
    static PRINTED: RefCell<String> = const { RefCell::new(String::new()) };
}

// Each README example prints with `println!`; in this file the macro keeps the text for the check.
macro_rules! println {
    ($($t:tt)*) => {
        PRINTED.with(|p| {
            use core::fmt::Write as _;
            let _ = writeln!(p.borrow_mut(), $($t)*);
        })
    };
}

/// Checks one README example: the tested copy is in this file, and its printed text is the README text.
fn check_readme_example(heading: &str, index: usize) {
    let readme = include_str!("../README.md");
    let marker = format!("\n{heading}\n");
    let from = readme.find(&marker).map_or(0, |p| p + 1);
    assert!(from > 0, "{heading}");
    let section = readme[from + heading.len()..]
        .split("\n## ")
        .next()
        .unwrap_or_default()
        .split("\n### ")
        .next()
        .unwrap_or_default()
        .rsplit("- **Example:**")
        .next()
        .unwrap_or_default();
    let body = section
        .split("```rust\n")
        .nth(index + 1)
        .and_then(|rest| rest.split("```").next())
        .unwrap_or_default();
    assert!(!body.is_empty(), "{heading}");
    let copy: String = body
        .lines()
        .flat_map(|line| [if line.is_empty() { "" } else { "    " }, line, "\n"])
        .collect();
    assert!(include_str!("doc_examples.rs").contains(&copy), "{heading}");
    let printed = section
        .split("```text\n")
        .nth(index + 1)
        .and_then(|rest| rest.split("```").next())
        .unwrap_or_default();
    let got = PRINTED.with(|p| p.borrow().clone());
    assert_eq!(got, printed, "{heading}");
}

#[test]
fn readme_quick_start_result() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Mode, convolve, output_len};

    fn main() -> Result<(), ricemath_conv::Error> {
        let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
        let k = [0.25, 0.5, 0.25];
        let mut out = [0.0; 6];
        let n = output_len(x.len(), k.len(), Mode::Same)?;
        let written = convolve(&x, &k, Mode::Same, &mut out)?;
        assert_eq!(written, n);
        println!("{n} {out:?}");
        Ok(())
    }
    main()?;
    check_readme_example("## Quick start", 0);
    Ok(())
}

#[test]
fn readme_quick_start_error() {
    use ricemath_conv::{Mode, convolve};

    fn main() {
        let x: [f64; 0] = [];
        let k = [0.25_f64, 0.5, 0.25];
        let mut out = [0.0; 6];
        match convolve(&x, &k, Mode::Same, &mut out) {
            Ok(n) => println!("wrote {n} samples"),
            Err(error) => println!("error: {error}"),
        }
    }
    main();
    check_readme_example("## Quick start", 1);
}

#[test]
fn readme_example_convolve() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Mode, convolve};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let n = convolve(&x, &k, Mode::Same, &mut out)?;
    println!("{n} {out:?}");
    check_readme_example("### `convolve`", 0);
    Ok(())
}

#[test]
fn readme_example_correlate() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Mode, correlate};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let n = correlate(&x, &k, Mode::Same, &mut out)?;
    println!("{n} {out:?}");
    check_readme_example("### `correlate`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_fftconvolve() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Complex, Mode, fft_scratch_len, fftconvolve};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let mut scratch =
        vec![Complex::ZERO; fft_scratch_len(x.len(), k.len())?];
    let n = fftconvolve(&x, &k, Mode::Same, &mut out, &mut scratch)?;
    let shown: Vec<f64> =
        out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    check_readme_example("### `fftconvolve`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_fftcorrelate() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Complex, Mode, fft_scratch_len, fftcorrelate};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let mut scratch =
        vec![Complex::ZERO; fft_scratch_len(x.len(), k.len())?];
    let n = fftcorrelate(&x, &k, Mode::Same, &mut out, &mut scratch)?;
    let shown: Vec<f64> =
        out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    check_readme_example("### `fftcorrelate`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_oaconvolve() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Complex, Mode, oa_scratch_len, oaconvolve};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let mut scratch =
        vec![Complex::ZERO; oa_scratch_len(x.len(), k.len())?];
    let n = oaconvolve(&x, &k, Mode::Same, &mut out, &mut scratch)?;
    let shown: Vec<f64> =
        out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    check_readme_example("### `oaconvolve`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_oacorrelate() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Complex, Mode, oa_scratch_len, oacorrelate};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let mut scratch =
        vec![Complex::ZERO; oa_scratch_len(x.len(), k.len())?];
    let n = oacorrelate(&x, &k, Mode::Same, &mut out, &mut scratch)?;
    let shown: Vec<f64> =
        out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    check_readme_example("### `oacorrelate`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_convolve_auto() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Complex, Mode, convolve_auto, fft_scratch_len};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let mut scratch =
        vec![Complex::ZERO; fft_scratch_len(x.len(), k.len())?];
    let n = convolve_auto(&x, &k, Mode::Same, &mut out, &mut scratch)?;
    let shown: Vec<f64> =
        out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    check_readme_example("### `convolve_auto`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_correlate_auto() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Complex, Mode, correlate_auto, fft_scratch_len};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25_f64, 0.5, 0.25];
    let mut out = [0.0_f64; 6];
    let mut scratch =
        vec![Complex::ZERO; fft_scratch_len(x.len(), k.len())?];
    let n = correlate_auto(&x, &k, Mode::Same, &mut out, &mut scratch)?;
    let shown: Vec<f64> =
        out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    check_readme_example("### `correlate_auto`", 0);
    Ok(())
}

#[test]
fn readme_example_circular_convolve() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::circular_convolve;
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let k = [1.0_f64, 1.0];
    let mut out = [0.0_f64; 4];
    let n = circular_convolve(&x, &k, &mut out)?;
    println!("{n} {out:?}");
    check_readme_example("### `circular_convolve`", 0);
    Ok(())
}

#[test]
fn readme_example_circular_correlate() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::circular_correlate;
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let k = [1.0_f64, 1.0];
    let mut out = [0.0_f64; 4];
    let n = circular_correlate(&x, &k, &mut out)?;
    println!("{n} {out:?}");
    check_readme_example("### `circular_correlate`", 0);
    Ok(())
}

#[test]
fn readme_example_circular_convolve_2d() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::circular::circular_convolve_2d;
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let k = [1.0_f64, 1.0];
    let mut out = [0.0_f64; 6];
    let n = circular_convolve_2d(&x, 2, &k, 1, &mut out)?;
    println!("{n} {out:?}");
    check_readme_example("### `circular_convolve_2d`", 0);
    Ok(())
}

#[test]
fn readme_example_circular_correlate_2d() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::circular::circular_correlate_2d;
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let k = [1.0_f64, 1.0];
    let mut out = [0.0_f64; 6];
    let n = circular_correlate_2d(&x, 2, &k, 1, &mut out)?;
    println!("{n} {out:?}");
    check_readme_example("### `circular_correlate_2d`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_convolve_batch() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::auto::convolve_batch;
    use ricemath_conv::{Complex, Mode, fft_scratch_len};
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let k = [0.5_f64, 0.5];
    let mut out = [0.0_f64; 8];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(3, k.len())?];
    let n = convolve_batch(
        &x,
        &[3, 3],
        &k,
        Mode::Full,
        &mut out,
        &mut scratch,
    )?;
    println!("{n} {out:?}");
    check_readme_example("### `convolve_batch`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_correlate_batch() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::auto::correlate_batch;
    use ricemath_conv::{Complex, Mode, fft_scratch_len};
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let k = [0.5_f64, 0.5];
    let mut out = [0.0_f64; 8];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(3, k.len())?];
    let n = correlate_batch(
        &x,
        &[3, 3],
        &k,
        Mode::Full,
        &mut out,
        &mut scratch,
    )?;
    println!("{n} {out:?}");
    check_readme_example("### `correlate_batch`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_convolve_axis() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::auto::convolve_axis;
    use ricemath_conv::{Complex, Mode, fft_scratch_len};
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let k = [0.5_f64, 0.5];
    let mut out = [0.0_f64; 8];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(3, k.len())?];
    let n = convolve_axis(
        &x,
        [2, 3],
        1,
        &k,
        Mode::Full,
        &mut out,
        &mut scratch,
        &mut [],
    )?;
    let shown: Vec<f64> =
        out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    check_readme_example("### `convolve_axis`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_correlate_axis() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::auto::correlate_axis;
    use ricemath_conv::{Complex, Mode, fft_scratch_len};
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let k = [0.5_f64, 0.5];
    let mut out = [0.0_f64; 8];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(3, k.len())?];
    let n = correlate_axis(
        &x,
        [2, 3],
        1,
        &k,
        Mode::Full,
        &mut out,
        &mut scratch,
        &mut [],
    )?;
    let shown: Vec<f64> =
        out.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    check_readme_example("### `correlate_axis`", 0);
    Ok(())
}

#[test]
fn readme_example_overlapsave_new() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Complex, OverlapSave, stream_scratch_len};
    let k = [0.5_f64, 0.5];
    let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), 4)?];
    let mut history = [0.0_f64; 1];
    let _os = OverlapSave::new(&k, 4, &mut scratch, &mut history)?;
    println!("filter ready, history length {}", history.len());
    check_readme_example("### `OverlapSave::new`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_overlapsave_process() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Complex, OverlapSave, stream_scratch_len};
    let k = [0.5_f64, 0.5];
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), 4)?];
    let mut history = [0.0_f64; 1];
    let mut os = OverlapSave::new(&k, 4, &mut scratch, &mut history)?;
    let mut y = [0.0_f64; 9];
    let n = os.process(&x[..4], &mut y)?;
    let shown: Vec<f64> =
        y.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    check_readme_example("### `OverlapSave::process`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_overlapsave_flush() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Complex, OverlapSave, stream_scratch_len};
    let k = [0.5_f64, 0.5];
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), 4)?];
    let mut history = [0.0_f64; 1];
    let mut os = OverlapSave::new(&k, 4, &mut scratch, &mut history)?;
    let mut y = [0.0_f64; 9];
    let mut n = os.process(&x[..4], &mut y)?;
    n += os.flush(&mut y[n..])?;
    let shown: Vec<f64> =
        y.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    check_readme_example("### `OverlapSave::flush`", 0);
    Ok(())
}

#[test]
fn readme_example_directfir_new() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::stream::DirectFir;
    let k = [0.5_f64, 0.5];
    let mut history = [0.0_f64; 1];
    let _fir = DirectFir::new(&k, &mut history)?;
    println!("filter ready, history length {}", history.len());
    check_readme_example("### `DirectFir::new`", 0);
    Ok(())
}

#[test]
fn readme_example_directfir_process() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::stream::DirectFir;
    let k = [0.5_f64, 0.5];
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let mut history = [0.0_f64; 1];
    let mut fir = DirectFir::new(&k, &mut history)?;
    let mut y = [0.0_f64; 5];
    let n = fir.process(&x, &mut y)?;
    println!("{n} {y:?}");
    check_readme_example("### `DirectFir::process`", 0);
    Ok(())
}

#[test]
fn readme_example_directfir_flush() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::stream::DirectFir;
    let k = [0.5_f64, 0.5];
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let mut history = [0.0_f64; 1];
    let mut fir = DirectFir::new(&k, &mut history)?;
    let mut y = [0.0_f64; 5];
    let mut n = fir.process(&x, &mut y)?;
    n += fir.flush(&mut y[n..])?;
    println!("{n} {y:?}");
    check_readme_example("### `DirectFir::flush`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_overlap_save() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Complex, overlap_save, stream_scratch_len};
    let k = [0.5_f64, 0.5];
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), 4)?];
    let mut history = [0.0_f64; 1];
    let mut y = [0.0_f64; 9];
    let n = overlap_save(&x, &k, 4, &mut y, &mut scratch, &mut history)?;
    let shown: Vec<f64> =
        y.iter().map(|v| (v * 1e6).round() / 1e6).collect();
    println!("{n} {shown:?}");
    check_readme_example("### `overlap_save`", 0);
    Ok(())
}

#[test]
fn readme_example_direct_fir() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::stream::direct_fir;
    let k = [0.5_f64, 0.5];
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let mut history = [0.0_f64; 1];
    let mut y = [0.0_f64; 5];
    let n = direct_fir(&x, &k, &mut y, &mut history)?;
    println!("{n} {y:?}");
    check_readme_example("### `direct_fir`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_wiener_deconvolve() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Complex, wiener_deconvolve, wiener_scratch_len};
    let y = [2.75_f64, 1.75, 2.75, 3.75, 4.75, 5.75, 6.75, 7.75];
    let k = [0.75_f64, 0.25];
    let mut out = [0.0_f64; 8];
    let mut scratch = vec![Complex::ZERO; wiener_scratch_len(y.len())?];
    let n = wiener_deconvolve(&y, &k, 1.0e6, &mut out, &mut scratch)?;
    let shown: Vec<f64> =
        out.iter().map(|v| (v * 1e3).round() / 1e3).collect();
    println!("{n} {shown:?}");
    check_readme_example("### `wiener_deconvolve`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_wiener_deconvolve_nsr() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::wiener::wiener_deconvolve_nsr;
    use ricemath_conv::{Complex, wiener_scratch_len};
    let y = [2.75_f64, 1.75, 2.75, 3.75, 4.75, 5.75, 6.75, 7.75];
    let k = [0.75_f64, 0.25];
    let mut out = [0.0_f64; 8];
    let nsr = [1.0e-6_f64; 8];
    let mut scratch = vec![Complex::ZERO; wiener_scratch_len(y.len())?];
    let n = wiener_deconvolve_nsr(&y, &k, &nsr, &mut out, &mut scratch)?;
    let shown: Vec<f64> =
        out.iter().map(|v| (v * 1e3).round() / 1e3).collect();
    println!("{n} {shown:?}");
    check_readme_example("### `wiener_deconvolve_nsr`", 0);
    Ok(())
}

#[test]
fn readme_example_tikhonov_gcv() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::wiener::tikhonov_gcv;
    use ricemath_conv::{Complex, wiener_scratch_len};
    let y = [2.75_f64, 1.75, 2.75, 3.75, 4.75, 5.75, 6.75, 7.75];
    let k = [0.75_f64, 0.25];
    let mut scratch = vec![Complex::ZERO; wiener_scratch_len(y.len())?];
    let score = tikhonov_gcv(&y, &k, 0.01, &mut scratch)?;
    println!("{:.4}", score);
    check_readme_example("### `tikhonov_gcv`", 0);
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn readme_example_richardson_lucy() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::wiener::richardson_lucy;
    let y = [2.75_f64, 1.75, 2.75, 3.75, 4.75, 5.75, 6.75, 7.75];
    let k = [0.75_f64, 0.25];
    let mut out = [0.0_f64; 8];
    let mut scratch = [0.0_f64; 16];
    let n = richardson_lucy(&y, &k, 20, &mut out, &mut scratch)?;
    let shown: Vec<f64> =
        out.iter().map(|v| (v * 1e3).round() / 1e3).collect();
    println!("{n} {shown:?}");
    check_readme_example("### `richardson_lucy`", 0);
    Ok(())
}

#[test]
fn readme_example_method_cost() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Method, method_cost};
    let direct = method_cost(Method::Direct, 1000, 50, false)?;
    let fft = method_cost(Method::Fft, 1000, 50, false)?;
    println!("direct {direct}, fft {fft}");
    check_readme_example("### `method_cost`", 0);
    Ok(())
}

#[test]
fn readme_example_choose_method() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::choose_method;
    let small = choose_method(6, 3, false, true)?;
    let large = choose_method(100_000, 5_000, false, true)?;
    println!("{small:?} {large:?}");
    check_readme_example("### `choose_method`", 0);
    Ok(())
}

#[test]
fn readme_example_output_len() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Mode, output_len};
    let full = output_len(10, 4, Mode::Full)?;
    let same = output_len(10, 4, Mode::Same)?;
    let valid = output_len(10, 4, Mode::Valid)?;
    println!("{full} {same} {valid}");
    check_readme_example("### `output_len`", 0);
    Ok(())
}

#[test]
fn readme_example_fft_len() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::fft_len;
    let n = fft_len(10, 4)?;
    println!("{n}");
    check_readme_example("### `fft_len`", 0);
    Ok(())
}

#[test]
fn readme_example_fft_scratch_len() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::fft_scratch_len;
    let n = fft_scratch_len(10, 4)?;
    println!("{n}");
    check_readme_example("### `fft_scratch_len`", 0);
    Ok(())
}

#[test]
fn readme_example_oa_block_len() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::oa_block_len;
    let n = oa_block_len(10, 4)?;
    println!("{n}");
    check_readme_example("### `oa_block_len`", 0);
    Ok(())
}

#[test]
fn readme_example_oa_scratch_len() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::oa_scratch_len;
    let n = oa_scratch_len(10, 4)?;
    println!("{n}");
    check_readme_example("### `oa_scratch_len`", 0);
    Ok(())
}

#[test]
fn readme_example_stream_scratch_len() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::stream_scratch_len;
    let n = stream_scratch_len(4, 8)?;
    println!("{n}");
    check_readme_example("### `stream_scratch_len`", 0);
    Ok(())
}

#[test]
fn readme_example_wiener_scratch_len() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::wiener_scratch_len;
    let n = wiener_scratch_len(8)?;
    println!("{n}");
    check_readme_example("### `wiener_scratch_len`", 0);
    Ok(())
}

#[test]
fn readme_example_complex_new() {
    use ricemath_conv::Complex;
    let z = Complex::new(3.0_f64, -4.0);
    println!("{} {}", z.re, z.im);
    check_readme_example("### `Complex::new`", 0);
}

#[test]
fn readme_example_complex_conj() {
    use ricemath_conv::Complex;
    let z = Complex::new(3.0_f64, -4.0);
    let c = z.conj();
    println!("{} {}", c.re, c.im);
    check_readme_example("### `Complex::conj`", 0);
}

#[test]
fn readme_example_complex_scale() {
    use ricemath_conv::Complex;
    let z = Complex::new(3.0_f64, -4.0);
    let s = z.scale(2.0);
    println!("{} {}", s.re, s.im);
    check_readme_example("### `Complex::scale`", 0);
}

#[test]
fn readme_example_complex_norm_sqr() {
    use ricemath_conv::Complex;
    let z = Complex::new(3.0_f64, -4.0);
    println!("{}", z.norm_sqr());
    check_readme_example("### `Complex::norm_sqr`", 0);
}

#[test]
fn readme_example_complex_abs() {
    use ricemath_conv::Complex;
    let z = Complex::new(3.0_f64, -4.0);
    println!("{}", z.abs());
    check_readme_example("### `Complex::abs`", 0);
}

#[test]
fn readme_example_complex_is_finite() {
    use ricemath_conv::Complex;
    let z = Complex::new(3.0_f64, -4.0);
    println!(
        "{} {}",
        z.is_finite(),
        Complex::new(f64::NAN, 0.0).is_finite()
    );
    check_readme_example("### `Complex::is_finite`", 0);
}

#[test]
fn readme_example_float_from_f64() {
    use ricemath_conv::Float;
    let v = <f32 as Float>::from_f64(0.1);
    println!("{v}");
    check_readme_example("### `Float::from_f64`", 0);
}

#[test]
fn readme_example_float_to_f64() {
    use ricemath_conv::Float;
    let v = Float::to_f64(0.5_f32);
    println!("{v}");
    check_readme_example("### `Float::to_f64`", 0);
}

#[test]
fn readme_example_float_abs() {
    use ricemath_conv::Float;
    let v = Float::abs(-2.5_f64);
    println!("{v}");
    check_readme_example("### `Float::abs`", 0);
}

#[test]
fn readme_example_float_sqrt() {
    use ricemath_conv::Float;
    let v = Float::sqrt(2.25_f64);
    println!("{v}");
    check_readme_example("### `Float::sqrt`", 0);
}

#[test]
fn readme_example_float_hypot() {
    use ricemath_conv::Float;
    let v = Float::hypot(3.0_f64, 4.0);
    println!("{v}");
    check_readme_example("### `Float::hypot`", 0);
}

#[test]
fn readme_example_float_is_finite() {
    use ricemath_conv::Float;
    println!(
        "{} {}",
        Float::is_finite(1.0_f64),
        Float::is_finite(f64::INFINITY)
    );
    check_readme_example("### `Float::is_finite`", 0);
}

#[test]
fn readme_example_sample_conj() {
    use ricemath_conv::{Complex, Sample};
    let r = Sample::conj(2.0_f64);
    let c = Sample::conj(Complex::new(1.0_f64, 2.0));
    println!("{r} {} {}", c.re, c.im);
    check_readme_example("### `Sample::conj`", 0);
}

#[test]
fn readme_example_sample_to_complex() {
    use ricemath_conv::Sample;
    let c = Sample::to_complex(2.0_f64);
    println!("{} {}", c.re, c.im);
    check_readme_example("### `Sample::to_complex`", 0);
}

#[test]
fn readme_example_sample_from_complex() {
    use ricemath_conv::{Complex, Sample};
    let r = <f64 as Sample>::from_complex(Complex::new(1.0, 2.0));
    println!("{r}");
    check_readme_example("### `Sample::from_complex`", 0);
}

#[test]
fn readme_example_sample_scale() {
    use ricemath_conv::{Complex, Sample};
    let c = Sample::scale(Complex::new(1.0_f64, 2.0), 3.0);
    println!("{} {}", c.re, c.im);
    check_readme_example("### `Sample::scale`", 0);
}

#[test]
fn readme_example_sample_modulus() {
    use ricemath_conv::{Complex, Sample};
    let m = Sample::modulus(Complex::new(3.0_f64, 4.0));
    println!("{m}");
    check_readme_example("### `Sample::modulus`", 0);
}

#[test]
fn readme_example_sample_is_finite() {
    use ricemath_conv::{Complex, Sample};
    println!(
        "{} {}",
        Sample::is_finite(1.0_f64),
        Sample::is_finite(Complex::new(f64::NAN, 0.0))
    );
    check_readme_example("### `Sample::is_finite`", 0);
}

// Given root exports, when reading the README, then every function has an index row and a section.
#[test]
fn readme_indexes_root_functions_and_orders_sections() {
    let readme = include_str!("../README.md");
    for export in include_str!("../src/lib.rs").split("\npub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        let names = statement.rsplit("::").next().unwrap_or_default();
        for name in names.split(|c: char| !c.is_alphanumeric() && c != '_') {
            if name.starts_with(|c: char| c.is_ascii_lowercase()) {
                assert!(
                    readme.contains(&format!("| [`{name}`](#{name}) |")),
                    "{name}"
                );
                assert!(readme.contains(&format!("\n### `{name}`\n")), "{name}");
            }
        }
    }
    let mut end = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let found = readme.find(&format!("\n{heading}\n"));
        assert!(found.is_some_and(|position| position >= end), "{heading}");
        end = found.unwrap_or_default() + heading.len();
    }
}

// Given the README, when its Rust blocks are counted, then each example has a tested copy and a printed result.
#[test]
fn every_readme_example_is_followed_by_its_printed_result() {
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let mut blocks = 0;
    for block in readme.split("```rust\n").skip(1) {
        let (body, after) = block.split_once("```").unwrap_or_default();
        if body.starts_with("pub ") || body.lines().count() == 1 {
            continue;
        }
        blocks += 1;
        assert!(
            after.trim_start().starts_with("The program prints:"),
            "{body}"
        );
        let copy: String = body
            .lines()
            .flat_map(|line| [if line.is_empty() { "" } else { "    " }, line, "\n"])
            .collect();
        assert!(tests.contains(&copy), "{body}");
    }
    assert_eq!(blocks, 57);
}

// Given discovery metadata, when checking its fields, then platform limits hold.
#[test]
fn package_and_repository_metadata_have_search_fields() -> Result<(), Box<dyn Error>> {
    let cargo = include_str!("../Cargo.toml");
    let repository =
        fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/metadata.toml"))?;
    for (text, limit) in [(cargo, 200), (repository.as_str(), 350)] {
        let description = text.lines().find(|line| line.starts_with("description = "));
        assert!(description.is_some_and(|line| {
            let value = line.trim_start_matches("description = ").trim_matches('"');
            !value.is_empty() && value.len() <= limit
        }));
    }
    for (text, key, minimum, maximum) in [
        (cargo, "keywords", 1, 5),
        (repository.as_str(), "topics", 1, 20),
        (repository.as_str(), "search_phrases", 10, 20),
    ] {
        let field = text.split_once(&format!("{key} = [")).map(|(_, rest)| rest);
        assert!(field.is_some(), "{key}");
        let values = field
            .unwrap_or_default()
            .split(']')
            .next()
            .unwrap_or_default();
        let count = values.matches('"').count() / 2;
        assert!((minimum..=maximum).contains(&count), "{key}: {count}");
    }
    Ok(())
}

#[test]
#[rustfmt::skip] // Must stay byte-equal to the narrow README code block.
fn guide_convolve_and_correlate_signals_block_1() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Complex, Mode, convolve, convolve_auto, correlate, fft_scratch_len};
    let x = [1.0_f64, 2.0, 3.0];
    let k = [0.0, 1.0, 0.5];
    let mut out = [0.0; 5];
    let n = convolve(&x, &k, Mode::Full, &mut out)?;
    assert_eq!(n, 5);
    assert_eq!(
        out.map(f64::to_bits),
        [0.0_f64, 1.0, 2.5, 4.0, 1.5].map(f64::to_bits)
    );
    println!("Convolution: {out:?} (signal unit times kernel unit)");
    let mut scratch =
        vec![Complex::ZERO; fft_scratch_len(x.len(), k.len())?];
    let mut auto = [0.0; 5];
    convolve_auto(&x, &k, Mode::Full, &mut auto, &mut scratch)?;
    assert!(auto.iter().zip(out).all(|(a, b)| (a - b).abs() < 1e-12));
    let mut lag = [0.0; 2];
    correlate(&x, &[1.0, 1.0], Mode::Valid, &mut lag)?;
    assert_eq!(lag.map(f64::to_bits), [3.0_f64, 5.0].map(f64::to_bits));
    println!("Valid correlation: {lag:?}");
    Ok(())
}

#[test]
fn guide_convolve_and_correlate_periodic_signals_block_1() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{circular_convolve, circular_correlate};
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let k = [1.0, 1.0];
    let mut out = [0.0; 4];
    let n = circular_convolve(&x, &k, &mut out)?;
    assert_eq!(n, 4);
    assert_eq!(
        out.map(f64::to_bits),
        [5.0_f64, 3.0, 5.0, 7.0].map(f64::to_bits)
    );
    println!("Circular convolution: {out:?} (signal unit times kernel unit)");
    circular_correlate(&x, &k, &mut out)?;
    assert_eq!(
        out.map(f64::to_bits),
        [3.0_f64, 5.0, 7.0, 5.0].map(f64::to_bits)
    );
    println!("Circular correlation: {out:?}");
    assert!(circular_convolve(&x, &[1.0; 5], &mut out).is_err());
    Ok(())
}

#[test]
fn guide_stream_convolution_with_overlap_save_block_1() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Complex, OverlapSave, stream_scratch_len};
    let k = [1.0_f64, 1.0];
    let block = 3;
    let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), block)?];
    let mut history = [0.0_f64; 1];
    let mut stream = OverlapSave::new(&k, block, &mut scratch, &mut history)?;
    let mut out = [0.0_f64; 3];
    let mut all = Vec::new();
    for chunk in [[1.0, 2.0, 3.0].as_slice(), [4.0, 5.0].as_slice()] {
        let n = stream.process(chunk, &mut out)?;
        all.extend_from_slice(&out[..n]);
    }
    let n = stream.flush(&mut out)?;
    all.extend_from_slice(&out[..n]);
    let expected = [1.0, 3.0, 5.0, 7.0, 9.0, 5.0];
    assert_eq!(all.len(), expected.len());
    assert!(all.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-12));
    println!("Filtered signal: {all:?} (signal unit times kernel unit)");
    Ok(())
}

#[test]
fn guide_recover_signal_with_wiener_deconvolution_block_1() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Complex, circular_convolve, wiener_deconvolve, wiener_scratch_len};
    let x = [1.0_f64, 0.0, 0.0, 0.0];
    let k = [1.0, 0.5];
    let mut y = [0.0; 4];
    circular_convolve(&x, &k, &mut y)?;
    let mut scratch = vec![Complex::ZERO; wiener_scratch_len(y.len())?];
    let mut est = [0.0; 4];
    let n = wiener_deconvolve(&y, &k, 1.0e8, &mut est, &mut scratch)?;
    assert_eq!(n, 4);
    println!("Recovered signal: {est:?} (signal unit)");
    assert!(est.iter().zip(x).all(|(a, b)| (a - b).abs() < 1e-6));
    assert!(wiener_deconvolve(&y[..3], &k, 1.0e8, &mut est, &mut scratch).is_err());
    Ok(())
}

#[test]
fn guide_choose_convolution_method_and_size_buffers_block_1() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{
        Method, Mode, choose_method, fft_len, fft_scratch_len, method_cost, output_len,
    };
    let (nx, nk) = (10, 7);
    let method = choose_method(nx, nk, false, true)?;
    assert_eq!(method, Method::Direct);
    let direct = method_cost(Method::Direct, nx, nk, false)?;
    let fft = method_cost(Method::Fft, nx, nk, false)?;
    assert!(direct < fft);
    assert_eq!(fft_len(nx, nk)?, 16);
    assert_eq!(fft_scratch_len(nx, nk)?, 40);
    assert_eq!(output_len(nx, nk, Mode::Full)?, 16);
    println!("Method {method:?}: direct cost {direct}, FFT cost {fft} (real operations)");
    assert!(choose_method(0, nk, false, true).is_err());
    Ok(())
}

// Given README.md and the guide pages, when following each link, then the target file exists.
#[test]
fn readme_and_guide_links_resolve_and_index_lists_every_page() -> Result<(), Box<dyn Error>> {
    use std::path::Path;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![root.join("README.md")];
    let mut pages = Vec::new();
    for entry in fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "md") {
            pages.push(path.clone());
            files.push(path);
        }
    }
    let index = fs::read_to_string(root.join("docs/guide/index.md"))?;
    for file in &files {
        let text = fs::read_to_string(file)?;
        let dir = file.parent().unwrap_or(root);
        for part in text.split("](").skip(1) {
            let target = part.split(')').next().unwrap_or_default();
            if target.starts_with("http") || target.starts_with('#') {
                continue;
            }
            let path = target.split('#').next().unwrap_or_default();
            assert!(dir.join(path).exists(), "{} -> {target}", file.display());
        }
    }
    for page in pages {
        let name = page
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        assert!(name == "index.md" || index.contains(name), "{name}");
    }
    Ok(())
}

// Given the guide pages, when reading them, then every Rust block is a test body and no page is long.
#[test]
fn guide_pages_have_sections_and_runnable_blocks() {
    let tests = include_str!("doc_examples.rs");
    let pages = [
        include_str!("../docs/guide/convolve-and-correlate-signals.md"),
        include_str!("../docs/guide/convolve-and-correlate-periodic-signals.md"),
        include_str!("../docs/guide/stream-convolution-with-overlap-save.md"),
        include_str!("../docs/guide/recover-signal-with-wiener-deconvolution.md"),
        include_str!("../docs/guide/choose-convolution-method-and-size-buffers.md"),
    ];
    for page in pages {
        assert!(page.lines().count() <= 75);
        for heading in [
            "## Inputs",
            "## Errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(heading), "{heading}");
        }
        assert_eq!(page.matches("```rust\n").count(), 1);
        for block in page.split("```rust\n").skip(1) {
            let body = block.split("```").next().unwrap_or_default();
            assert!(body.contains("println!"));
            let indented: String = body.lines().flat_map(|line| ["    ", line, "\n"]).collect();
            assert!(tests.contains(&indented));
        }
    }
}
