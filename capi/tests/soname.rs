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

/// Finds the shared library in Cargo's target folders.
fn shared_library() -> Result<PathBuf, String> {
    let profile = profile_dir()?;
    let target = profile
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "target folder not found".to_string())?;
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let configured = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| target.clone());
    let workspace = manifest
        .parent()
        .ok_or_else(|| "workspace folder not found".to_string())?;
    let profile_name = profile
        .file_name()
        .ok_or_else(|| "profile folder has no name".to_string())?;
    let target_name = target
        .file_name()
        .ok_or_else(|| "target folder has no name".to_string())?;
    let candidates = [
        configured.join(profile_name).join(SHORT_NAME),
        configured
            .join(target_name)
            .join(profile_name)
            .join(SHORT_NAME),
        workspace.join("target").join(profile_name).join(SHORT_NAME),
        workspace
            .join("target")
            .join(target_name)
            .join(profile_name)
            .join(SHORT_NAME),
        workspace.join("release").join(SHORT_NAME),
    ];
    if let Some(lib) = candidates.iter().find(|path| path.is_file()) {
        return Ok(lib.to_path_buf());
    }
    let emulated_target = target_name.to_string_lossy().contains('-');
    if cfg!(target_env = "musl") || emulated_target {
        println!("shared library unavailable on musl or emulated target; SONAME checks skipped");
        return Err("shared library unavailable; skip SONAME checks".to_string());
    }
    Err(format!(
        "shared library missing in configured target, target/, and release/ (profile {})",
        target.display()
    ))
}

fn available_library() -> Result<Option<PathBuf>, String> {
    match shared_library() {
        Ok(path) => Ok(Some(path)),
        Err(message) if message.starts_with("shared library unavailable;") => Ok(None),
        Err(message) => Err(message),
    }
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
    let Some(lib) = available_library()? else {
        return Ok(());
    };
    let soname = dynamic_entries(&lib, "SONAME")?;
    assert_eq!(soname, vec![SHORT_NAME.to_string()]);
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() -> Result<(), String> {
    let Some(lib) = available_library()? else {
        return Ok(());
    };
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
