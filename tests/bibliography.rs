//! The bibliography checker (`tools/bibliography.py --check`) fails, with the name, on each
//! fault. Each test copies the small sample of `tests/bibliography/sample`, makes one change
//! and runs the checker.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Copies the sample to a new folder named `name`, applies `edits` (file, old, new), runs the
/// checker and returns (success, stderr).
fn run(name: &str, edits: &[(&str, &str, &str)]) -> (bool, String) {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root: PathBuf =
        std::env::temp_dir().join(format!("bib_check_{}_{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    copy_dir(&here.join("tests/bibliography/sample"), &root);
    for (file, old, new) in edits {
        let path = root.join(file);
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(old), "sample lacks {old:?}");
        fs::write(&path, text.replace(old, new)).unwrap();
    }
    let out = Command::new("python3")
        .arg("-I")
        .arg(here.join("tools/bibliography.py"))
        .arg("--root")
        .arg(&root)
        .arg("--check")
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&root);
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn fails_with(name: &str, edits: &[(&str, &str, &str)], expect: &str) {
    let (ok, err) = run(name, edits);
    assert!(!ok, "the check passed");
    assert!(err.contains(expect), "stderr {err:?} lacks {expect:?}");
}

#[test]
fn sample_passes() {
    let (ok, err) = run("ok", &[]);
    assert!(ok, "{err}");
}

#[test]
fn new_public_function_without_entry_fails_with_its_name() {
    fails_with(
        "noentry",
        &[(
            "src/a.rs",
            "pub fn beta(",
            "pub fn newfn(x: u32) -> u32 {\n    x\n}\n\npub fn beta(",
        )],
        "newfn: no entry",
    );
}

#[test]
fn incomplete_function_outside_the_gap_list_fails() {
    fails_with(
        "notgap",
        &[("docs/missing-citations.txt", "beta", "other")],
        "beta: not complete",
    );
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    fails_with(
        "notfirst",
        &[("docs/bibliography/first-gaps.txt", "beta\n", "")],
        "beta: not in first-gaps.txt",
    );
}

#[test]
fn complete_function_in_the_gap_list_fails() {
    fails_with(
        "completegap",
        &[("docs/missing-citations.txt", "beta\t", "alpha\tx\nbeta\t")],
        "alpha: complete function is in the gap list",
    );
}

#[test]
fn name_missing_from_src_fails() {
    fails_with(
        "nosrc",
        &[(
            "docs/bibliography/functions.toml",
            "[\"alpha\"]",
            "[\"ghost\"]\nkind = \"definition\"\nmethod = \"docs/methods/a.md#alpha\"\n\n[\"alpha\"]",
        )],
        "ghost: no such public function",
    );
}

#[test]
fn ref_naming_no_work_fails() {
    fails_with(
        "nowork",
        &[(
            "docs/bibliography/functions.toml",
            "work = \"smith2000\"",
            "work = \"nobody\"",
        )],
        "names no work",
    );
}

#[test]
fn missing_method_heading_fails() {
    fails_with(
        "noheading",
        &[("docs/methods/a.md", "## beta", "## other")],
        "beta: method heading missing",
    );
}

#[test]
fn via_without_via_key_fails() {
    fails_with(
        "novia",
        &[(
            "docs/bibliography/functions.toml",
            "locator = \"missing\", read = \"none\"",
            "locator = \"p. 1\", read = \"via\"",
        )],
        "needs `via`",
    );
}

#[test]
fn direct_ref_without_locator_fails() {
    fails_with(
        "noloc",
        &[(
            "docs/bibliography/functions.toml",
            "read = \"none\"",
            "read = \"direct\"",
        )],
        "needs a locator",
    );
}

#[test]
fn written_file_that_differs_fails() {
    fails_with(
        "differs",
        &[("src/a.rs", "Kind: definition.", "Kind: changed.")],
        "differs; run tools/bibliography.py --write",
    );
}

#[test]
fn made_bibliography_files_are_written_not_compared() {
    let (ok, err) = run(
        "made",
        &[
            ("docs/pages/bibliography.md", "Read state", "Changed state"),
            ("docs/bibliography/works.bib", "@", "% changed\n@"),
        ],
    );
    assert!(ok, "{err}");
}
