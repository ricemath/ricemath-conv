//! Checks the release workflows for faults that only show on the GitHub machines.
//! The `.github/` folder is not in the unpacked crate file: then each test prints a message and passes.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn workflows_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        println!("no .github/workflows folder here (unpacked crate); nothing to check");
        None
    }
}

fn read(dir: &std::path::Path, name: &str) -> String {
    fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("cannot read {name}: {e}"))
}

/// Names `$LIB_X` (or `${LIB_X`) used in the text and not defined as `LIB_X:` or `LIB_X=`.
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut used = Vec::new();
    let bytes: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i + 4 < bytes.len() {
        let prev_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == '_');
        if prev_ok && bytes[i..i + 4] == ['L', 'I', 'B', '_'] {
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == '_')
            {
                j += 1;
            }
            let name: String = bytes[i..j].iter().collect();
            let before: String = bytes[i.saturating_sub(2)..i].iter().collect();
            if before.ends_with('$') || before.ends_with("${") {
                used.push(name);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    used.sort();
    used.dedup();
    used.into_iter()
        .filter(|n| {
            !text.lines().any(|l| {
                let t = l.trim_start();
                t.starts_with(&format!("{n}:")) || t.starts_with(&format!("{n}="))
            })
        })
        .collect()
}

/// The text of each job of a workflow.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn first_use(job: &str, word: &str) -> Option<usize> {
    let mut pos = 0;
    for line in job.split_inclusive('\n') {
        let t = line.trim_start();
        let is_code = !line.contains("pip install")
            && !line.contains("install -y")
            && !t.starts_with('#')
            && !t.starts_with("- name:")
            && !t.starts_with("name:");
        if is_code
            && line
                .split(|c: char| {
                    !(c.is_alphanumeric() || c == '-' || c == '_' || c == '/' || c == '.')
                })
                .any(|w| w == word)
        {
            return Some(pos);
        }
        pos += line.len();
    }
    None
}

fn problems_of(file: &str, text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for n in undefined_lib_names(text) {
        bad.push(format!("{file}: ${n} is used and not defined"));
    }
    for (job, body) in jobs(text) {
        if let Some(at) = first_use(&body, "cpanm") {
            let ok = body.find("PERL5LIB=").is_some_and(|p| p < at)
                && body.find("GITHUB_ENV").is_some_and(|p| p < at)
                && body.find("install -y cpanminus").is_some_and(|p| p < at);
            if !ok {
                bad.push(format!(
                    "{file}: job {job} calls cpanm with no earlier install and PERL5LIB"
                ));
            }
        }
        if let Some(at) = first_use(&body, "pytest") {
            let ok = body
                .lines()
                .scan(0usize, |p, l| {
                    let s = *p;
                    *p += l.len() + 1;
                    Some((s, l))
                })
                .any(|(s, l)| s < at && l.contains("pip install") && l.contains("pytest"));
            if !ok {
                bad.push(format!(
                    "{file}: job {job} calls pytest with no earlier install"
                ));
            }
        }
        let java = ["javac", "java", "mvn"]
            .iter()
            .filter_map(|w| first_use(&body, w))
            .min();
        if let Some(at) = java {
            if body.find("actions/setup-java@").is_none_or(|p| p >= at) {
                bad.push(format!(
                    "{file}: job {job} uses java with no earlier setup-java step"
                ));
            }
        }
    }
    bad
}

#[test]
fn every_workflow_installs_what_it_calls_and_defines_what_it_uses() {
    let Some(dir) = workflows_dir() else { return };
    let mut bad = Vec::new();
    for entry in fs::read_dir(&dir).expect("read workflows folder") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            bad.extend(problems_of(&name, &read(&dir, &name)));
        }
    }
    assert!(bad.is_empty(), "workflow faults:\n{}", bad.join("\n"));
}

#[test]
fn an_undefined_lib_name_fails_and_is_named() {
    let text =
        "env:\n  LIB_A: x\njobs:\n  t:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    let bad = problems_of("x.yml", text);
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].contains("LIB_MISSING"));
}

#[test]
fn invalid_workflow_yaml_fails_and_names_the_file() {
    let Some(_dir) = workflows_dir() else { return };
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let work = std::env::temp_dir().join(format!("workflow-yaml-{}", std::process::id()));
    fs::create_dir_all(&work).expect("make temporary workflow folder");
    fs::write(work.join("broken.yml"), "jobs: [\n").expect("write invalid YAML");
    let output = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_workflow_yaml.py"))
        .arg(&work)
        .output()
        .expect("Python runs the workflow checker");
    let _ = fs::remove_dir_all(&work);
    assert!(!output.status.success(), "invalid YAML must fail the check");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("broken.yml"),
        "diagnostic did not name file: {stdout}"
    );
}

#[test]
fn a_job_with_cpanm_and_no_install_fails() {
    let text = "jobs:\n  t:\n    steps:\n      - run: cpanm Foo\n";
    assert_eq!(problems_of("x.yml", text).len(), 1);
}

#[test]
fn a_job_with_java_and_no_setup_java_fails() {
    let text = "jobs:\n  t:\n    steps:\n      - run: javac A.java\n";
    assert_eq!(problems_of("x.yml", text).len(), 1);
}

#[test]
fn the_cpan_tag_check_accepts_matching_tags_and_rejects_others() {
    let Some(dir) = workflows_dir() else { return };
    let text = read(&dir, "cpan.yml");
    let start = text
        .find("name: Check the tag version against the distribution")
        .expect("step is present");
    let rest = &text[start..];
    let run_at = rest.find("run: |\n").expect("run text") + "run: |\n".len();
    let script: String = rest[run_at..]
        .lines()
        .take_while(|l| l.starts_with("          ") || l.trim().is_empty())
        .map(|l| l.trim_start_matches(' ').to_string() + "\n")
        .collect();
    let work = std::env::temp_dir().join(format!("cpan-tag-check-{}", std::process::id()));
    fs::create_dir_all(work.join("dist")).expect("make dist");
    fs::write(work.join("dist/Math-RiceMath-Conv-v0.2.0.tar.gz"), "").expect("tarball");
    let run = |tag: &str| {
        Command::new("bash")
            .arg("-c")
            .arg(&script)
            .env("GITHUB_REF_NAME", tag)
            .current_dir(&work)
            .output()
            .expect("bash runs")
            .status
            .success()
    };
    let (a, b, c) = (run("v0.2.0"), run("perl-v0.2.0"), run("v0.2.1"));
    let _ = fs::remove_dir_all(&work);
    assert!(a, "v0.2.0 must pass");
    assert!(b, "perl-v0.2.0 must pass");
    assert!(!c, "v0.2.1 must fail");
}
