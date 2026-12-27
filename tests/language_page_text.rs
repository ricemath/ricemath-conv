//! User pages keep development details in their final Technical notes section.

fn pages() -> Vec<(&'static str, String)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    // The published crate omits the language bindings and their user pages.
    if !root.join("tools/gate.sh").is_file() {
        return Vec::new();
    }
    [
        ("COBOL", "cobol/README.md"),
        ("Excel XLL", "docs/excel-xll.md"),
        ("Excel", "docs/excel.md"),
        ("Fortran", "fortran/README.md"),
        ("R", "r/README.md"),
    ]
    .into_iter()
    .map(|(name, path)| (name, std::fs::read_to_string(root.join(path)).expect(name)))
    .collect()
}

#[test]
fn given_language_pages_when_reading_instructions_then_work_details_stay_in_notes() {
    for (name, page) in pages() {
        let mut fenced = false;
        let mut technical = false;
        for line in page.lines() {
            if line.starts_with("```") {
                fenced = !fenced;
            }
            if fenced {
                continue;
            }
            if line == "## Technical notes" {
                technical = true;
            }
            if line.starts_with('#') {
                assert!(
                    !line.to_lowercase().contains("(owner steps)"),
                    "{name}: {line}"
                );
            }
            assert!(
                ![
                    "## Status",
                    "## Lint and tests",
                    "## Lint",
                    "## Tests",
                    "## Test"
                ]
                .contains(&line),
                "{name}: {line}"
            );
            if !technical {
                let lower = line.to_lowercase();
                for word in [
                    "the gate",
                    "gate.sh",
                    "gate green",
                    "owner step",
                    "owner check",
                    "the owner",
                    "owner decision",
                    "later task",
                    "later row",
                    "(d54)",
                    "(d55)",
                ] {
                    assert!(!lower.contains(word), "{name}: {line}");
                }
            }
        }
    }
}

#[test]
fn given_language_pages_when_reading_to_the_end_then_notes_and_footer_are_last() {
    for (name, page) in pages() {
        let (_, notes) = page.split_once("\n## Technical notes\n").expect(name);
        assert!(!notes.lines().any(|line| line.starts_with("## ")), "{name}");
        let (_, footer) = notes.split_once("\n---\n").expect(name);
        let (_, tail) = footer.split_once("at your option.").expect(name);
        let mut tail = tail.trim();
        while let Some(comment) = tail.strip_prefix("<!--") {
            tail = comment.split_once("-->").expect(name).1.trim();
        }
        assert!(tail.is_empty(), "{name}: content follows the footer");
    }
}
