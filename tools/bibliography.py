"""Check or write the bibliography of the public functions (standard library only).

`--check` fails with the name and what to write. `--write` makes works.bib, the bibliography page,
the `# References` part of the rustdoc of each function and the counts line of README.md.
"""

import argparse
import re
import sys
import tomllib
from pathlib import Path

PRIVATE = {"error", "fft", "float", "sample", "simd"}
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READ_RANK = {"none": 0, "via": 1, "direct": 2}
READ_WORDS = {
    "none": "no source text was read",
    "via": "taken from another source that was read",
    "direct": "read directly",
}
BIB_TYPES = {"paper": "article", "book": "book", "report": "techreport"}
BEGIN = "<!-- bibliography:start -->"
END = "<!-- bibliography:end -->"
FN_RE = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
SOURCES_LINE = "/// # References"


def slug(heading: str) -> str:
    """Return the anchor of a heading."""
    low = heading.strip().lower()
    return re.sub(r"[^a-z0-9 _-]", "", low).replace(" ", "-")


def impl_type(line: str) -> str | None:
    """Return the type of an inherent impl line, or None for a trait impl or a non-impl."""
    if not line.startswith("impl") or " for " in line:
        return None
    rest = line[4:]
    if rest.startswith("<"):
        depth = 0
        for pos, char in enumerate(rest):
            depth += (char == "<") - (char == ">")
            if depth == 0:
                rest = rest[pos + 1 :]
                break
    found = re.match(r"\s*(\w+)", rest)
    return found.group(1) if found else None


def public_functions(root: Path) -> dict[str, str]:
    """Map each public function name (`name` or `Type::name`) to its module."""
    found: dict[str, str] = {}
    for path in sorted((root / "src").rglob("*.rs")):
        if path.stem in PRIVATE or PRIVATE & set(path.relative_to(root / "src").parts[:-1]):
            continue
        current = None
        for line in path.read_text().splitlines():
            if line.startswith("#[cfg(test)]"):
                break
            if line.startswith("impl"):
                current = impl_type(line)
            match = FN_RE.match(line)
            if match and not match.group(1):
                found[match.group(2)] = path.stem
            elif match and current:
                found[f"{current}::{match.group(2)}"] = path.stem
    return found


def load(root: Path) -> tuple[dict, dict, dict[str, str], list[str]]:
    """Read works, functions, the gap list and the first gaps."""
    base = root / "docs" / "bibliography"
    works = tomllib.loads((base / "works.toml").read_text())
    funcs = tomllib.loads((base / "functions.toml").read_text())
    gaps: dict[str, str] = {}
    for line in (root / "docs" / "missing-citations.txt").read_text().splitlines():
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    first = [x for x in (base / "first-gaps.txt").read_text().splitlines() if x.strip()]
    return works, funcs, gaps, first


def headings(root: Path, module: str) -> set[str]:
    """Return the anchors of the method file of a module."""
    path = root / "docs" / "methods" / f"{module}.md"
    if not path.exists():
        return set()
    return {slug(x.lstrip("#")) for x in path.read_text().splitlines() if x.startswith("#")}


def find_entry(funcs: dict, name: str) -> str | None:
    """Return the key of the entry that covers a function name."""
    if name in funcs:
        return name
    owner = name.partition("::")[0] + "::*"
    return owner if "::" in name and owner in funcs else None


def check_refs(key: str, entry: dict, works: dict) -> list[str]:
    """Check the refs of one entry."""
    errors = []
    for ref in entry.get("refs", []):
        if ref.get("work") not in works:
            errors.append(f"{key}: ref names no work {ref.get('work')!r}; add it to works.toml")
        read = ref.get("read")
        if read not in READ_RANK:
            errors.append(f"{key}: read must be direct, via or none")
        if read == "via" and ref.get("via") not in works:
            errors.append(f"{key}: read via needs `via` = the key of the work that was read")
        has_loc = ref.get("locator", "missing") != "missing"
        if read in ("direct", "via") and not has_loc:
            errors.append(f"{key}: a direct or via ref needs a locator that was read")
    return errors


def is_complete(key: str, funcs: dict, heads: dict[str, set[str]], seen: tuple = ()) -> bool:
    """Apply the rule of completeness."""
    entry = funcs.get(key)
    if entry is None or key in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return is_complete(entry.get("of", ""), funcs, heads, (*seen, key))
    if kind in ("definition", "derived"):
        return True
    return any(
        r.get("read") in ("direct", "via") and r.get("locator", "missing") != "missing"
        for r in entry.get("refs", [])
    )


def check_entry(root: Path, key: str, entry: dict, funcs: dict, heads: dict) -> list[str]:
    """Check kind, method heading and `of` of one entry."""
    kind = entry.get("kind")
    if kind not in KINDS:
        return [f"{key}: kind must be one of {sorted(KINDS)}"]
    if kind == "same-as":
        ok = entry.get("of") in funcs or entry.get("of") in public_functions(root)
        return [] if ok else [f"{key}: same-as needs `of` = a function name"]
    path, _, anchor = entry.get("method", "").partition("#")
    module = Path(path).stem
    if not path.startswith("docs/methods/") or anchor not in heads.setdefault(
        module, headings(root, module)
    ):
        return [f"{key}: method heading missing; write `## ...` for {anchor!r} in {path}"]
    return []


def check_gaps(gaps: dict, first: list[str], funcs: dict, heads: dict) -> list[str]:
    """Check the gap list against the first gaps and the entries."""
    errors = []
    for name in gaps:
        if name not in first:
            errors.append(f"{name}: not in first-gaps.txt; the gap list only gets shorter")
        if is_complete(name, funcs, heads):
            errors.append(f"{name}: complete function is in the gap list; remove the line")
    return errors


def check_data(root: Path) -> list[str]:
    """Check the register without the written files."""
    works, funcs, gaps, first = load(root)
    public = public_functions(root)
    heads: dict[str, set[str]] = {}
    errors = []
    for name in public:
        key = find_entry(funcs, name)
        if key is None and name not in gaps:
            errors.append(f"{name}: no entry; add it to functions.toml or write it in the gap list")
        elif key and not is_complete(key, funcs, heads) and name not in gaps:
            errors.append(f"{name}: not complete; write `{name}<TAB>reason` in the gap list")
    for key, entry in funcs.items():
        covered = [n for n in public if n == key or (key.endswith("*") and n.startswith(key[:-1]))]
        if not covered:
            errors.append(f"{key}: no such public function in src/; remove the entry")
        errors += check_refs(key, entry, works) + check_entry(root, key, entry, funcs, heads)
    for name in gaps:
        if name not in public:
            errors.append(f"{name}: gap name does not exist in src/; remove the line")
    return errors + check_gaps(gaps, first, funcs, heads)


def short_author(work: dict) -> str:
    """Return the author part of a reference."""
    authors = work.get("authors", [])
    return authors[0] if len(authors) == 1 else " and ".join(authors) if authors else "?"


def describe(work: dict, ref: dict) -> str:
    """One line of a reference, for rustdoc and the page."""
    year = f" ({work['year']})" if "year" in work else ""
    return (
        f"`{short_author(work)}`{year}, {work['title']}; role: {ref.get('role', 'see-also')}; "
        f"locator: {ref.get('locator', 'missing')}; {READ_WORDS[ref.get('read', 'none')]}."
    )


def doc_block(name: str, key: str | None, works: dict, funcs: dict, gaps: dict) -> list[str]:
    """Return the `# References` lines of one function."""
    lines = [SOURCES_LINE, "///"]
    entry = funcs.get(key or "", {})
    if entry.get("kind") == "same-as":
        lines.append(f"/// Same method as `{entry['of']}`.")
    elif entry:
        lines.append(f"/// Kind: {entry['kind']}. Method notes: `{entry['method']}`.")
        lines += [f"/// - {describe(works[r['work']], r)}" for r in entry.get("refs", [])]
    if name in gaps:
        lines.append("///")
        lines.append(f"/// Sources are incomplete: {gaps[name]}.")
    return lines


def rewrite_source(path: Path, wanted: dict[str, list[str]]) -> str:
    """Return the text of a source file with the `# References` parts of `wanted`."""
    out: list[str] = []
    current = None
    for line in path.read_text().splitlines():
        if line.startswith("impl"):
            current = impl_type(line)
        match = FN_RE.match(line)
        if match:
            name = match.group(2) if not match.group(1) else f"{current}::{match.group(2)}"
            out = place(out, wanted.get(name), match.group(1))
        out.append(line)
    return "\n".join(out) + "\n"


def place(out: list[str], block: list[str] | None, indent: str) -> list[str]:
    """Put the block above the attributes of the function that follows."""
    pos = len(out)
    while pos and out[pos - 1].strip().startswith("#["):
        pos -= 1
    start = pos
    while start and out[start - 1].strip().startswith("///"):
        start -= 1
    docs = out[start:pos]
    for idx, text in enumerate(docs):
        if text.strip() == SOURCES_LINE:
            docs = docs[:idx]
            if docs and docs[-1].strip() == "///":
                docs.pop()
            break
    if block:
        docs = (
            [*docs, f"{indent}///", *(indent + x for x in block)]
            if docs
            else [indent + x for x in block]
        )
    return [*out[:start], *docs, *out[pos:]]


def bib_text(works: dict) -> str:
    """Return the BibTeX file."""
    parts = []
    for key, work in works.items():
        fields = {"author": " and ".join(work["authors"]), "title": work["title"]}
        for name in ("year", "volume", "number", "pages", "publisher", "edition", "doi", "url"):
            src = "issue" if name == "number" else name
            if src in work:
                fields[name] = str(work[src])
        if "container" in work:
            fields["journal" if work["kind"] == "paper" else "howpublished"] = work["container"]
        body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields.items())
        parts.append(f"@{BIB_TYPES.get(work['kind'], 'misc')}{{{key},\n{body}\n}}\n")
    return "\n".join(parts)


def page_text(works: dict, funcs: dict) -> str:
    """Return the bibliography page."""
    users: dict[str, list[str]] = {}
    rank: dict[str, int] = {}
    for fkey, entry in funcs.items():
        for ref in entry.get("refs", []):
            users.setdefault(ref["work"], []).append(fkey)
            rank[ref["work"]] = max(rank.get(ref["work"], 0), READ_RANK[ref["read"]])
    out = [
        "# Sources of the functions",
        "",
        "Each work, the functions that use it, and whether",
        "its text was read. A work with no read text is a gap, not a proof.",
        "",
    ]
    for key, work in works.items():
        state = READ_WORDS[next(w for w, r in READ_RANK.items() if r == rank.get(key, 0))]
        used = ", ".join(f"`{x}`" for x in users.get(key, [])) or "no function yet"
        head = f"{short_author(work)}, {work['title']}. Checked: {work['checked']}."
        out += [f"## {key}", "", head, "", f"Read state: {state}.", "", f"Used by: {used}", ""]
    return "\n".join(out)


def readme_line(public: dict, funcs: dict, gaps: dict, heads: dict) -> str:
    """Return the counts line of README.md."""
    done = [n for n in public if (k := find_entry(funcs, n)) and is_complete(k, funcs, heads)]
    return (
        f"{BEGIN}\nSources: {len(done)} of {len(public)} public functions have a complete "
        f"source and method entry; {len(gaps)} are in the gap list. See the "
        f"[bibliography](https://github.com/ricemath/ricemath-conv/blob/main/docs/pages/bibliography.md).\n{END}"
    )


def expected(root: Path) -> dict[Path, str]:
    """Every file that `--write` makes, with its text."""
    works, funcs, gaps, _ = load(root)
    public = public_functions(root)
    heads = {m: headings(root, m) for m in set(public.values())}
    files = {
        root / "docs/bibliography/works.bib": bib_text(works),
        root / "docs/pages/bibliography.md": page_text(works, funcs),
    }
    blocks: dict[str, dict[str, list[str]]] = {}
    for name, module in public.items():
        key = find_entry(funcs, name)
        if key:
            blocks.setdefault(module, {})[name] = doc_block(name, key, works, funcs, gaps)
    for path in sorted((root / "src").rglob("*.rs")):
        if path.stem in blocks:
            files[path] = rewrite_source(path, blocks[path.stem])
    readme = root / "README.md"
    if readme.exists() and BEGIN in readme.read_text():
        text = readme.read_text()
        head, _, rest = text.partition(BEGIN)
        files[readme] = head + readme_line(public, funcs, gaps, heads) + rest.partition(END)[2]
    return files


def main() -> int:
    """Run the check or the write."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--check", action="store_true")
    group.add_argument("--write", action="store_true")
    args = parser.parse_args()
    root = Path(args.root)
    errors = check_data(root)
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    for path, text in expected(root).items():
        if args.write:
            path.write_text(text)
        elif not path.exists() or path.read_text() != text:
            name = path.relative_to(root)
            print(f"{name}: differs; run tools/bibliography.py --write", file=sys.stderr)
            errors.append(str(path))
    if args.check and not errors:
        print("bibliography ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
