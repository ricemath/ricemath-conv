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
        "## Install",
        "## Example",
        "## What you can calculate",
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

#[test]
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
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len(), k.len())?];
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
