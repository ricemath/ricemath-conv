//! Checks that each test file of `capi/tests/` runs in the native, musl, and emulated jobs of
//! `.github/workflows/release-ci.yml`, or is named with a reason in its exception list.
/// The workflow file, read when the repository has it. The unpacked package has no `.github/`
/// and no `capi/`, so the checks are repository checks and return `None` there.
fn workflow() -> Option<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(".github/workflows/release-ci.yml")).ok()
}
const FULL_RUN: &str = "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"";
const BEGIN: &str = "# capi-test-exceptions-begin";
const END: &str = "# capi-test-exceptions-end";
const JOBS: [&str; 3] = ["native", "musl", "emulated"];

/// Returns the text of one job: from its header to the next job header.
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let Some(start) = text.find(&head) else {
        return "";
    };
    let rest = &text[start + head.len()..];
    let end = ["\n  musl:\n", "\n  emulated:\n"]
        .iter()
        .filter_map(|next| rest.find(next))
        .min()
        .unwrap_or(rest.len());
    &rest[..end]
}

/// Returns `(file stem, reason)` for each exception line between the markers.
fn exceptions(text: &str) -> Vec<(String, String)> {
    let inside = text
        .split(BEGIN)
        .nth(1)
        .unwrap_or("")
        .split(END)
        .next()
        .unwrap_or("");
    inside
        .lines()
        .filter_map(|line| line.trim().strip_prefix("# exception:"))
        .filter_map(|rest| rest.split_once('|'))
        .map(|(stem, reason)| (stem.trim().to_string(), reason.trim().to_string()))
        .collect()
}

/// Returns the sorted file stems of the `.rs` files directly in `capi/tests/`.
fn capi_test_stems(dir: &std::path::Path) -> Vec<String> {
    let mut stems: Vec<String> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "rs"))
                .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
                .collect()
        })
        .unwrap_or_default();
    stems.sort();
    stems
}

/// Returns the first problem found in a workflow text for the given test stems, or `None`.
fn job_runs_all(text: &str, name: &str) -> bool {
    job(text, name).lines().any(|line| {
        let line = line.trim();
        if line.contains("--test ") {
            return false;
        }
        if name == "emulated" {
            line.contains("cross test --release --locked -p \"$LIB_CAPI_PACKAGE\" --target ${{ matrix.target }}")
        } else {
            line == FULL_RUN
        }
    })
}

fn job_runs_stem(text: &str, name: &str, stem: &str) -> bool {
    job_runs_all(text, name)
        || job(text, name).lines().any(|line| {
            line.contains("--test ") && line.split_whitespace().any(|arg| arg == stem)
        })
}

fn problem(text: &str, stems: &[String]) -> Option<String> {
    let listed = exceptions(text);
    for (stem, reason) in &listed {
        if !stems.contains(stem) {
        return Some(format!("exception for a missing file in the workflow: {stem}"));
        }
        if reason.is_empty() {
        return Some(format!("exception without a reason for {stem}"));
        }
    }
    for stem in stems {
        if !listed.iter().any(|(s, _)| s == stem) {
            for name in JOBS {
                if !job_runs_stem(text, name, stem) {
                    return Some(format!("test file in no {name} job and no exception: {stem}"));
                }
            }
        }
    }
    None
}

fn real_stems() -> Vec<String> {
    capi_test_stems(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/tests"))
}

#[test]
fn every_capi_test_file_runs_in_the_jobs() {
    let Some(text) = workflow() else { return };
    let stems = real_stems();
    assert!(!stems.is_empty(), "no test files found in capi/tests");
    assert_eq!(problem(&text, &stems), None, "C API test coverage in workflow jobs");
}

#[test]
fn the_old_partial_list_fails() {
    // The base workflow named five files; value_equality and the others were in no job.
    let Some(text) = workflow() else { return };
    let old = text.replace(
        FULL_RUN,
        "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\" --test baseline_peaks --test mutants_1_code_of --test replay --test resample_smoothing --test uncertainty",
    );
    assert!(problem(&old, &real_stems()).is_some());
}

#[test]
fn a_new_test_file_in_neither_place_fails() {
    // With the full run, a new file is run by the jobs; without it, a new file is in neither place.
    let mut stems = real_stems();
    stems.push("brand_new_check".to_string());
    let Some(text) = workflow() else { return };
    assert_eq!(problem(&text, &stems), None);
    let partial = text.replace(
        FULL_RUN,
        "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\" --test replay",
    );
    assert!(problem(&partial, &stems).is_some());
}

#[test]
fn an_exception_without_reason_fails() {
    let Some(text) = workflow() else { return };
    let bad = text.replace(BEGIN, &format!("{BEGIN}\n# exception: value_equality |"));
    assert!(problem(&bad, &real_stems()).is_some());
}

#[test]
fn an_emulated_test_file_in_neither_place_fails_with_job_name() {
    let Some(text) = workflow() else { return };
    let partial = text.replace(
        "CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\" cross test --release --locked -p \"$LIB_CAPI_PACKAGE\" --target ${{ matrix.target }} --test baseline_peaks",
        "CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\" cross test --release --locked -p \"$LIB_CAPI_PACKAGE\" --target ${{ matrix.target }} --test replay",
    );
    let stems = real_stems();
    let result = problem(&partial, &stems);
    assert!(result.is_some(), "the emulated job must cover every C test");
    let message = result.unwrap_or_default();
    assert!(message.contains("emulated"), "{message}");
    assert!(message.contains("baseline_peaks"), "{message}");
}
