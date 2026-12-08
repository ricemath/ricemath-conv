//! README.md is the crate page on crates.io: it must start with a plain description for Rust users.

const README: &str = include_str!("../README.md");

/// Gives the byte position of a heading line, or `None` when the line does not exist.
fn heading(text: &str, name: &str) -> Option<usize> {
    let mut position = 0;
    for line in text.split_inclusive('\n') {
        if line.trim_end() == name {
            return Some(position);
        }
        position += line.len();
    }
    None
}

// Given the head, when README.md is read, then its first line is the crate name heading.
#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-conv"));
}

// Given the head, when README.md is read, then the next paragraph describes the crate.
#[test]
fn introduction_describes_what_the_crate_calculates() {
    let intro = README
        .lines()
        .skip(1)
        .skip_while(|line| line.is_empty())
        .take_while(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(!intro.starts_with('#'), "{intro}");
    for word in ["convolution", "correlation", "deconvolution"] {
        assert!(intro.contains(word), "{word}");
    }
}

// Given the head, when README.md is read, then Install, Example and Citations come in this order.
#[test]
fn install_example_and_citations_come_in_order() {
    let mut end = 0;
    for name in ["## Install", "## Example", "## Citations and licence"] {
        let found = heading(README, name);
        assert!(found.is_some_and(|position| position >= end), "{name}");
        end = found.unwrap_or_default() + name.len();
    }
    let install = heading(README, "## Install").unwrap_or_default();
    let example = heading(README, "## Example").unwrap_or_default();
    let command = README.find("cargo add ricemath-conv");
    assert!(command.is_some_and(|position| install < position && position < example));
    assert!(README.contains("ricemath-conv = \"0.1\""));
}

// Given the head, when README.md is searched, then no text about the work on the repository is left.
#[test]
fn no_factory_or_publish_state_text() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "{text}");
    }
}

// Given the head, when README.md is read, then each language has a header, a status and a link.
#[test]
fn other_languages_follow_the_example_with_status_and_link() {
    let Some(start) = heading(README, "## Other languages") else {
        return;
    };
    assert!(heading(README, "## Example").is_some_and(|example| example < start));
    let section = README[start..].split("\n## ").next().unwrap_or_default();
    let mut end = 0;
    for (name, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let found = heading(section, name);
        assert!(found.is_some_and(|position| position >= end), "{name}");
        let position = found.unwrap_or_default();
        let body = section[position + name.len()..]
            .split("\n### ")
            .next()
            .unwrap_or_default();
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{name}"
        );
        assert!(
            body.contains(&format!("[{document}]({document})")),
            "{name}"
        );
        end = position + name.len();
    }
}
