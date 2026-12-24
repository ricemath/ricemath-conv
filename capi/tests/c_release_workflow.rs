//! Checks of `.github/workflows/c-release.yml` and the prebuilt archive section of `docs/c-api.md`.
const WORKFLOW: &str = include_str!("../../.github/workflows/c-release.yml");
const DOC: &str = include_str!("../../docs/c-api.md");
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

/// Returns the first problem found in a workflow text, or `None`.
fn problem(text: &str, doc: &str) -> Option<String> {
    for want in [
        "'v*'",
        "'c-v*'",
        "workflow_dispatch:",
        "SHA256SUMS.txt",
        "contents: read",
    ] {
        if !text.contains(want) {
            return Some(format!("missing {want}"));
        }
    }
    for target in TARGETS {
        if !text.contains(target) {
            return Some(format!("missing target {target}"));
        }
    }
    for line in text.lines() {
        let t = line.trim_start().trim_start_matches("- ");
        if let Some(rest) = t.strip_prefix("uses:") {
            let spec = rest.split_whitespace().next().unwrap_or("");
            let sha = spec.rsplit('@').next().unwrap_or("");
            if !spec.contains('@') || sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit())
            {
                return Some(format!("unpinned action: {spec}"));
            }
        }
    }
    let Some(release) = text.split("\n  release:").nth(1) else {
        return Some("no release job".to_string());
    };
    let gate = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .unwrap_or("");
    if !gate.contains("github.event_name == 'push'") || gate.contains("workflow_dispatch") {
        return Some("release job is not gated on push".to_string());
    }
    for want in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-conv/releases",
    ] {
        if !doc.contains(want) {
            return Some(format!("doc missing {want}"));
        }
    }
    None
}

#[test]
fn workflow_and_doc_pass() {
    assert_eq!(problem(WORKFLOW, DOC), None);
}

#[test]
fn removed_pin_fails() {
    let bad = WORKFLOW.replacen(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
        1,
    );
    assert!(problem(&bad, DOC).is_some());
}

#[test]
fn release_open_to_dispatch_fails() {
    let bad = WORKFLOW.replacen(
        "if: github.event_name == 'push'",
        "if: github.event_name == 'workflow_dispatch' || true",
        1,
    );
    assert!(problem(&bad, DOC).is_some());
}

#[test]
fn doc_section_missing_fails() {
    assert!(problem(WORKFLOW, "").is_some());
}

/// Returns the matrix text of the job `build`.
fn matrix(text: &str) -> &str {
    let from = text.find("        include:\n").expect("matrix");
    let to = text.find("    runs-on:").expect("runs-on");
    &text[from..to]
}

#[test]
fn matrix_has_ten_entries() {
    let entries: Vec<&str> = matrix(WORKFLOW)
        .split("          - target: ")
        .skip(1)
        .collect();
    assert_eq!(entries.len(), 10);
    let count = |level: &str| {
        entries
            .iter()
            .filter(|e| e.contains(&format!("level: {level}\n")))
            .count()
    };
    assert_eq!(count("baseline"), 6);
    assert_eq!(count("x86-64-v3"), 2);
    assert_eq!(count("x86-64-v4"), 2);
    let windows_arm = entries
        .iter()
        .find(|e| e.starts_with("aarch64-pc-windows-msvc"))
        .expect("windows arm entry");
    for want in [
        "os: windows-11-arm",
        "shared: dll",
        "static: lib",
        "level: baseline",
    ] {
        assert!(windows_arm.contains(want), "{want}");
    }
    for entry in entries.iter().filter(|e| !e.contains("level: baseline")) {
        assert!(
            entry.starts_with("x86_64-unknown-linux-gnu")
                || entry.starts_with("x86_64-pc-windows-msvc")
        );
    }
}

#[test]
fn level_builds_have_flags_replay_and_count() {
    assert!(WORKFLOW.contains("RUSTFLAGS=\"-C target-cpu=$LEVEL -C target-feature=-fma\""));
    assert!(!WORKFLOW.contains("target-cpu=native"));
    assert!(WORKFLOW.contains("built and not run"));
    assert!(WORKFLOW.contains("tests/c-archives/cpu.rs"));
    assert!(WORKFLOW.contains("--example \"$LIB_REPLAY_EXAMPLE\""));
    assert!(WORKFLOW.contains("tests/test_replay.py -k test_fixture_rows_replay"));
    assert!(WORKFLOW.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(!WORKFLOW.contains("-eq 5"));
    assert!(WORKFLOW.contains("shopt -s nullglob"));
    assert!(WORKFLOW.contains("-arch=$arch -host_arch=$arch"));
    assert!(WORKFLOW.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(!WORKFLOW.contains("-arch=x64"));
    assert!(WORKFLOW.contains("c-archive-${{ matrix.target }}-${{ matrix.level }}"));
}

#[test]
fn doc_table_lists_normal_archive_first() {
    let from = DOC.find("## Prebuilt archives").expect("section");
    let table: Vec<&str> = DOC[from..]
        .lines()
        .filter(|l| l.starts_with("| `ricemath-conv-capi-"))
        .collect();
    assert_eq!(table.len(), 10);
    assert!(table[0].contains("baseline") && table[0].contains("recommended"));
    assert!(table.iter().filter(|l| l.contains("baseline")).count() == 6);
    assert!(DOC.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}
