//! Checks of `.github/workflows/release-ci.yml`: each job tests the unpacked crate package.
const WORKFLOW: &str = include_str!("../../.github/workflows/release-ci.yml");
const CROSS: &str = include_str!("../../.github/cross.toml");

/// Returns the text of one job: from its header to the next job header.
fn job(name: &str) -> &'static str {
    let head = format!("\n  {name}:\n");
    let start = WORKFLOW.find(&head).expect("job present");
    let rest = &WORKFLOW[start + head.len()..];
    let end = if name == "native" {
        rest.find("\n  musl:").unwrap_or(rest.len())
    } else if name == "musl" {
        rest.find("\n  emulated:").unwrap_or(rest.len())
    } else {
        rest.len()
    };
    &rest[..end]
}

#[test]
fn each_job_tests_the_unpacked_package() {
    for name in ["native", "musl", "emulated"] {
        let text = job(name);
        assert!(
            text.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(text.contains("tar -xzf"), "{name}");
        assert!(text.contains("unpacked"), "{name}");
        assert!(text.contains("\"$LIB_CRATE\"-*"), "{name}");
    }
}

#[test]
fn native_and_alpine_check_for_one_crate_file() {
    for name in ["native", "musl"] {
        assert!(
            job(name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    assert!(job("native").contains("cygpath -u \"$pkg_dir\""));
}

#[test]
fn emulated_job_uses_cross_in_the_unpacked_folder() {
    let text = job("emulated");
    assert!(text.contains("cross test --release --target ${{ matrix.target }}"));
    assert!(text.contains("CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml"));
    for target in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ] {
        assert!(CROSS.contains(&format!("[target.{target}]")), "{target}");
    }
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let table = CROSS
            .split(&format!("[target.{target}]"))
            .nth(1)
            .unwrap_or("");
        let table = table.split("[target.").next().unwrap_or("");
        assert!(table.contains("runner = \"native\""), "{target}");
    }
}
