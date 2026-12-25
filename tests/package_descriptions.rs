//! The package descriptions name the groups of functions that the library has, and no others.

const CARGO: &str = include_str!("../Cargo.toml");
const PYTHON: &str = include_str!("../python/pyproject.toml");
const WASM: &str = include_str!("../wasm/js/package.json");

/// Gives the text of the `description` field of a manifest, without its quotes.
fn description(text: &str) -> String {
    let line = text
        .lines()
        .find(|line| line.contains("description"))
        .unwrap_or_default();
    let value = line.split_once(['=', ':']).map_or("", |(_, rest)| rest);
    value.trim().trim_matches(',').trim_matches('"').to_string()
}

/// Gives the keywords of a manifest, one entry per item of the list.
fn keywords(text: &str) -> Vec<String> {
    let line = text
        .lines()
        .find(|line| line.trim_start().starts_with("keywords") || line.contains("\"keywords\""))
        .unwrap_or_default();
    let inside = line
        .split_once('[')
        .map_or("", |(_, rest)| rest)
        .split(']')
        .next()
        .unwrap_or_default();
    inside
        .split(',')
        .map(|item| item.trim().trim_matches('"').to_string())
        .filter(|item| !item.is_empty())
        .collect()
}

// Given the three manifests, when their descriptions are read, then each names the same groups.
#[test]
fn each_description_names_each_group() {
    let groups = [
        "Convolution",
        "correlation",
        "FFT",
        "smoothing",
        "resampling",
        "baseline",
        "peak finding",
        "deconvolution",
    ];
    for (name, text) in [("Cargo", CARGO), ("Python", PYTHON), ("wasm", WASM)] {
        let value = description(text);
        for group in groups {
            assert!(value.contains(group), "{name}: {group}");
        }
    }
}

// Given the three manifests, when their descriptions are read, then none names a missing group.
#[test]
fn no_description_names_a_group_the_package_lacks() {
    for (name, text) in [("Cargo", CARGO), ("Python", PYTHON), ("wasm", WASM)] {
        let value = description(text).to_lowercase();
        for absent in ["one-dimensional", "1-d", "gpu", "simd", "image", "audio"] {
            assert!(!value.contains(absent), "{name}: {absent}");
        }
    }
}

// Given the Cargo manifest, when its description and keywords are read, then the platform limits hold.
#[test]
fn cargo_description_and_keywords_fit_the_limits() {
    let value = description(CARGO);
    assert!(value.len() <= 250, "description: {}", value.len());
    let words = keywords(CARGO);
    assert!((1..=5).contains(&words.len()), "keywords: {}", words.len());
}

// Given the Python and wasm manifests, when their descriptions are read, then each is at most 200 characters.
#[test]
fn python_and_wasm_descriptions_fit_the_limit() {
    for (name, text) in [("Python", PYTHON), ("wasm", WASM)] {
        let value = description(text);
        assert!(value.chars().count() <= 200, "{name}: {}", value.len());
    }
}

// Given the Cargo description, when its words are read, then no build-dependent word appears.
#[test]
fn cargo_description_has_no_default_build_claims() {
    let value = description(CARGO).to_lowercase();
    for word in ["no_std", "no-std", "f32", "alloc"] {
        assert!(!value.contains(word), "{word}");
    }
}
