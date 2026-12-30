//! Contract for the review gate that leaves out the steps of the languages a change does not touch.

use std::path::Path;
use std::process::Command;

// Given tools/gate_scope.py, when its self-test runs, then it exits 0 and the gate rules hold.
#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools").join("gate_scope.py");
    if !script.is_file() {
        println!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let python = match Command::new("python3").arg("--version").output() {
        Ok(out) if out.status.success() => "python3",
        _ => {
            println!("skipped: python3 is not installed");
            return;
        }
    };
    let out = Command::new(python)
        .current_dir(root)
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .output()
        .expect("run gate_scope self-test");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
