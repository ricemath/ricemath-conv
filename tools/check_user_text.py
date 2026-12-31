"""Gate check of the text that a user reads.

Standard library only. Run it with: python3 -I tools/check_user_text.py

It reads README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/*.yaml (source, via, read, locator, note) and the
doc comments of src/. It fails, with file and line, on:

- "plan row" or "plan rows";
- a task name: CONV- and at least two more words in capitals with "-" between them;
- "Row " or "task " before a word in capitals that starts with CONV-;
- registry availability claims in prose for NuGet, Maven Central, npm, CPAN, PyPI or crates.io.

It does not read cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/
or docs/sources/. The key "row:" of a spec file is not read either: no page shows it.

Work notes in docs/ that no page links to are listed in WORK_NOTES, each with a reason.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry: file name -> reason.
WORK_NOTES: dict[str, str] = {}

SKIP_DIRS = {"cobol", "target", "node_modules", ".git", ".codegraph", "docs/planning",
             "docs/expansion", "docs/sources"}

PATTERNS = [
    (re.compile(r"plan rows?"), "the words 'plan row' are internal"),
    (re.compile(r"(?<![A-Za-z0-9_-])CONV(?:-[A-Z0-9]+){2,}"), "a task name is internal"),
    (re.compile(r"\b(?:Row|task) `?CONV-[A-Z0-9-]*"), "a task name is internal"),
    (
        re.compile(
            r"\bnot\s+(?:yet\s+)?(?:on|in)\s+"
            r"(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
            re.IGNORECASE,
        ),
        "registry availability belongs in install instructions",
    ),
]

SPEC_CITATION = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note):")
FENCE = re.compile(r"^\s*(```|~~~)")
DOC_LINE = re.compile(r"^\s*(///|//!)")


def is_skipped(path: pathlib.Path) -> bool:
    """Return True when a path lies in a folder that this check does not read."""
    rel = path.relative_to(ROOT).as_posix()
    return any(rel == d or rel.startswith(d + "/") for d in SKIP_DIRS)


def _is_checked_line(line: str, mode: str) -> bool:
    """Return True when a line is part of the text that this check reads."""
    if mode == "doc":
        return bool(DOC_LINE.match(line))
    if mode == "citations":
        return bool(SPEC_CITATION.match(line)) and not line.lstrip().startswith("row:")
    return True


def check_text(name: str, lines: list[str], mode: str = "text") -> list[str]:
    """Return 'name:line: message' findings. mode: text, markdown, doc or citations."""
    findings: list[str] = []
    in_fence = False
    for number, line in enumerate(lines, start=1):
        if mode == "markdown" and FENCE.match(line):
            in_fence = not in_fence
            continue
        is_table_row = mode == "markdown" and line.lstrip().startswith("|")
        if in_fence or is_table_row or not _is_checked_line(line, mode):
            continue
        findings.extend(f"{name}:{number}: {reason}: {line.strip()}"
                        for pattern, reason in PATTERNS if pattern.search(line))
    return findings


def is_work_note(path: pathlib.Path) -> bool:
    """Return True for a work note in docs/ that WORK_NOTES lists."""
    return path.name in WORK_NOTES and path.parent == ROOT / "docs"


def user_files() -> list[tuple[pathlib.Path, str]]:
    """Return (path, kind) for each file that a user reads."""
    files: list[tuple[pathlib.Path, str]] = []
    for fixed in ("README.md", "CHANGELOG.md"):
        path = ROOT / fixed
        if path.is_file():
            files.append((path, "markdown"))
    files.extend(
        (path, "markdown")
        for path in sorted(ROOT.rglob("README.md"))
        if path.parent != ROOT and not is_skipped(path)
    )
    for pattern in ("docs/*.md", "docs/pages/**/*", "docs/guide/**/*", "docs/validation/**/*"):
        files.extend(
            (path, "markdown" if path.suffix == ".md" else "text")
            for path in sorted(ROOT.glob(pattern))
            if path.is_file() and not is_skipped(path) and not is_work_note(path)
        )
    return files


def run_repository() -> list[str]:
    """Return the findings for every file that a user reads, citation and doc line."""
    findings: list[str] = []
    for path, kind in user_files():
        rel = path.relative_to(ROOT).as_posix()
        lines = path.read_text(encoding="utf-8").splitlines()
        findings += check_text(rel, lines, "markdown" if kind == "markdown" else "text")
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        lines = path.read_text(encoding="utf-8").splitlines()
        findings += check_text(path.relative_to(ROOT).as_posix(), lines, "citations")
    for path in sorted((ROOT / "src").rglob("*.rs")):
        lines = path.read_text(encoding="utf-8").splitlines()
        findings += check_text(path.relative_to(ROOT).as_posix(), lines, "doc")
    return findings


def self_test() -> int:
    """Run the built-in cases; return 0 when every case gives the wanted result."""
    cases = [
        ("plan row fails", ["The plan row is done."], "text", True),
        ("plan rows fails", ["Two plan rows."], "text", True),
        ("task name fails", ["See CONV-RESAMPLING-RS for this."], "text", True),
        ("Row before name fails", ["Row `CONV-BASELINE-CORRECTION-RS` provides this."],
         "text", True),
        ("task before name fails", ["the task CONV-PEAK-FINDING-AND-AREAS-RS"], "text", True),
        ("COBOL name passes", ["Copy RM-CONV-DETAIL and RM-CONV-MODE-FULL here."],
         "text", False),
        ("COBOL copy file passes", ['COPY "RMCONV-ARGS.cpy".'], "text", False),
        ("code block skipped", ["```", "plan row", "```"], "markdown", False),
        ("doc line only", ["plan row in code"], "doc", False),
        ("doc comment fails", ["//! plan row here"], "doc", True),
        ("citation field fails", ["  - note: from CONV-SMOOTHING-FILTERS-RS"], "citations", True),
        ("row key passes", ["row: CONV-RESAMPLING-RS"], "citations", False),
        (
            "NuGet availability sentence fails",
            ["The package is not on NuGet yet."],
            "markdown",
            True,
        ),
        (
            "install fallback passes",
            ["If the registry does not have this version, build it from the source."],
            "markdown",
            False,
        ),
    ]
    findings = check_text("csharp/README.md", ["The package is not on NuGet yet."], "markdown")
    if not findings or not findings[0].startswith("csharp/README.md:1:"):
        failures = ["NuGet finding does not name its page"]
    else:
        failures: list[str] = []
    for label, lines, mode, want in cases:
        got = check_text("t", lines, mode)
        if bool(got) != want:
            expected = "a finding" if want else "no finding"
            failures.append(f"{label}: expected {expected}, got {got}")
    if failures:
        for failure in failures:
            print(f"check_user_text self-test: {failure}", file=sys.stderr)
        return 1
    print("check_user_text self-test: OK")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test (with --self-test) or the repository check; return the exit code."""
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
