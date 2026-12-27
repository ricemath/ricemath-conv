//! The licence texts of the compiled crates reach each copy: NOTICE, the wheel, the npm package and the C archive.

const NOTICE: &str = include_str!("../NOTICE");
const BUILD_NPM: &str = include_str!("../wasm/build-npm.sh");
const NPM_PACKAGE: &str = include_str!("../wasm/js/package.json");
const C_RELEASE: &str = include_str!("../.github/workflows/c-release.yml");
const WHEELS: &str = include_str!("../.github/workflows/wheels.yml");
const GATE: &str = include_str!("../tools/gate.sh");
const GITIGNORE: &str = include_str!("../.gitignore");

const MARK: &str = "==== Licence texts of the code that compiled packages contain ====";

#[test]
fn notice_has_the_licence_section_and_libm_is_mit_only() {
    // The section is written by tools/third_party_notices.py and holds the libm text.
    assert!(NOTICE.contains(MARK));
    assert!(NOTICE.contains("---- libm 0.2.16 (MIT) ----"));
    assert!(
        NOTICE.contains("libm (Rust crate), the only dependency, MIT (its Cargo.toml says MIT)")
    );
    assert!(!NOTICE.contains("libm (Rust crate), the only dependency, MIT OR Apache-2.0"));
    assert!(!NOTICE.contains("libm 0.2.16 (MIT OR Apache-2.0)"));
}

#[test]
fn gate_runs_the_notice_check_and_checks_the_wheel_copies() {
    assert!(GATE.contains("python3 -I tools/third_party_notices.py --check"));
    assert!(GATE.contains("the wheel's {copy} differs from the root {name}"));
    assert!(GATE.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"));
}

#[test]
fn npm_package_carries_the_notice_and_the_licences() {
    assert!(BUILD_NPM.contains("for f in LICENSE-MIT LICENSE-APACHE NOTICE; do"));
    assert!(NPM_PACKAGE.contains("\"NOTICE\""));
    assert!(NPM_PACKAGE.contains("\"LICENSE-MIT\"") && NPM_PACKAGE.contains("\"LICENSE-APACHE\""));
}

#[test]
fn c_archive_carries_the_notice_and_the_licences() {
    assert!(C_RELEASE.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE \"$package/\""));
}

#[test]
fn wheel_copies_are_listed_and_kept_out_of_git() {
    assert!(WHEELS.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE python/"));
    for copy in [
        "/python/LICENSE-MIT",
        "/python/LICENSE-APACHE",
        "/python/NOTICE",
    ] {
        assert!(
            GITIGNORE.lines().any(|line| line == copy),
            "{copy} not ignored"
        );
    }
}
