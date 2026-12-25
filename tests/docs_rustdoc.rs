//! Contracts for approachable public Rust documentation.

mod tool_present;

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
                let fits = docs
                    .split_once("**How it fits:** ")
                    .map_or("", |(_, rest)| {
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
    assert_eq!(count, 115, "update coverage when the public API changes");
}

// Given the reading links, when HTTPS is available, then every destination is an English article.
#[test]
#[ignore = "requires live HTTPS access to English Wikipedia; the repository gate is offline"]
fn wikipedia_reading_links_return_existing_english_articles() {
    // Python supplies HTTPS from its standard library without a crate dependency.
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let script = r#"
import concurrent.futures
import pathlib
import re
import urllib.request

root = pathlib.Path.cwd()
paths = list((root / 'src').glob('*.rs')) + [root / 'docs/pages/functions.md']
urls = set()
for path in paths:
    for url in re.findall(r'https://en\.wikipedia\.org/wiki/[^\s<>"`]+', path.read_text()):
        url = url.rstrip('.')
        while url.endswith(')') and url.count(')') > url.count('('):
            url = url[:-1]
        urls.add(url.split('#')[0])

def check(url):
    request = urllib.request.Request(url, headers={'User-Agent': 'ricemath-conv documentation link check'})
    with urllib.request.urlopen(request, timeout=5) as response:
        assert response.status == 200, (url, response.status)
        assert response.url.startswith('https://en.wikipedia.org/wiki/'), (url, response.url)
        assert response.headers.get_content_type() == 'text/html', url
    return url

assert urls
with concurrent.futures.ThreadPoolExecutor(max_workers=32) as pool:
    for url in pool.map(check, sorted(urls)):
        print('HTTP 200 English article:', url)
print('Verified', len(urls), 'distinct reading destinations')
"#;
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Python standard-library HTTPS checker must start");
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    println!("{}", String::from_utf8_lossy(&output.stdout));
}
