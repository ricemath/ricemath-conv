//! The guide `docs/guide/numbers-with-an-uncertainty.md`: its Rust example is run here and its
//! printed text is compared with the text on the page.

use core::fmt::Write as _;
use ricemath_conv::direct::convolve;
use ricemath_conv::mode::Mode;
use ricemath_conv::uncertainty::{StdDevs, convolve_u, u_work_len};

/// The page text, or `None` when the `docs/guide` folder is absent (unpacked crate file).
fn page() -> Option<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("docs").join("guide");
    if !dir.is_dir() {
        eprintln!("docs/guide is not here (unpacked crate file): guide test skipped");
        return None;
    }
    let text = std::fs::read_to_string(dir.join("numbers-with-an-uncertainty.md"));
    Some(text.expect("the guide page is in docs/guide"))
}

fn example() -> String {
    let mut printed = String::new();
    // EXAMPLE-BEGIN
    let x = [20.0_f64, 22.0, 21.0, 25.0];
    let k = [0.5, 0.5];
    let mut plain = [0.0; 3];
    convolve(&x, &k, Mode::Valid, &mut plain).unwrap();
    let _ = writeln!(printed, "plain: {plain:?}");

    let std_dev = [0.5]; // one standard deviation for all readings
    let std_dev_k = [0.0]; // the weights are exact
    let mut out = [0.0; 3];
    let mut out_std = [0.0; 3];
    let mut work = [0.0; 16];
    let need = u_work_len(x.len(), k.len(), Mode::Valid).unwrap();
    let sd = StdDevs {
        std_dev: &std_dev,
        std_dev_k: &std_dev_k,
    };
    convolve_u(
        &x,
        &k,
        sd,
        Mode::Valid,
        &mut out,
        &mut out_std,
        &mut work[..need],
    )
    .unwrap();
    let _ = writeln!(printed, "value: {out:?}");
    let _ = writeln!(printed, "std:   {out_std:?}");
    // EXAMPLE-END
    printed
}

fn block(page: &str, open: &str) -> String {
    let body = page.split(open).nth(1).expect("block on the page");
    body.split("```").next().expect("end of block").to_string()
}

#[test]
fn the_page_example_is_this_code_and_prints_the_page_text() {
    let Some(page) = page() else { return };
    let me = include_str!("guide_uncertainty.rs");
    let code = me
        .split("// EXAMPLE-BEGIN\n")
        .nth(1)
        .and_then(|s| s.split("    // EXAMPLE-END").next())
        .unwrap_or_default();
    let on_page = block(&page, "```rust\n");
    for line in on_page.lines().filter(|l| !l.is_empty()) {
        assert!(
            code.contains(line.trim_start()),
            "line not in tested code: {line}"
        );
    }
    assert_eq!(example(), block(&page, "```text\n"));
}

#[test]
fn the_page_has_the_named_sections() {
    let Some(page) = page() else { return };
    assert!(page.contains("\n## Without uncertainty nothing changes\n"));
    assert!(page.contains("std_dev"));
}

#[test]
fn zero_std_dev_gives_zero_uncertainty_and_the_plain_value() {
    let x = [1.0_f64, 2.0, 3.0];
    let k = [1.0, 1.0];
    let mut plain = [0.0; 4];
    let n = convolve(&x, &k, Mode::Full, &mut plain).unwrap();
    let (mut out, mut out_std, mut work) = ([0.0; 4], [1.0; 4], [0.0; 16]);
    let need = u_work_len(3, 2, Mode::Full).unwrap();
    let sd = StdDevs {
        std_dev: &[0.0],
        std_dev_k: &[0.0],
    };
    convolve_u(
        &x,
        &k,
        sd,
        Mode::Full,
        &mut out,
        &mut out_std,
        &mut work[..need],
    )
    .unwrap();
    assert_eq!(out[..n], plain[..n]);
    assert!(out_std[..n].iter().all(|v| *v == 0.0));
}
