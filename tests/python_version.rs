//! The gate check `tools/check_python_version.sh` fails when the Python version differs from the crate.

mod tool_present;

use std::fs;
use std::process::Command;

// The check is a shell script, so these tests run on Unix only.
#[cfg(unix)]
fn run(cargo: &str, py: &str, tag: &str) -> bool {
    use std::path::PathBuf;

    let dir: PathBuf = std::env::temp_dir().join(format!("pyver-{}-{tag}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let c = dir.join("Cargo.toml");
    let p = dir.join("pyproject.toml");
    fs::write(
        &c,
        format!("[package]\nname = \"x\"\nversion = \"{cargo}\"\n"),
    )
    .unwrap();
    fs::write(&p, format!("[project]\nname = \"y\"\nversion = \"{py}\"\n")).unwrap();
    let ok = Command::new("bash")
        .arg("tools/check_python_version.sh")
        .arg(&c)
        .arg(&p)
        .status()
        .unwrap()
        .success();
    fs::remove_dir_all(&dir).unwrap();
    ok
}

#[cfg(unix)]
#[test]
fn equal_versions_pass() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    assert!(run("0.1.1", "0.1.1", "eq"));
}

#[cfg(unix)]
#[test]
fn different_versions_fail() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    assert!(!run("0.1.1", "0.1.0", "ne"));
}

// The file reads run first; only the script run needs bash.
#[test]
fn repository_versions_agree_and_are_0_1_2() {
    let root = fs::read_to_string("Cargo.toml").unwrap();
    assert!(root.contains("version = \"0.1.2\""));
    let py = fs::read_to_string("python/pyproject.toml").unwrap();
    assert!(py.contains("version = \"0.1.2\""));
    repository_script_passes();
}

#[cfg(unix)]
fn repository_script_passes() {
    if !tool_present::tool_present("bash", "--version") {
        return;
    }
    assert!(
        Command::new("bash")
            .arg("tools/check_python_version.sh")
            .status()
            .unwrap()
            .success()
    );
}

#[cfg(not(unix))]
fn repository_script_passes() {}
