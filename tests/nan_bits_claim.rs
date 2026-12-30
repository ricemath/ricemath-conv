//! The claim "same bits on every platform" leaves out the sign and payload bits of a NaN.

const CLAIM: &str = "same bits on every platform";
const CAVEAT: &str = "sign and payload bits of a NaN are not part of";

const PAGES: [(&str, &str); 5] = [
    ("README.md", include_str!("../README.md")),
    ("src/lib.rs", include_str!("../src/lib.rs")),
    ("src/float.rs", include_str!("../src/float.rs")),
    ("src/complex.rs", include_str!("../src/complex.rs")),
    ("src/fft.rs", include_str!("../src/fft.rs")),
];

// The change log is joined from its parts: its text comes from the tool at run time. A package
// build has no tool, and the check of the change log is skipped there.
fn changelog_page() -> Vec<(String, String)> {
    let root = env!("CARGO_MANIFEST_DIR");
    if !std::path::Path::new(root).join("tools/parts.py").is_file() {
        return Vec::new();
    }
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "CHANGELOG.md"])
        .current_dir(root)
        .output()
        .expect("python3 runs tools/parts.py");
    assert!(
        out.status.success(),
        "tools/parts.py --show CHANGELOG.md failed"
    );
    vec![(
        "CHANGELOG.md".to_string(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )]
}

// The repository's docs folder is not in the crates.io package, so the docs page is read at run
// time, and the check is skipped when the folder is absent (a package build has no docs).
fn docs_pages() -> Vec<(String, String)> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/docs");
    if !std::path::Path::new(root).is_dir() {
        return Vec::new();
    }
    let path = format!("{root}/methods/direct.md");
    let text = std::fs::read_to_string(&path).expect("docs/methods/direct.md is readable");
    vec![("docs/methods/direct.md".to_string(), text)]
}

// Given a page that makes the claim, when the page is read, then it also says the NaN caveat.
#[test]
fn every_page_with_the_claim_says_the_nan_caveat() {
    let mut pages: Vec<(String, String)> = PAGES
        .iter()
        .map(|(n, t)| (n.to_string(), t.to_string()))
        .collect();
    pages.extend(changelog_page());
    pages.extend(docs_pages());
    for (name, text) in pages {
        if text.contains(CLAIM) {
            assert!(
                text.contains(CAVEAT),
                "{name} makes the claim without the NaN caveat"
            );
        }
    }
}

// Given the README, when it is read, then the claim and the caveat are both present.
#[test]
fn readme_states_the_claim_and_the_caveat() {
    let readme = PAGES[0].1;
    assert!(readme.contains("Same bits on every platform for numbers, zeros and infinities"));
    assert!(readme.contains("Whether a result is NaN is the same on every platform"));
    assert!(readme.contains(CAVEAT));
}
