//! Regression checks for the lint standard checker, run by the Rust gate.

use std::process::Command;

mod tool_present;

#[test]
fn given_empty_reason_when_counting_exceptions_then_reason_is_rejected() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"
import runpy

checker = runpy.run_path('tools/lint/check_lints.py')
for reason in ['""', '"   "', '"\\t\\n"', 'r""', '"clear later"']:
    source = f'#[expect(dead_code, reason = {reason})]\nfn probe() {{}}\n'
    faults = []
    assert checker['rust_exceptions'](source, 'src/probe.rs', faults) == 1
    assert faults, reason
"#,
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Python standard library is required by the project gate");
    assert!(
        output.status.success(),
        "empty reason was accepted: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn given_reason_strings_when_counting_exceptions_then_only_lint_names_count() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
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
for reason in ['"the public signature has nine arguments"', '"a literal \\\\t is data"',
               '"the intrinsic \\"load\\" requires unsafe"']:
    source = f'#[expect(dead_code, reason = {reason})]\nfn probe() {{}}\n'
    faults = []
    assert checker['rust_exceptions'](source, 'src/probe.rs', faults) == 1
    assert not faults, faults
"#,
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Python standard library is required by the project gate");
    assert!(
        output.status.success(),
        "checker regression failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn given_valid_repository_when_checker_self_test_runs_then_mutations_are_rejected() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Python standard library is required by the project gate");
    assert!(
        output.status.success(),
        "checker self-test failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint standard v1: ok,"));
}
