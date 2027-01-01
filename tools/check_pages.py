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
        ("R", "r/README.md"),
        ("Perl", "docs/perl.md"),
        ("Java", "java/README.md"),
        ("Ada", "docs/ada.md"),
        ("Kotlin", "kotlin/README.md"),
        ("Fortran", "fortran/README.md"),
        ("COBOL", "cobol/README.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
        ("C# and .NET", "csharp/README.md"),
        ("Excel", "docs/excel.md"),
        ("PHP", "php/README.md"),
        ("Swift", "swift/README.md"),
        ("Visual Basic", "vb/README.md"),
    )
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), "
    "at your option.\n\n<!-- user-page -->"
)
BANNED = (
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
)
LABELS = ("In plain words", "Inputs", "Result", "It fails when", "Method")


# Rust-only for now (row CONV-RESAMPLING-RS): the language rows that follow add each function to
# their pages and remove its name from this list.
PENDING_PORTS = [
    "upfirdn_len",
    "upfirdn",
    "upfirdn_u",
    "resample_poly_len",
    "kaiser_filter_len",
    "kaiser_lowpass",
    "resample_poly",
    "resample_poly_u",
    "resample_poly_kaiser",
    "resample_fourier",
    "resample_fourier_u",
    "savgol_coeffs_work_len",
    "savgol_filter_work_len",
    "savgol_coeffs",
    "savgol_filter",
    "savgol_filter_u",
    "gaussian_kernel_len",
    "gaussian_kernel",
    "gaussian_filter_1d",
    "gaussian_filter_1d_u",
    "gaussian_filter_2d",
    "gaussian_filter_3d",
    "baseline_two_ranges",
    "baseline_polynomial",
    "baseline_asls_work_len",
    "baseline_asls",
    "baseline_blank",
    "baseline_blank_u",
    "find_peaks_work_len",
    "find_peaks",
    "peak_area",
    "peak_area_baseline",
    "peak_area_u",
    "peak_area_baseline_u",
    "peak_resolution",
    "peak_resolution_u",
    "noise_std",
    "peak_snr",
    "peak_snr_u",
]


# Pages of the languages that get a package; the line below marks a page with no package yet.
PACKAGE_PAGES = ("kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md")
IN_PREPARATION = "<!-- package: in preparation -->"

# Pages that must have every function: no name of PENDING_PORTS is skipped on them.
STRICT_PAGES = ("java/README.md", "csharp/README.md", "docs/ada.md")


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
    """Remove case and punctuation from a function spelling."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def sections(text: str) -> dict[str, list[tuple[str, str]]]:
    """Collect function headings and their first plain-language paragraph."""
    found = {}
    pattern = r"^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)"
    for match in re.finditer(pattern, text, re.MULTILINE | re.DOTALL):
        name, body = match.groups()
        plain = re.search(
            r"\*\*In plain words:\*\*[ \t]*(?:\n)?([^\n]+(?:\n(?!\n|\*\*|#)[^\n]+)*)", body
        )
        key = normalize(name.strip("` ").removesuffix("()"))
        found.setdefault(key, []).append((plain[1].strip() if plain else "", body))
    return found


def strict_page_faults(text: str) -> list[str]:
    """Check the required ending of a strict language page."""
    faults = []
    if "<!-- user-page -->" not in text.splitlines():
        faults.append("missing user-page marker")
    if FOOTER not in text:
        faults.append("missing footer")
    return faults


def check_page(path: Path, text: str, canonical: dict[str, list[tuple[str, str]]]) -> list[str]:
    """Return page faults; technical notes are exempt only as a final section."""
    faults = []
    strict = path.as_posix().endswith(STRICT_PAGES)
    if strict:
        faults.extend(strict_page_faults(text))
    marked = "<!-- user-page -->" in text.splitlines()
    if path.name not in {"functions.md", "under-construction.md"} and not marked and not strict:
        return faults
    if LANGUAGES not in text.splitlines():
        faults.append("missing Languages line")
    if FOOTER not in text:
        faults.append("missing footer")
    content, separator, notes = text.partition("\n## Technical notes\n")
    if separator and re.search(r"^#{1,2} ", notes, re.MULTILINE):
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
    if IN_PREPARATION in text.splitlines():
        return faults
    # No marker: the same function checks as any language page. A package page that
    # also has no function text is a fault (the self-test covers that case).
    if path.as_posix().endswith(PACKAGE_PAGES) and not sections(text):
        faults.append("page of a package has no function text and no in-preparation line")
    return faults + check_functions(text, canonical, strict=strict)


def check_functions(
    text: str, canonical: dict[str, list[tuple[str, str]]], *, strict: bool = False
) -> list[str]:
    """Compare documented function paragraphs and explicit language omissions."""
    faults = []
    omitted = {
        normalize(name)
        for row in re.findall(r"^Not in this language: (.+)$", text, re.MULTILINE)
        for name in re.split(r"[,\s]+", row)
        if name
    }
    actual = sections(text)
    pending = set() if strict else {normalize(name) for name in PENDING_PORTS}
    for name, entries in canonical.items():
        if name in pending and name not in actual:
            continue
        prefix = "new" + name if name + "new" not in canonical else name
        aliases = (name, prefix, "new" + name[:-3] if name.endswith("new") else name)
        matches = [entry for alias in set(aliases) for entry in actual.get(alias, [])]
        if not matches and not omitted.intersection(aliases):
            faults.append(f"missing function section: {name}")
        elif matches:
            if len(matches) != 1:
                faults.append(f"duplicate function section: {name}")
            if matches[0][0] != entries[0][0] or not matches[0][0]:
                faults.append(f"changed or missing In plain words: {name}")
    return faults


def page_faults(
    path: Path, text: str, canonical: dict[str, list[tuple[str, str]]]
) -> list[str]:
    """Attach the page path to each validation fault."""
    return [f"{path}: {fault}" for fault in check_page(path, text, canonical)]


def check(root: Path) -> list[str]:
    """Check the canonical guide and all marked pages in the declared locations."""
    guide = root / "docs/pages/functions.md"
    if not guide.is_file():
        return [f"{guide}: missing function guide"]
    guide_text = guide.read_text(encoding="utf-8")
    canonical = sections(guide_text)
    faults = [
        f"{guide}: missing public function: {name}"
        for name in sorted(public_names(root))
        if f"### {name}" not in guide_text.splitlines()
    ]
    for name, entries in canonical.items():
        faults.extend(
            f"{guide}: {name}: missing {label}"
            for label in LABELS
            if f"**{label}:**" not in entries[0][1]
        )
    paths = [
        root / name
        for name in (
            "README.md",
            "python/README.md",
            "wasm/js/README.md",
            "go/README.md",
            "r/README.md",
            "java/README.md",
            "csharp/README.md",
            "fortran/README.md",
            "cobol/README.md",
            "kotlin/README.md",
            "php/README.md",
            "swift/README.md",
            "vb/README.md",
        )
    ]
    paths += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    for path in paths:
        if path.is_file():
            faults.extend(page_faults(path, path.read_text(encoding="utf-8"), canonical))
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
    strict_path = Path("csharp/README.md")
    missing_marker = check_page(
        strict_path, page.replace("<!-- user-page -->", ""), canonical
    )
    assert any("missing user-page marker" in item for item in missing_marker)
    assert any(
        f"{strict_path}: missing user-page marker" in item
        for item in page_faults(
            strict_path, page.replace("<!-- user-page -->", ""), canonical
        )
    )
    assert any(
        "missing footer" in item
        for item in check_page(strict_path, page.replace("Copyright", "Copywrong"), canonical)
    )
    assert not check_page(path, page.replace(section, "Not in this language: fft_len\n"), canonical)
    assert not check_page(path, page.replace("fft_len", "FftLen"), canonical)
    assert not check_page(path, page.replace("fft_len", "NewFftLen"), canonical)
    ctor = section.replace("fft_len", "Complex::new")
    assert not check_functions(ctor.replace("Complex::new", "NewComplex"), sections(ctor))
    assert check_functions(ctor, sections(ctor + section.replace("fft_len", "complex")))
    assert check_page(path, page.replace(section, section + section), canonical)
    assert check_page(path, page.replace(plain, ""), canonical)
    assert not check_page(path, page + "\n## Technical notes\nfixture", canonical)
    assert check_page(path, page + "\n## Technical notes\nfixture\n# More\n", canonical)
    pend = sections(section.replace("fft_len", PENDING_PORTS[0]))
    assert not check_functions("", pend)
    assert check_functions("", pend, strict=True)
    assert not check_functions("Not in this language: " + PENDING_PORTS[0], pend, strict=True)
    assert check_page(Path("java/README.md"), page, pend)
    assert not check_page(path, "Unmarked page", canonical)
    for name in PACKAGE_PAGES:
        prep = page.replace(section, f"{IN_PREPARATION}\n\n")
        assert not check_page(Path(name), prep, canonical)
        assert any("Release notes" in item for item in check_page(
            Path(name), prep.replace("## Release notes", "## News"), canonical))
        assert not check_page(Path(name), page, canonical)
        assert check_page(Path(name), prep.replace(IN_PREPARATION, ""), canonical)
    assert check_page(Path("functions.md"), "", canonical)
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
