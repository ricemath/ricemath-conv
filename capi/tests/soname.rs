//! Linux: the shared library carries its short SONAME, and a program linked with its full path
//! records only the short name, so it does not look for the build folder when it starts.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_conv_capi.so";

/// The folder of the profile that holds this test binary (target/debug or target/release).
/// The test binary may sit below it in a build folder, so walk up to the first `debug` or `release`.
fn profile_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("test binary path: {e}"))?;
    exe.ancestors()
        .find(|p| {
            p.file_name()
                .is_some_and(|n| n == "debug" || n == "release")
        })
        .map(Path::to_path_buf)
        .ok_or_else(|| "profile folder not found".to_string())
}

/// Builds the shared library into the profile folder of this test and returns its path.
fn shared_library() -> Result<PathBuf, String> {
    let profile = profile_dir()?;
    let target = profile
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "target folder not found".to_string())?;
    let cargo = env!("CARGO");
    let mut build = Command::new(cargo);
    build.env("CARGO_TARGET_DIR", &target).args([
        "build",
        "--offline",
        "--locked",
        "-p",
        "ricemath-conv-capi",
        "--lib",
    ]);
    if profile.file_name().is_some_and(|n| n == "release") {
        build.arg("--release");
    }
    let status = build
        .status()
        .map_err(|e| format!("cargo build runs: {e}"))?;
    if !status.success() {
        return Err("cargo build of the shared library failed".to_string());
    }
    let lib = profile.join(SHORT_NAME);
    if !lib.exists() {
        return Err(format!("missing {}", lib.display()));
    }
    Ok(lib)
}

/// The entries of one kind (`NEEDED` or `SONAME`) in the dynamic section of a file.
fn dynamic_entries(file: &Path, kind: &str) -> Result<Vec<String>, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(file)
        .output()
        .map_err(|e| format!("readelf runs: {e}"))?;
    if !out.status.success() {
        return Err(format!("readelf -d failed on {}", file.display()));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(text
        .lines()
        .filter(|line| line.contains(&format!("({kind})")))
        .filter_map(|line| {
            let start = line.find('[')? + 1;
            let end = line[start..].find(']')? + start;
            Some(line[start..end].to_string())
        })
        .collect())
}

#[test]
fn soname_is_the_short_library_name() -> Result<(), String> {
    let lib = shared_library()?;
    let soname = dynamic_entries(&lib, "SONAME")?;
    assert_eq!(soname, vec![SHORT_NAME.to_string()]);
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() -> Result<(), String> {
    let lib = shared_library()?;
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let out_dir = profile_dir()?;
    let program = out_dir.join("soname-check-link");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(manifest.join("include"))
        .arg(manifest.join("tests").join("smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&program)
        .status()
        .map_err(|e| format!("cc runs: {e}"))?;
    if !status.success() {
        return Err("linking the smoke program failed".to_string());
    }
    let needed = dynamic_entries(&program, "NEEDED")?;
    assert!(
        needed.iter().any(|name| name == SHORT_NAME),
        "NEEDED is {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED names a folder: {needed:?}"
    );
    Ok(())
}
