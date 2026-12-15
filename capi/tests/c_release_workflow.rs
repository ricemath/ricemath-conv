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
