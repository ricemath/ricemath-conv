//! Contracts for approachable public Rust documentation.

use std::fs;
use std::path::Path;

// Given public functions, when their rustdoc is read, then introductions explain use and relationships.
#[test]
fn public_functions_explain_use_and_link_related_calls() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut count = 0;
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        let mut docs = String::new();
        let mut attributes = false;
        for line in source.lines() {
            let line = line.trim();
            if let Some(doc) = line.strip_prefix("///") {
                docs.push_str(doc.trim_start());
                docs.push('\n');
                continue;
            }
            if line.starts_with("#[") {
                attributes = !line.ends_with(']');
                continue;
            }
            if attributes {
                attributes = !line.ends_with(']');
                continue;
            }
            let public = line.starts_with("pub fn ") || line.starts_with("pub const fn ");
            let trait_method = matches!(
                path.file_stem().and_then(|s| s.to_str()),
                Some("float" | "sample")
            ) && line.starts_with("fn ")
                && line.ends_with(';');
            if public || trait_method {
                count += 1;
                let intro = docs.split("\n\n").next().unwrap_or_default();
                assert!(
                    intro.replace('\n', " ").contains(". "),
                    "{}: {line}: plain introduction",
                    path.display()
                );
                let fits = docs.split_once("# How it fits\n").map_or("", |(_, rest)| {
                    rest.split("\n\n").next().unwrap_or_default()
                });
                assert!(
                    fits.contains("[`"),
                    "{}: {line}: related call",
                    path.display()
                );
                assert!(
                    fits.contains("https://en.wikipedia.org/wiki/"),
                    "{}: {line}: reading link",
                    path.display()
                );
            }
            docs.clear();
        }
    }
    assert_eq!(count, 76, "update coverage when the public API changes");
}
