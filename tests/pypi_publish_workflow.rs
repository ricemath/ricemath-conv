//! Proves the `PyPI` publish workflow rules of the owner row CONV-PYPI-PUBLISH-JOB in plain Rust.
//! Feature (Given / When / Then) and scenario names are kept in the test names below.
//! This project has no Python tests, so these criteria are proved here, not with pytest-bdd.

use std::fs;
use std::path::PathBuf;

fn read(rel: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

/// Every `uses:` value of a workflow text, without the local reusable-workflow call.
fn remote_uses(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            line.split_once("uses:")
                .map(|(_, rest)| rest.trim().to_string())
        })
        .filter(|value| !value.starts_with("./"))
        .collect()
}

fn is_pinned(value: &str) -> bool {
    match value.split_once('@') {
        Some((_, rest)) => {
            let sha: String = rest.chars().take_while(|c| !c.is_whitespace()).collect();
            sha.len() == 40
                && sha
                    .chars()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        }
        None => false,
    }
}

#[test]
fn publish_workflow_is_tag_gated_and_wheels_workflow_stays_build_only() {
    // Given the head, when the two workflow files are read.
    let wheels = read(".github/workflows/wheels.yml");
    let publish = read(".github/workflows/pypi-publish.yml");

    // Then wheels.yml triggers on workflow_dispatch and workflow_call only.
    assert!(wheels.contains("\n  workflow_dispatch:"));
    assert!(wheels.contains("\n  workflow_call:"));
    assert!(
        !wheels.contains("\n  push:"),
        "wheels.yml must have no tag trigger"
    );
    let lower = wheels.to_lowercase();
    for word in ["publish", "pypi", "twine", "secrets"] {
        assert!(!lower.contains(word), "wheels.yml contains {word}");
    }

    // And pypi-publish.yml triggers on py-v* tags only.
    assert!(publish.contains(r#"tags: ["py-v*"]"#));
    assert!(!publish.contains(r#"tags: ["v*"]"#));

    // And job build calls wheels.yml without secrets, and publish needs build.
    assert!(publish.contains("uses: ./.github/workflows/wheels.yml"));
    assert!(!publish.contains("secrets:"));
    assert!(publish.contains("\n    needs: build\n"));

    // And publish uses the pypi environment, the project url and the publish action.
    assert!(publish.contains("url: https://pypi.org/p/pyrmathconv"));
    assert!(publish.contains("pypa/gh-action-pypi-publish@"));
    assert!(
        publish.contains("pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086")
    );
    assert!(!publish.contains("aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"));
    assert!(publish.contains("packages-dir: dist"));

    // And the version check strips py-v from the tag and reads python/pyproject.toml.
    assert!(publish.contains("GITHUB_REF_NAME#py-v"));
    assert!(publish.contains("python/pyproject.toml"));
}

#[test]
fn every_remote_action_is_pinned_and_only_publish_has_id_token() {
    // Given the head, when wheels.yml and pypi-publish.yml are read.
    let wheels = read(".github/workflows/wheels.yml");
    let publish = read(".github/workflows/pypi-publish.yml");

    // Then every remote uses: line is pinned to a 40-hex commit.
    for text in [&wheels, &publish] {
        let remotes = remote_uses(text);
        assert_ne!(remotes.len(), 0);
        for value in &remotes {
            assert!(is_pinned(value), "unpinned uses: {value}");
        }
    }

    // And the only id-token permission is in the publish job.
    assert_eq!(publish.matches("id-token: write").count(), 1);
    assert!(!wheels.contains("id-token"));
}

#[test]
fn release_document_names_the_steps_and_the_trusted_publisher_fields() {
    // Given the head, when docs/python-release.md is read.
    let doc = read("docs/python-release.md");

    // Then it names the trusted publisher fields and the workflow and environment.
    for field in [
        "`pyrmathconv`",
        "`ricemath`",
        "`ricemath-conv`",
        "`pypi-publish.yml`",
        "`pypi`",
    ] {
        assert!(doc.contains(field), "release doc lacks {field}");
    }
    assert!(doc.contains("py-v<version>"));
    assert!(doc.contains("python/pyproject.toml"));
}

#[test]
fn pin_check_rejects_a_short_or_uppercase_sha() {
    assert!(is_pinned(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1"
    ));
    assert!(!is_pinned("actions/checkout@v4"));
    assert!(!is_pinned(
        "actions/checkout@3D3C42E5AAC5BA805825DA76410C181273BA90B1 # v7.0.1"
    ));
}
