//! Regression checks for the lint standard checker, run by the Rust gate.

use std::process::Command;

#[test]
fn given_reason_strings_when_counting_exceptions_then_only_lint_names_count() {
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"
import runpy

checker = runpy.run_path('tools/lint/check_lints.py')
source = '''#[expect(dead_code, reason = "mention allow(unused) and expect(other)")]
fn probe() {}
'''
faults = []
count = checker['rust_exceptions'](source, 'src/probe.rs', faults)
assert not faults, faults
assert count == 1, count
source = '''#[cfg_attr(test, expect(dead_code, unused_imports, reason = "because (details)"))]'''
faults = []
assert checker['rust_exceptions'](source, 'src/probe.rs', faults) == 2
assert not faults, faults
"#,
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let Ok(output) = output else {
        println!("SKIP: python3 cannot start");
        return;
    };
    assert!(
        output.status.success(),
        "checker regression failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn given_valid_repository_when_checker_self_test_runs_then_mutations_are_rejected() {
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let Ok(output) = output else {
        println!("SKIP: python3 cannot start");
        return;
    };
    assert!(
        output.status.success(),
        "checker self-test failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint standard v1: ok,"));
}
