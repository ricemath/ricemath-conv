//! Contract for tools/lint.sh: it lints only the languages that a branch changed, names the language
//! of a finding, and fails on a finding. The test uses a temporary git repository and its own small
//! PATH with fake linters, so it needs no real linter.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, text).expect("write");
}

fn fake_tool(bin: &Path, name: &str, body: &str) {
    let path = bin.join(name);
    write(&path, &format!("#!/bin/sh\n{body}\n"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod");
    }
}

fn run(repo: &Path, bin: &Path, args: &[&str]) -> Output {
    let system = "/usr/bin:/bin";
    Command::new("/bin/sh")
        .current_dir(repo)
        .env("PATH", format!("{}:{system}", bin.display()))
        .env("HOME", repo)
        .arg("tools/lint.sh")
        .args(args)
        .output()
        .expect("run lint.sh")
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn setup(name: &str) -> Option<(PathBuf, PathBuf)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools").join("lint.sh");
    if !root.join("tools").is_dir() {
        println!("skipped: tools/ is not in this package");
        return None;
    }
    assert!(script.is_file(), "tools/lint.sh is missing");
    if Command::new("git").arg("--version").output().is_err() {
        println!("skipped: git is not installed");
        return None;
    }
    let repo = std::env::temp_dir().join(format!("lint_script_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&repo);
    fs::create_dir_all(&repo).expect("mkdir repo");
    write(
        &repo.join("tools/lint.sh"),
        &fs::read_to_string(&script).expect("read script"),
    );
    write(&repo.join("go/main.go"), "package main\n");
    write(&repo.join("r/R/a.R"), "a <- 1\n");
    let bin = repo.join("fakebin");
    // The fake go fails when the file go/bad.go exists: this is the finding.
    fake_tool(&bin, "gofmt", "exit 0");
    fake_tool(&bin, "go", "[ ! -e bad.go ]");
    fake_tool(&bin, "golangci-lint", "exit 0");
    fake_tool(&bin, "Rscript", "exit 0");
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "tools", "go", "r"]);
    git(&repo, &["commit", "-q", "-m", "start"]);
    git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Some((repo, bin))
}

// Given a clean branch, when the script runs with no argument, then it names no language.
#[test]
fn clean_branch_lints_no_language() {
    let Some((repo, bin)) = setup("clean") else {
        return;
    };
    let out = run(&repo, &bin, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("lint:"), "{}", text(&out));
    let _ = fs::remove_dir_all(&repo);
}

// Given a new file that is not in git, when the script runs, then it lints only that language.
#[test]
fn new_file_lints_only_its_language() {
    let Some((repo, bin)) = setup("new") else {
        return;
    };
    write(&repo.join("go/new.go"), "package main\n");
    let out = run(&repo, &bin, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("lint: go is done"), "{}", text(&out));
    assert!(!text(&out).contains("lint: r "), "{}", text(&out));
    let _ = fs::remove_dir_all(&repo);
}

// Given a finding, when the script runs, then it exits 1 and names the language.
#[test]
fn finding_exits_one_and_names_language() {
    let Some((repo, bin)) = setup("finding") else {
        return;
    };
    write(&repo.join("go/bad.go"), "package main\n");
    let out = run(&repo, &bin, &["--all"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: go has findings"),
        "{}",
        text(&out)
    );
    let _ = fs::remove_dir_all(&repo);
}

// Given a tool that is not installed, when the script needs it, then it fails.
#[test]
fn missing_tool_fails() {
    let Some((repo, bin)) = setup("missing") else {
        return;
    };
    fs::remove_file(bin.join("golangci-lint")).expect("remove tool");
    let out = run(&repo, &bin, &["go"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: go has findings"),
        "{}",
        text(&out)
    );
    let _ = fs::remove_dir_all(&repo);
}
