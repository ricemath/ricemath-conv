//! The claim "same bits on every platform" leaves out the sign and payload bits of a NaN.

const CLAIM: &str = "same bits on every platform";
const CAVEAT: &str = "sign and payload bits of a NaN are not part of";

const PAGES: [(&str, &str); 6] = [
    ("README.md", include_str!("../README.md")),
    ("CHANGELOG.md", include_str!("../CHANGELOG.md")),
    ("src/lib.rs", include_str!("../src/lib.rs")),
    ("src/float.rs", include_str!("../src/float.rs")),
    ("src/complex.rs", include_str!("../src/complex.rs")),
    ("src/fft.rs", include_str!("../src/fft.rs")),
];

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
