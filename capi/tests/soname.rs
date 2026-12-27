//! Linux: the shared library carries its short SONAME, and a program linked with its full path
//! records only the short name, so it does not look for the build folder when it starts.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_conv_capi.so";

/// The folder of the profile that holds this test binary (target/debug or target/release).
/// The test binary may sit below it in a build folder, so walk up to the first `debug` or `release`.
fn profile_dir() -> PathBuf {
    let exe = std::env::current_exe().expect("test binary path");
    exe.ancestors()
        .find(|p| {
            p.file_name()
                .is_some_and(|n| n == "debug" || n == "release")
        })
        .expect("profile folder")
        .to_path_buf()
}

/// Builds the shared library into the profile folder of this test and returns its path.
fn shared_library() -> PathBuf {
    let profile = profile_dir();
    let target = profile.parent().expect("target folder").to_path_buf();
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
    let status = build.status().expect("cargo build runs");
    assert!(status.success(), "cargo build of the shared library failed");
    let lib = profile.join(SHORT_NAME);
    assert!(lib.exists(), "missing {}", lib.display());
    lib
}

/// The entries of one kind (`NEEDED` or `SONAME`) in the dynamic section of a file.
fn dynamic_entries(file: &Path, kind: &str) -> Vec<String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(file)
        .output()
        .expect("readelf runs");
    assert!(
        out.status.success(),
        "readelf -d failed on {}",
        file.display()
    );
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines()
        .filter(|line| line.contains(&format!("({kind})")))
        .filter_map(|line| {
            let start = line.find('[')? + 1;
            let end = line[start..].find(']')? + start;
            Some(line[start..end].to_string())
        })
        .collect()
}

#[test]
fn soname_is_the_short_library_name() {
    let lib = shared_library();
    let soname = dynamic_entries(&lib, "SONAME");
    assert_eq!(soname, vec![SHORT_NAME.to_string()]);
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() {
    let lib = shared_library();
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let out_dir = profile_dir();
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
        .expect("cc runs");
    assert!(status.success(), "linking the smoke program failed");
    let needed = dynamic_entries(&program, "NEEDED");
    assert!(
        needed.iter().any(|name| name == SHORT_NAME),
        "NEEDED is {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED names a folder: {needed:?}"
    );
}
