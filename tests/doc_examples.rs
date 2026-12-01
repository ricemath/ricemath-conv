//! README examples and documentation acceptance checks.

use core::error::Error;
use std::fs;

#[test]
fn readme_quick_start_block_1() -> Result<(), Box<dyn Error>> {
    use ricemath_conv::{Mode, convolve, output_len};
    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25, 0.5, 0.25];
    let mut out = [0.0; 6];
    let n = output_len(x.len(), k.len(), Mode::Same)?;
    let written = convolve(&x, &k, Mode::Same, &mut out)?;
    assert_eq!(written, n);
    let expected = [1.5_f64, 2.75, 4.0, 5.75, 6.25, 4.75];
    assert_eq!(out.map(f64::to_bits), expected.map(f64::to_bits));
    assert_eq!(n, x.len());
    Ok(())
}

#[test]
fn readme_streaming_block() {
    use ricemath_conv::{Complex, OverlapSave, stream_scratch_len};

    let k = [0.5_f64, 0.5];
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let mut scratch = vec![Complex::ZERO; stream_scratch_len(k.len(), 4).unwrap()];
    let mut history = [0.0_f64; 1];
    let mut os = OverlapSave::new(&k, 4, &mut scratch, &mut history).unwrap();
    let mut y = [0.0_f64; 9];
    let mut n = 0;
    for block in x.chunks(4) {
        n += os.process(block, &mut y[n..]).unwrap();
    }
    n += os.flush(&mut y[n..]).unwrap();
    assert_eq!(n, 9);
    let want = [0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 4.0];
    assert!(y.iter().zip(&want).all(|(a, b)| (a - b).abs() < 1e-14));
}

#[test]
fn readme_convolve_auto_block() {
    use ricemath_conv::{Complex, Mode, convolve_auto, fft_scratch_len};

    let x = [1.0_f64, 4.0, 2.0, 8.0, 5.0, 7.0];
    let k = [0.25, 0.5, 0.25];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len(), k.len()).unwrap()];
    let mut y = [0.0; 6];
    assert_eq!(
        convolve_auto(&x, &k, Mode::Same, &mut y, &mut scratch),
        Ok(6)
    );
    assert!(
        y.iter()
            .zip(&[1.5, 2.75, 4.0, 5.75, 6.25, 4.75])
            .all(|(a, b)| (a - b).abs() < 1e-14)
    );
}

// Given root exports, when reading the README, then every function has an index row.
#[test]
fn readme_indexes_root_functions_and_runs_each_rust_block() {
    let readme = include_str!("../README.md");
    for export in include_str!("../src/lib.rs").split("\npub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        let names = statement.rsplit("::").next().unwrap_or_default();
        for name in names.split(|c: char| !c.is_alphanumeric() && c != '_') {
            if name.starts_with(|c: char| c.is_ascii_lowercase()) {
                assert!(readme.contains(&format!("| `{name}` |")), "{name}");
            }
        }
    }
    let tests = include_str!("doc_examples.rs");
    let mut blocks = 0;
    for block in readme.split("```rust\n").skip(1) {
        blocks += 1;
        let body = block.split("```").next().unwrap_or_default();
        let indented: String = body
            .lines()
            .flat_map(|line| [if line.is_empty() { "" } else { "    " }, line, "\n"])
            .collect();
        assert!(tests.contains(&indented));
        assert!(body.contains("ricemath_conv::{"));
    }
    assert_eq!(blocks, 3);
    let mut end = 0;
    for heading in [
        "## What you can compute",
        "## Install and convolve a signal",
        "## Find a function",
        "## Handle errors and choose sample types",
        "## Accuracy and validation",
        "## Citations and licence",
    ] {
        let found = readme.find(heading);
        assert!(found.is_some_and(|position| position >= end), "{heading}");
        end = found.unwrap_or_default() + heading.len();
    }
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
