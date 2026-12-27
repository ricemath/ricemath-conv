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

#[test]
fn extra_jobs_build_the_source_package_and_free_threaded_wheels() {
    // Given the head, when wheels.yml is read, then it has the jobs sdist and freethreaded.
    let wheels = read(".github/workflows/wheels.yml");
    let (build, publish) = split_publish_job(&wheels);
    assert!(build.contains("\n  sdist:\n"));
    assert!(build.contains("\n  freethreaded:\n"));

    // And their artifacts start with extra-, and publish takes only wheels-*.
    assert!(build.contains("name: extra-sdist\n"));
    assert!(build.contains("name: extra-freethreaded-${{ matrix.python }}-${{ matrix.os }}\n"));
    assert!(publish.contains("pattern: wheels-*\n"));
    assert!(!publish.contains("extra-"));

    // And the sdist job builds no C library, and checks the install with the script.
    let sdist = build.split_once("\n  sdist:\n").expect("no sdist job").1;
    let sdist = sdist.split_once("\n  freethreaded:\n").expect("no job").0;
    assert!(!sdist.contains("-p \"$LIB_CAPI_PACKAGE\""));
    assert!(!sdist.contains("_lib"));
    assert!(sdist.contains("tools/python/sdist_install_check.sh sdist-out"));

    // And the free-threaded job runs for a manual run or a tag that ends with .0.0 only.
    let free = build.split_once("\n  freethreaded:\n").expect("no job").1;
    assert!(free.contains("endsWith(github.ref, '.0.0')"));
    assert!(free.contains("fail-fast: false"));
    assert!(free.contains("python: [\"3.14t\"]"));
    assert!(free.contains("--no-default-features --features free-threaded"));
    assert!(free.contains("assert not sys._is_gil_enabled()"));
    assert!(free.contains("test_threads_four.py"));
}

#[test]
fn pyo3_manifest_has_the_abi3_default_and_free_threaded_features() {
    // Given python/pyo3/Cargo.toml, then abi3 is the default and free-threaded is a feature.
    let manifest = read("python/pyo3/Cargo.toml");
    assert!(manifest.contains("default = [\"abi3\"]"));
    assert!(manifest.contains("abi3 = [\"pyo3/abi3-py311\"]"));
    assert!(manifest.contains("free-threaded = []"));
    assert!(manifest.contains("ricemath-conv-capi = { path = \"../../capi\" }"));
    let lib = read("python/pyo3/src/lib.rs");
    assert!(lib.contains("pymodule(name = \"_native_pyo3\", gil_used = false)"));
}

#[test]
fn sdist_workflow_uses_the_shared_script_and_never_calls_maturin_directly() {
    // Given each workflow, when its job text is read, then no job builds an sdist directly.
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    for entry in fs::read_dir(dir).expect("cannot read workflow folder") {
        let path = entry.expect("cannot read workflow entry").path();
        if path.extension().is_some_and(|ext| ext == "yml") {
            let text = fs::read_to_string(&path).expect("cannot read workflow");
            assert!(
                !text.contains("maturin sdist"),
                "direct sdist call in {}",
                path.display()
            );
        }
    }
    let wheels = read(".github/workflows/wheels.yml");
    let sdist = wheels
        .split_once("\n  sdist:\n")
        .expect("no sdist job")
        .1
        .split_once("\n  freethreaded:\n")
        .expect("no following job")
        .0;
    assert!(sdist.contains("bash tools/python/build_sdist.sh sdist-out"));
    assert!(!sdist.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"));
}

#[test]
fn sdist_script_stages_and_restores_all_three_licence_copies() {
    // Given the script, when its implementation is read, then it stages every copied licence
    // and installs an EXIT trap before invoking maturin.
    let script = read("tools/python/build_sdist.sh");
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        assert!(script.contains(name), "script omits {name}");
    }
    assert!(script.contains("trap restore EXIT"));
    assert!(script.contains("\"${MATURIN:-maturin}\" sdist --out "));
}
