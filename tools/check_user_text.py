"""Gate check of the text that a user reads (standard library only): python3 -I tools/check_user_text.py

It reads README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/*.yaml (source, via, read, locator, note) and the
doc comments of src/. It fails, with file and line, on:

- "plan row" or "plan rows";
- a task name: CONV- and at least three words in capitals with "-" between them;
- "Row " or "task " before a word in capitals that starts with CONV-.

It does not read cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/
or docs/sources/. The key "row:" of a spec file is not read either: no page shows it.

Work notes in docs/ that no page links to are listed in WORK_NOTES, each with a reason.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry: file name -> reason.
WORK_NOTES = {}

SKIP_DIRS = {"cobol", "target", "node_modules", ".git", ".codegraph", "docs/planning",
             "docs/expansion", "docs/sources"}

PATTERNS = [
    (re.compile(r"plan rows?"), "the words 'plan row' are internal"),
    (re.compile(r"(?<![A-Za-z0-9_-])CONV(?:-[A-Z0-9]+){2,}"), "a task name is internal"),
    (re.compile(r"\b(?:Row|task) `?CONV-[A-Z0-9-]*"), "a task name is internal"),
]

SPEC_CITATION = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note):")
FENCE = re.compile(r"^\s*(```|~~~)")
DOC_LINE = re.compile(r"^\s*(///|//!)")


def is_skipped(path):
    rel = path.relative_to(ROOT).as_posix()
    return any(rel == d or rel.startswith(d + "/") for d in SKIP_DIRS)


def _is_checked_line(line, doc_only, citations_only):
    """Return True when a line is part of the text that this check reads."""
    if doc_only:
        return bool(DOC_LINE.match(line))
    if citations_only:
        return bool(SPEC_CITATION.match(line)) and not line.lstrip().startswith("row:")
    return True


def check_text(name, lines, markdown=False, doc_only=False, citations_only=False):
    """Return a list of 'name:line: message' findings for the given lines."""
    findings = []
    in_fence = False
    for number, line in enumerate(lines, start=1):
        if markdown and FENCE.match(line):
            in_fence = not in_fence
            continue
        if in_fence or not _is_checked_line(line, doc_only, citations_only):
            continue
        findings += [f"{name}:{number}: {reason}: {line.strip()}"
                     for pattern, reason in PATTERNS if pattern.search(line)]
    return findings


def user_files():
    """Yield (path, kind) for each file that a user reads."""
    for fixed in ("README.md", "CHANGELOG.md"):
        path = ROOT / fixed
        if path.is_file():
            yield path, "markdown"
    for path in sorted(ROOT.rglob("README.md")):
        if path.parent != ROOT and not is_skipped(path):
            yield path, "markdown"
    for pattern in ("docs/*.md", "docs/pages/**/*", "docs/guide/**/*", "docs/validation/**/*"):
        for path in sorted(ROOT.glob(pattern)):
            if not path.is_file() or is_skipped(path) or is_work_note(path):
                continue
            yield path, ("markdown" if path.suffix == ".md" else "text")


def is_work_note(path):
    """Return True for a work note in docs/ that WORK_NOTES lists."""
    return path.name in WORK_NOTES and path.parent == ROOT / "docs"


def run_repository():
    findings = []
    for path, kind in user_files():
        rel = path.relative_to(ROOT).as_posix()
        lines = path.read_text(encoding="utf-8").splitlines()
        findings += check_text(rel, lines, markdown=(kind == "markdown"))
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        lines = path.read_text(encoding="utf-8").splitlines()
        findings += check_text(path.relative_to(ROOT).as_posix(), lines, citations_only=True)
    for path in sorted((ROOT / "src").rglob("*.rs")):
        lines = path.read_text(encoding="utf-8").splitlines()
        findings += check_text(path.relative_to(ROOT).as_posix(), lines, doc_only=True)
    return findings


def self_test():
    failures = []

    def expect(label, lines, want, **options):
        got = check_text("t", lines, **options)
        if bool(got) != want:
            failures.append(f"{label}: expected {'a finding' if want else 'no finding'}, got {got}")

    expect("plan row fails", ["The plan row is done."], True)
    expect("plan rows fails", ["Two plan rows."], True)
    expect("task name fails", ["See CONV-RESAMPLING-RS for this."], True)
    expect("Row before name fails", ["Row `CONV-BASELINE-CORRECTION-RS` provides this."], True)
    expect("task before name fails", ["the task CONV-PEAK-FINDING-AND-AREAS-RS"], True)
    expect("COBOL name passes", ["Copy RM-CONV-DETAIL and RM-CONV-MODE-FULL here."], False)
    expect("COBOL copy file passes", ['COPY "RMCONV-ARGS.cpy".'], False)
    expect("code block skipped", ["```", "plan row", "```"], False, markdown=True)
    expect("doc line only", ["plan row in code"], False, doc_only=True)
    expect("doc comment fails", ["//! plan row here"], True, doc_only=True)
    expect("citation field fails", ["  - note: from CONV-SMOOTHING-FILTERS-RS"], True,
           citations_only=True)
    expect("row key passes", ["row: CONV-RESAMPLING-RS"], False, citations_only=True)
    expect("row key with dash passes", ["row: CONV-RESAMPLING-RS"], False, citations_only=True)
    if failures:
        for failure in failures:
            print(f"check_user_text self-test: {failure}", file=sys.stderr)
        return 1
    print("check_user_text self-test: OK")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    if self_test() != 0:
        return 1
    findings = run_repository()
    for finding in findings:
        print(finding, file=sys.stderr)
    if findings:
        print(f"check_user_text: {len(findings)} line(s) of user text have internal words",
              file=sys.stderr)
        return 1
    print("check_user_text: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
