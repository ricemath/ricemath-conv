//! Checks of the pyo3 package files: the root workspace leaves it out, its manifest is pinned and
//! linted like the root, and its source has no `unsafe` and no numpy.

use core::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type Outcome = Result<(), Box<dyn Error>>;

fn package() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn root() -> PathBuf {
    package().join("../..")
}

fn read(path: &Path) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(path)?)
}

/// The lines of the table `header` in `text`: no comments, no empty lines, up to the next table.
fn table(text: &str, header: &str) -> Vec<String> {
    text.lines()
        .skip_while(|line| line.trim() != header)
        .skip(1)
        .take_while(|line| !line.trim_start().starts_with('['))
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(String::from)
        .collect()
}

// Given the root Cargo.toml, when `cargo metadata` runs at the root, then python/pyo3 is not a
// workspace member and the [workspace] exclude list holds "python/pyo3".
#[test]
fn pyo3_package_is_excluded_from_the_root_workspace() -> Outcome {
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--offline",
            "--no-deps",
            "--format-version",
            "1",
        ])
        .current_dir(root())
        .output()?;
    assert!(output.status.success(), "cargo metadata failed");
    let metadata = String::from_utf8(output.stdout)?;
    assert!(
        metadata.contains("\"ricemath-conv\""),
        "metadata names no root package"
    );
    assert!(
        !metadata.contains("pyrmathconv-native-pyo3"),
        "pyo3 package is in the root workspace"
    );
    let workspace = table(&read(&root().join("Cargo.toml"))?, "[workspace]");
    assert!(
        workspace.contains(&"exclude = [\"python/pyo3\"]".to_owned()),
        "root [workspace] has no exclude of python/pyo3: {workspace:?}"
    );
    Ok(())
}

// Given python/pyo3/Cargo.toml, when it is parsed, then crate-type is ["cdylib"], pyo3 has an
// exact version pin with features abi3-py311 and extension-module, and the lint tables equal the
// root lint tables.
#[test]
fn pyo3_package_manifest_is_pinned_and_linted() -> Outcome {
    let manifest = read(&package().join("Cargo.toml"))?;
    let lib = table(&manifest, "[lib]");
    assert!(
        lib.contains(&"crate-type = [\"cdylib\"]".to_owned()),
        "{lib:?}"
    );
    let dependencies = table(&manifest, "[dependencies]");
    let pyo3 = dependencies
        .iter()
        .find(|line| line.starts_with("pyo3 "))
        .ok_or("no pyo3 dependency")?;
    assert!(
        pyo3.contains("version = \"="),
        "pyo3 is not pinned exactly: {pyo3}"
    );
    assert!(pyo3.contains("\"abi3-py311\""), "{pyo3}");
    assert!(pyo3.contains("\"extension-module\""), "{pyo3}");
    assert!(
        dependencies
            .iter()
            .any(|line| line.starts_with("ricemath-conv = { path = \"../..\"")),
        "no path dependency on the crate: {dependencies:?}"
    );
    let root_manifest = read(&root().join("Cargo.toml"))?;
    for (ours, theirs) in [
        ("[workspace.lints.rust]", "[workspace.lints.rust]"),
        ("[workspace.lints.clippy]", "[workspace.lints.clippy]"),
    ] {
        let copy = table(&manifest, ours);
        assert!(!copy.is_empty(), "{ours} is empty");
        assert_eq!(
            copy,
            table(&root_manifest, theirs),
            "{ours} differs from {theirs}"
        );
    }
    assert!(
        package().join("Cargo.lock").is_file(),
        "the package has no Cargo.lock"
    );
    Ok(())
}

// Given the source tree, when the pyo3 package source is searched, then it contains no `unsafe`
// block and no numpy dependency.
#[test]
fn no_unsafe_and_no_numpy() -> Outcome {
    let mut sources = Vec::new();
    for entry in fs::read_dir(package().join("src"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "rs") {
            sources.push(path);
        }
    }
    assert!(!sources.is_empty(), "no source file");
    for path in sources {
        let text = read(&path)?;
        for word in ["unsafe {", "unsafe fn", "unsafe impl", "unsafe extern"] {
            assert!(!text.contains(word), "{} holds `{word}`", path.display());
        }
        assert!(text.contains("#![forbid(unsafe_code)]") || !path.ends_with("lib.rs"));
    }
    for name in ["Cargo.toml", "Cargo.lock"] {
        let text = read(&package().join(name))?;
        assert!(!text.to_lowercase().contains("numpy"), "{name} names numpy");
    }
    Ok(())
}

fn python_check(source: &str) -> Outcome {
    let output = Command::new("python3")
        .arg("-c")
        .arg(source)
        .env("PYTHONPATH", root().join("python"))
        .current_dir(root())
        .output()?;
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    Ok(())
}

// Given the authoritative header, when exports are checked, then none is silently omitted.
#[test]
fn python_header_coverage() -> Outcome {
    python_check(r#"
import re
from pathlib import Path
import pyrmathconv as rc
from pyrmathconv import _native
names = set(re.findall(r'int32_t rm_conv_(\w+)\(', Path('capi/include/ricemath_conv.h').read_text()))
assert names - {'error_kind'} <= set(rc.__all__), names - set(rc.__all__)
for name in ('exact_scratch_len', 'output_len_3d', 'u_work_len', 'u3_work_len'):
    assert callable(getattr(rc, name))
assert rc.exact_scratch_len(2, 2) > 0
assert rc.output_len_3d((1, 2, 2), (1, 1, 1), 0) == 4
assert rc.u3_work_len((1, 2, 2), (1, 1, 1), 0) > 0
assert rc.u_work_len(2, 2, 0) > 0
"#)
}

// Given independent errors, when all uncertainty adapters run, then value bits and zeros agree.
#[test]
fn python_uncertainty_parity() -> Outcome {
    python_check(r#"
import array
import pyrmathconv as rc
from pyrmathconv._transforms import LINEAR, NONLINEAR
for suffix, code in (('', 'd'), ('_f32', 'f')):
    for name in (*LINEAR, *NONLINEAR):
        fn = getattr(rc, name + suffix)
        x, k = [1., 2., 3., 1.], [1., .25]
        args = dict(k=k)
        args['y' if name in NONLINEAR else 'x'] = x
        if name in LINEAR and not name.startswith('circular'):
            args['mode'] = 0
        if name == 'convolve_3d':
            args.update(shape=[1,1,4], k_shape=[1,1,2])
        if name == 'wiener_deconvolve': args['snr'] = 10.
        if name == 'wiener_deconvolve_nsr': args['nsr'] = [.1] * len(args['y'])
        if name == 'tikhonov_gcv': args['lambda_'] = .1
        if name.startswith(('fft', 'oa')) or name in NONLINEAR:
            args['scratch'] = array.array(code, [0.]) * 64
        if name != 'tikhonov_gcv':
            n = 5 if name in LINEAR and not name.startswith('circular') else 4
            args['out'] = array.array(code, [0.]) * n
        result = fn(**args)
        bits = args['out'].tobytes() if 'out' in args else array.array(code,[result]).tobytes()
        measured, sd = fn(**args, std_dev=.01)
        assert array.array(code,[result]).tobytes() == array.array(code,[measured]).tobytes(), name
        assert bits == (args['out'].tobytes() if 'out' in args else array.array(code,[measured]).tobytes()), name
        assert all(v >= 0 for v in (sd if isinstance(sd,list) else [sd]))
        _, zero = fn(**args, std_dev=0.)
        assert all(v == 0 for v in (zero if isinstance(zero,list) else [zero])), name
        fn(**args, std_dev=[.01] * len(x))
"#)
}

// Given malformed uncertainties, when called, then errors name std_dev before output writes.
#[test]
fn python_invalid_uncertainty() -> Outcome {
    python_check(r#"
import array
import pyrmathconv as rc
from pyrmathconv._transforms import LINEAR, NONLINEAR
for name in (*LINEAR, *NONLINEAR):
    args = dict(k=[1.])
    args['y' if name in NONLINEAR else 'x'] = [1.,2.]
    if name in LINEAR and not name.startswith('circular'): args['mode'] = 0
    if name == 'convolve_3d': args.update(shape=[1,1,2], k_shape=[1,1,1])
    if name == 'wiener_deconvolve': args['snr'] = 10.
    if name == 'wiener_deconvolve_nsr': args['nsr'] = [.1] * len(args['y'])
    if name == 'tikhonov_gcv': args['lambda_'] = .1
    if name.startswith(('fft','oa')) or name in NONLINEAR: args['scratch'] = array.array('d',[0.])*32
    if name != 'tikhonov_gcv': args['out'] = array.array('d',[99.])*2
    for bad in (-1., float('nan'), float('inf'), [], [1.,2.,3.]):
        try: getattr(rc,name)(**args, std_dev=bad)
        except ValueError as e: assert 'std_dev' in str(e), (name,e)
        else: raise AssertionError(name)
"#)
}
