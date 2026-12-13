"""Check shared user-page text and public function coverage without dependencies."""

import argparse
import re
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-conv/blob/main/"
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{label}]({BASE}{path})"
    for label, path in (
        ("Rust", "README.md"),
        ("Go", "go/README.md"),
        ("Python", "python/README.md"),
        ("JavaScript and TypeScript", "wasm/js/README.md"),
        ("C", "docs/c-api.md"),
        ("R (under construction)", "docs/pages/under-construction.md#r"),
        ("Perl", "docs/perl.md"),
        ("Java (under construction)", "docs/pages/under-construction.md#java"),
        ("Ada (under construction)", "docs/pages/under-construction.md#ada"),
        ("Kotlin (under construction)", "docs/pages/under-construction.md#kotlin"),
        ("Fortran (under construction)", "docs/pages/under-construction.md#fortran"),
        ("MATLAB and Octave", "docs/matlab.md"),
        ("C# and .NET (under construction)", "docs/pages/under-construction.md#csharp"),
        ("Excel", "docs/excel.md"),
        ("PHP (under construction)", "docs/pages/under-construction.md#php"),
        ("Swift (under construction)", "docs/pages/under-construction.md#swift"),
        ("Visual Basic (under construction)", "docs/pages/under-construction.md#vb"),
    )
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), "
    "at your option.\n\n<!-- user-page -->"
)
BANNED = ("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap")
LABELS = ("In plain words", "Inputs", "Result", "It fails when", "Method")


def public_names(root: Path) -> set[str]:
    """Read declarations, including methods of public types and sealed traits."""
    names = set()
    for path in sorted((root / "src").glob("*.rs")):
        owner = ""
        for line in path.read_text(encoding="utf-8").splitlines():
            match = re.match(
                r"(?:impl.*?\b(Complex|OverlapSave|DirectFir)\b|pub trait (Float|Sample))", line
            )
            if match:
                owner = next(group for group in match.groups() if group)
            if line == "}":
                owner = ""
            match = re.match(r"(\s*)(pub (?:const )?)?fn (\w+)", line)
            if match and (match[2] or owner in {"Float", "Sample"}):
                names.add(f"{owner}::{match[3]}" if owner else match[3])
    return names


def normalize(name: str) -> str:
    """Match spelling conventions; Go constructors can start with New."""
    return re.sub(r"[^a-z0-9]", "", name.lower().removeprefix("new"))


def sections(text: str) -> dict[str, list[tuple[str, str]]]:
    """Collect function headings and their first plain-language paragraph."""
    found = {}
    for match in re.finditer(
        r"^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)", text, re.MULTILINE | re.DOTALL
    ):
        name, body = match.groups()
        plain = re.search(
            r"\*\*In plain words:\*\*[ \t]*(?:\n)?([^\n]+(?:\n(?!\n|\*\*|#)[^\n]+)*)", body
        )
        key = normalize(name.strip("` ").removesuffix("()"))
        found.setdefault(key, []).append((plain[1].strip() if plain else "", body))
    return found


def check_page(
    path: Path,
    text: str,
    canonical: dict[str, list[tuple[str, str]]],
) -> list[str]:
    """Return page faults; technical notes are exempt only as a final section."""
    faults = []
    if "<!-- user-page -->" not in text.splitlines():
        return faults
    if LANGUAGES not in text.splitlines():
        faults.append("missing Languages line")
    if FOOTER not in text:
        faults.append("missing footer")
    content, separator, notes = text.partition("\n## Technical notes\n")
    if separator and re.search(r"^## ", notes, re.MULTILINE):
        faults.append("Technical notes must be the last section")
        content = text
    faults.extend(f"banned text: {word}" for word in BANNED if word.lower() in content.lower())
    if (
        path.name not in {"functions.md", "under-construction.md"}
        and "## Release notes" not in text.splitlines()
    ):
        faults.append("missing Release notes")
    if path.name == "under-construction.md":
        return faults
    return faults + check_functions(content, canonical)


def check_functions(text: str, canonical: dict[str, list[tuple[str, str]]]) -> list[str]:
    """Compare documented function paragraphs and explicit language omissions."""
    faults = []
    omitted = {
        normalize(name)
        for row in re.findall(r"^Not in this language: (.+)$", text, re.MULTILINE)
        for name in re.split(r"[,\s]+", row)
        if name
    }
    actual = sections(text)
    for name, entries in canonical.items():
        if name not in actual and name not in omitted:
            faults.append(f"missing function section: {name}")
        elif name in actual:
            if len(actual[name]) != 1:
                faults.append(f"duplicate function section: {name}")
            if actual[name][0][0] != entries[0][0] or not actual[name][0][0]:
                faults.append(f"changed or missing In plain words: {name}")
    return faults


def check(root: Path) -> list[str]:
    """Check the canonical guide and all marked pages in the declared locations."""
    guide = root / "docs/pages/functions.md"
    if not guide.is_file():
        return [f"{guide}: missing function guide"]
    canonical = sections(guide.read_text(encoding="utf-8"))
    faults = [
        f"{guide}: missing public function: {name}"
        for name in sorted(public_names(root))
        if normalize(name) not in canonical
    ]
    for name, entries in canonical.items():
        faults.extend(
            f"{guide}: {name}: missing {label}"
            for label in LABELS
            if f"**{label}:**" not in entries[0][1]
        )
    paths = [
        root / name
        for name in ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md")
    ]
    paths += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    for path in paths:
        if path.is_file():
            faults.extend(
                f"{path}: {fault}"
                for fault in check_page(path, path.read_text(encoding="utf-8"), canonical)
            )
    return faults


def self_test() -> None:
    """Given marked pages, reject omissions, changed words, footer loss and banned text."""
    plain = "Tells you how much space to provide."
    section = f"### fft_len\n\n**In plain words:** {plain}\n\n"
    page = f"{LANGUAGES}\n\n{section}## Release notes\n\n{FOOTER}"
    canonical = sections(section)
    path = Path("example.md")
    assert not check_page(path, page, canonical)
    for broken, fault in (
        (page.replace(section, ""), "missing function"),
        (page.replace(plain, "Changed words."), "In plain words"),
        (page.replace("Copyright", "Copywrong"), "footer"),
        (page.replace(LANGUAGES, ""), "Languages"),
        (page.replace("## Release notes", "## News"), "Release notes"),
        *((page + "\n" + word, "banned text") for word in BANNED),
    ):
        assert any(fault in item for item in check_page(path, broken, canonical)), fault
    assert not check_page(path, page.replace(section, "Not in this language: fft_len\n"), canonical)
    assert not check_page(path, page.replace("fft_len", "FftLen"), canonical)
    assert not check_page(path, page.replace("fft_len", "NewFftLen"), canonical)
    assert not check_page(path, page + "\n## Technical notes\nfixture", canonical)
    assert check_page(path, page + "\n## Technical notes\nfixture\n## More\n", canonical)
    assert not check_page(path, "Unmarked page", canonical)
    print("page checker self-test passed")


def main() -> None:
    """Run the self-test or validate this checkout."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    if parser.parse_args().self_test:
        self_test()
        return
    faults = check(Path(__file__).resolve().parent.parent)
    if faults:
        raise SystemExit("\n".join(faults))
    print("user pages checked")


if __name__ == "__main__":
    main()
