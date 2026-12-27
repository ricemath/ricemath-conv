//! The claim "same bits on every platform" leaves out the sign and payload bits of a NaN.

const CLAIM: &str = "same bits on every platform";
const CAVEAT: &str = "sign and payload bits of a NaN are not part of";

const PAGES: [(&str, &str); 7] = [
    ("README.md", include_str!("../README.md")),
    ("CHANGELOG.md", include_str!("../CHANGELOG.md")),
    ("src/lib.rs", include_str!("../src/lib.rs")),
    ("src/float.rs", include_str!("../src/float.rs")),
    ("src/complex.rs", include_str!("../src/complex.rs")),
    ("src/fft.rs", include_str!("../src/fft.rs")),
    (
        "docs/methods/direct.md",
        include_str!("../docs/methods/direct.md"),
    ),
];

// Given a page that makes the claim, when the page is read, then it also says the NaN caveat.
#[test]
fn every_page_with_the_claim_says_the_nan_caveat() {
    for (name, text) in PAGES {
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
