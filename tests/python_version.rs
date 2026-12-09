//! The gate check `tools/check_python_version.sh` fails when the Python version differs from the crate.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn run(cargo: &str, py: &str, tag: &str) -> bool {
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

#[test]
fn equal_versions_pass() {
    assert!(run("0.1.1", "0.1.1", "eq"));
}

#[test]
fn different_versions_fail() {
    assert!(!run("0.1.1", "0.1.0", "ne"));
}

#[test]
fn repository_versions_agree_and_are_0_1_1() {
    let root = fs::read_to_string("Cargo.toml").unwrap();
    assert!(root.contains("version = \"0.1.1\""));
    assert!(root.contains("publish = false"));
    let py = fs::read_to_string("python/pyproject.toml").unwrap();
    assert!(py.contains("version = \"0.1.1\""));
    assert!(
        Command::new("bash")
            .arg("tools/check_python_version.sh")
            .status()
            .unwrap()
            .success()
    );
}
