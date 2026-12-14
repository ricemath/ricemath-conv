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

// Given the head, when README.md is read, then the sections come in the planned order.
#[test]
fn sections_come_in_order() {
    let mut end = 0;
    for name in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let found = heading(README, name);
        assert!(found.is_some_and(|position| position >= end), "{name}");
        end = found.unwrap_or_default() + name.len();
    }
    let install = heading(README, "## Install").unwrap_or_default();
    let quick = heading(README, "## Quick start").unwrap_or_default();
    let command = README.find("cargo add ricemath-conv");
    assert!(command.is_some_and(|position| install < position && position < quick));
    assert!(README.contains("ricemath-conv = \"0.1\""));
}

// Given the head, when README.md is read, then the Languages line and the description come before Install.
#[test]
fn languages_line_and_description_come_before_install() {
    let languages = README.find("\n**Languages:** ");
    let install = heading(README, "## Install");
    assert!(languages.is_some_and(|l| install.is_some_and(|i| l < i)));
    assert!(README.contains("This library helps a program work with a list of measurements."));
    assert!(!README.contains("## Other languages"));
}

// Given the head, when README.md is read, then each function has a section with every label.
#[test]
fn each_function_section_has_all_labels() {
    let functions = README
        .split("\n## Functions\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## Errors\n").next())
        .unwrap_or_default();
    let mut count = 0;
    for section in functions.split("\n### `").skip(1) {
        count += 1;
        for label in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            assert!(section.contains(label), "{label}");
        }
        assert!(section.contains("| Name | Type | Unit | Meaning | Limits |"));
    }
    assert!(count >= 50, "{count}");
}

// Given the head, when README.md is read, then it has dated release notes and the footer.
#[test]
fn release_notes_and_footer_are_present() {
    assert!(README.contains("**0.1.1 \u{2014} 2026-12-08**"));
    assert!(README.contains("**0.1.0 \u{2014} 2026-12-07**"));
    assert!(README.contains("CHANGELOG.md"));
    assert!(README.contains("issues"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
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
        "not yet published",
        "Other languages",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "{text}");
    }
}
