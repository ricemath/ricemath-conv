# Copyright (c) 2026 Kevin J. Rice
"""docs/pages/examples.md (the worked examples page): each Python block runs and prints the page's result."""

from __future__ import annotations

import contextlib
import io
import re
import runpy
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs"
PAGE = DOCS / "pages" / "examples.md"

SECTION = re.compile(r"^## (.+)$", re.MULTILINE)
BLOCK = re.compile(r"^```(\w+)\n(.*?)^```\n", re.MULTILINE | re.DOTALL)
RESULT_LEAD = "The program prints:"


def sections() -> list[tuple[str, str]]:
    """Return (heading, text) for each example of the page, in page order."""
    text = PAGE.read_text(encoding="utf-8")
    starts = list(SECTION.finditer(text))
    found = []
    for index, match in enumerate(starts):
        end = starts[index + 1].start() if index + 1 < len(starts) else len(text)
        found.append((match.group(1).strip(), text[match.end() : end]))
    return found


def block_of(section: str, language: str) -> str | None:
    """Return the first block in the section with the given language, or None."""
    for kind, body in BLOCK.findall(section):
        if kind == language:
            return body
    return None


def result_of(section: str) -> str | None:
    """Return the text block that the section gives after 'The program prints:', or None."""
    if RESULT_LEAD not in section:
        return None
    after = section.split(RESULT_LEAD, 1)[1]
    return block_of(after, "text")


def run_python(code: str) -> str:
    """Run one Python block as a script and return what it printed."""
    buffer = io.StringIO()
    sys.path.insert(0, str(ROOT / "python"))
    try:
        with tempfile.TemporaryDirectory() as tmp:
            script = Path(tmp) / "example_block.py"
            script.write_text(code, encoding="utf-8")
            with contextlib.redirect_stdout(buffer):
                runpy.run_path(str(script), run_name="__main__")
    finally:
        sys.path.remove(str(ROOT / "python"))
    return buffer.getvalue()


def test_examples_page_python_blocks_print_the_page_result() -> None:
    """Given docs/pages/examples.md, when the blocks run, then each printed text equals the page result."""
    if not DOCS.is_dir():
        print("docs/ is not in this package: the worked examples page is not checked here")
        return
    assert PAGE.is_file(), "docs/pages/examples.md is missing"
    found = sections()
    assert found, "the worked examples page has no example (no '## ' heading)"
    for heading, section in found:
        python = block_of(section, "python")
        if block_of(section, "rust") is not None:
            assert python is not None, f"example '{heading}' has a Rust block and no Python block"
        if python is None:
            continue
        expected = result_of(section)
        assert expected is not None, f"example '{heading}' has no result block after '{RESULT_LEAD}'"
        actual = run_python(python)
        assert actual == expected, f"example '{heading}': printed {actual!r}, page gives {expected!r}"


def test_examples_page_each_example_has_python_and_result() -> None:
    """Given the worked examples page, then every example has a Python block and a result block."""
    if not DOCS.is_dir():
        print("docs/ is not in this package: the worked examples page is not checked here")
        return
    assert PAGE.is_file(), "docs/pages/examples.md is missing"
    for heading, section in sections():
        assert block_of(section, "python") is not None, f"example '{heading}' has no Python block"
        assert result_of(section) is not None, f"example '{heading}' has no result block"
