//! Function-guide contracts, explanation structure and reading links.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn guide() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/pages/functions.md"))
        .unwrap_or_default()
}

fn sections(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.split("\n### ").skip(1).filter_map(|part| {
        let (name, body) = part.split_once('\n')?;
        Some((name, body.split("\n## ").next().unwrap_or_default()))
    })
}

fn paragraph<'a>(body: &'a str, label: &str) -> &'a str {
    body.split_once(label)
        .map(|(_, rest)| rest.trim_start().split("\n\n").next().unwrap_or_default())
        .unwrap_or_default()
}

fn anchor(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
        .collect()
}

// Given every function, when its guide section is read, then its contracts and explanations occur in order.
#[test]
fn preserve_contracts_and_explain_each_result() {
    let text = guide();
    assert!(sections(&text).count() >= 76);
    for (name, body) in sections(&text) {
        let mut remainder = body;
        for label in [
            "**In plain words:**",
            "**More detail:**",
            "**How it fits:**",
            "**Inputs:**",
            "**Result:**",
            "**It fails when:**",
            "**Method:**",
        ] {
            assert!(remainder.contains(label), "{name}: {label}");
            remainder = remainder.split_once(label).map_or("", |(_, rest)| rest);
        }
        let detail = paragraph(body, "**More detail:**");
        let sentences = detail.matches(". ").count() + usize::from(detail.ends_with('.'));
        assert!(
            (2..=6).contains(&sentences),
            "{name}: {sentences} sentences"
        );
        assert!(detail.contains("https://en.wikipedia.org/wiki/"), "{name}");
        assert!(!paragraph(body, "**In plain words:**").is_empty(), "{name}");
    }
}

// Given the function map, when relationships are followed, then each points to another existing function.
#[test]
fn connect_related_functions() {
    let text = guide();
    let names: BTreeSet<_> = sections(&text).map(|(name, _)| anchor(name)).collect();
    for (name, body) in sections(&text) {
        let fits = paragraph(body, "**How it fits:**");
        let sentences = fits.matches(". ").count() + usize::from(fits.ends_with('.'));
        assert!((1..=3).contains(&sentences), "{name}");
        let targets: Vec<_> = fits
            .split("](#")
            .skip(1)
            .filter_map(|rest| rest.split_once(')').map(|(target, _)| target))
            .collect();
        assert!(!targets.is_empty(), "{name}");
        assert!(
            targets.iter().any(|target| *target != anchor(name)),
            "{name}"
        );
        for target in targets {
            assert!(names.contains(target), "{name}: {target}");
        }
    }
}

// Given the complete page, when hover text and reading links are parsed, then definitions and destinations are explicit.
#[test]
fn terminology_and_reading_links_are_well_formed() {
    let text = guide();
    for rest in text.split("<abbr ").skip(1) {
        let (definition, _) = rest.split_once('>').unwrap_or_default();
        assert!(definition.starts_with("title=\""));
        assert!(definition.ends_with(".\""), "{definition}");
        assert!(rest.contains("</abbr>"));
    }
    for rest in text.split("](https://en.wikipedia.org/wiki/").skip(1) {
        let article = rest.split(')').next().unwrap_or_default();
        assert_ne!(article, "");
        assert!(!article.contains(char::is_whitespace));
    }
    for missing_article in ["Generalized_cross-validation", "Zero_padding"] {
        assert!(!text.contains(&format!("https://en.wikipedia.org/wiki/{missing_article}")));
    }
    let glossary = text
        .split_once("## Words to know\n")
        .map_or("", |(_, rest)| {
            rest.split("\n## ").next().unwrap_or_default()
        });
    for term in [
        "variance",
        "standard uncertainty",
        "L-curve",
        "number-theoretic",
        "Chinese remainder",
        "rounding",
    ] {
        assert!(
            glossary.to_lowercase().contains(&term.to_lowercase()),
            "missing term: {term}"
        );
    }
}

// Given the overview, when read in order, then it introduces uses, readers, linked topics and the call map.
#[test]
fn overview_introduces_uses_readers_and_call_order() {
    let text = guide();
    let overview = text.split_once("## In plain words\n").unwrap().1;
    let opening = overview.trim_start().split("\n\n").next().unwrap();
    assert!(opening.matches('.').count() <= 2);
    for label in ["What you can do with it", "Who uses it", "Main topics"] {
        let body = overview.split_once(&format!("**{label}**")).unwrap().1;
        let bullets = body.trim_start().split("\n\n").next().unwrap();
        assert!(bullets.lines().all(|line| line.starts_with("- ")));
        if label == "Main topics" {
            assert!(
                bullets
                    .lines()
                    .all(|line| line.contains("https://en.wikipedia.org/wiki/"))
            );
        }
    }
    let map = text
        .split_once("## How the parts fit together\n")
        .unwrap()
        .1;
    assert!(map.contains("output_len"));
    assert!(map.contains("choose_method"));
    assert!(map.contains("process"));
}

// Given the guide drawings, when inspected, then each is small, described, referenced and passive.
#[test]
fn drawings_are_described_and_passive() {
    let text = guide();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/images");
    let mut count = 0;
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "svg") {
            continue;
        }
        count += 1;
        let svg = fs::read_to_string(&path).unwrap();
        assert!(svg.len() <= 40 * 1024);
        assert!(svg.contains("<title>") && svg.contains("</title>"));
        assert!(svg.contains("<desc>") && svg.contains("</desc>"));
        let lower = svg.to_lowercase();
        assert!(!lower.contains("<script"));
        assert!(!lower.contains("<!entity") && !lower.contains("<!doctype"));
        for tag in lower.split('<').skip(1) {
            let attributes = tag.split('>').next().unwrap();
            for attribute in attributes.split_whitespace().skip(1) {
                let name = attribute.split('=').next().unwrap();
                assert!(!name.starts_with("on"), "{}: {name}", path.display());
            }
            for reference in attributes.split("href=").skip(1) {
                assert!(reference.starts_with("\"#") || reference.starts_with("'#"));
            }
        }
        let filename = path.file_name().unwrap().to_str().unwrap();
        let reference = format!("](../images/{filename})");
        let before = text.split_once(&reference).unwrap().0;
        let alt = before.rsplit_once("![").unwrap().1;
        assert!(alt.len() >= 20 && !alt.contains('\n'));
    }
    assert!(count >= 2);
}
