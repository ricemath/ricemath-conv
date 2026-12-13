//! Proves the `PyPI` publish workflow rules of the owner row CONV-PYPI-PUBLISH-JOB in plain Rust.
//! Feature (Given / When / Then) and scenario names are kept in the test names below.
//! This project has no Python tests, so these criteria are proved here, not with pytest-bdd.

use std::fs;
use std::path::PathBuf;

fn read(rel: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

/// Every `uses:` value of a workflow text.
fn remote_uses(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            line.split_once("uses:")
                .map(|(_, rest)| rest.trim().to_string())
        })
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

/// The workflow text before the publish job, and the publish job (the last job of the file).
fn split_publish_job(text: &str) -> (&str, &str) {
    text.split_once("\n  publish:\n")
        .expect("wheels.yml has no publish job")
}

#[test]
fn wheels_workflow_publishes_only_on_a_py_v_tag() {
    // Given the head, when wheels.yml is read, then it is the only workflow with a publish job.
    let wheels = read(".github/workflows/wheels.yml");
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let publishers: Vec<String> = fs::read_dir(&dir)
        .expect("cannot read the workflow folder")
        .map(|entry| entry.expect("cannot read a folder entry").path())
        .filter(|path| {
            fs::read_to_string(path).is_ok_and(|text| text.contains("gh-action-pypi-publish"))
        })
        .filter_map(|path| Some(path.file_name()?.to_string_lossy().into_owned()))
        .collect();
    assert_eq!(publishers, ["wheels.yml"]);

    // And the triggers are exactly a py-v* tag push and a manual run.
    assert!(wheels.contains(
        "\non:\n  push:\n    tags: [\"py-v*\"]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n"
    ));

    // And the build part does not upload, and no part uses a secret or a token.
    let (build, publish) = split_publish_job(&wheels);
    for word in ["gh-action-pypi-publish", "twine", "environment:"] {
        assert!(!build.contains(word), "the build part contains {word}");
    }
    for word in ["secrets", "password:", "twine"] {
        assert!(!wheels.contains(word), "wheels.yml contains {word}");
    }

    // And publish needs the wheels and runs only for a py-v tag.
    assert!(publish.contains("\n    needs: wheels\n"));
    assert!(publish.contains("\n    if: startsWith(github.ref, 'refs/tags/py-v')\n"));

    // And publish uses the pypi environment, the project url and the publish action.
    assert!(publish.contains(
        "\n    environment:\n      name: pypi\n      url: https://pypi.org/p/pyrmathconv\n"
    ));
    assert!(
        publish.contains("pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086")
    );
    assert!(publish.contains("packages-dir: dist"));

    // And the checkout is before the download, because a checkout empties the folder.
    let checkout = publish.find("actions/checkout@").expect("no checkout");
    let download = publish
        .find("actions/download-artifact@")
        .expect("no download");
    assert!(checkout < download);

    // And the version check strips py-v from the tag and reads python/pyproject.toml.
    assert!(publish.contains("GITHUB_REF_NAME#py-v"));
    assert!(publish.contains("python/pyproject.toml"));
}

#[test]
fn every_action_is_pinned_and_only_publish_has_id_token() {
    // Given the head, when wheels.yml is read.
    let wheels = read(".github/workflows/wheels.yml");

    // Then every uses: line is pinned to a 40-hex commit.
    let uses = remote_uses(&wheels);
    assert_ne!(uses.len(), 0);
    for value in &uses {
        assert!(is_pinned(value), "unpinned uses: {value}");
    }

    // And the only id-token permission is in the publish job.
    let (build, publish) = split_publish_job(&wheels);
    assert_eq!(publish.matches("id-token: write").count(), 1);
    assert!(!build.contains("id-token"));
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
        "`wheels.yml`",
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
