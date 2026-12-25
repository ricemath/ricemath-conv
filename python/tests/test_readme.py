# Copyright (c) 2026 Kevin J. Rice
"""python/README.md is the PyPI page: its example runs and its text is for Python users."""

from __future__ import annotations

import contextlib
import io
import re
import runpy
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python" / "README.md"
PYPROJECT = ROOT / "python" / "pyproject.toml"
DOCS = ROOT / "docs" / "python.md"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def readme() -> str:
    """Return the text of python/README.md."""
    return README.read_text(encoding="utf-8")


EXAMPLE = re.compile(r"```python\n([^`]*)```\n\nOutput:\n\n```text\n([^`]*)```", re.DOTALL)


def examples() -> list[tuple[str, str]]:
    """Return each python block that has an Output block after it, with that output."""
    found = EXAMPLE.findall(readme())
    assert found, "no python block with an output block after it"
    return found


def run_example(code: str) -> str:
    """Run one example as a script and return what it printed."""
    buffer = io.StringIO()
    sys.path.insert(0, str(ROOT / "python"))
    try:
        with tempfile.TemporaryDirectory() as tmp:
            script = Path(tmp) / "readme_example.py"
            script.write_text(code, encoding="utf-8")
            with contextlib.redirect_stdout(buffer):
                runpy.run_path(str(script), run_name="__main__")
    finally:
        sys.path.remove(str(ROOT / "python"))
    return buffer.getvalue()


def test_every_example_output_equals_readme_block() -> None:
    """Given each README example, when it runs, then its output equals the block after it."""
    for code, expected in examples():
        assert expected.strip()
        assert run_example(code) == expected, code


def test_every_function_has_an_example() -> None:
    """Given the stubs, then each public function has a section with an example."""
    text = readme()
    stub = (ROOT / "python" / "pyrmathconv" / "__init__.pyi").read_text(encoding="utf-8")
    names = [n for n in re.findall(r"^def (\w+)\(", stub, re.MULTILINE) if not n.endswith("_f32")]
    assert names
    for name in names:
        section = text.split(f"### `{name}`\n", 1)[1].split("\n### ", 1)[0]
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{label}:**" in section, (name, label)
        if name in {"exact_scratch_len", "convolve_exact"}:
            assert "integer-only" in section, name
        else:
            assert f"`{name}_f32`" in section, name


def test_readme_sections_in_order() -> None:
    """Given the README, then the first line is the name and the sections come in order."""
    text = readme()
    assert text.splitlines()[0] == "# pyrmathconv"
    assert "pip install pyrmathconv" in text
    sections = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Release notes",
        "## Help",
    ]
    lines = text.splitlines()
    positions = [lines.index(section) for section in sections]
    assert positions == sorted(positions)
    assert "<!-- user-page -->" in lines
    assert "MIT licence" in text.split("<!-- user-page -->", 1)[0].rsplit("---", 1)[1]


def test_every_readme_link_is_absolute() -> None:
    """Given the README, then every link is absolute or an in-page link."""
    text = readme()
    links = re.findall(r"\]\(([^)]*)\)", text) + re.findall(r"<([a-z]+:[^>]*)>", text)
    assert links
    relative = [link for link in links if not link.startswith(("https://", "#"))]
    assert not relative, relative


def test_readme_has_no_repository_work_text() -> None:
    """Given the README, then no forbidden text about the work on the repository occurs."""
    text = readme()
    found = [word for word in FORBIDDEN if word in text]
    assert not found, found


def test_pyproject_readme_description_and_urls() -> None:
    """Given pyproject.toml, then the readme is the file, and the four project urls exist."""
    text = PYPROJECT.read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 200
    urls = project["urls"]
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert urls[key].startswith("https://"), key
    assert urls["Issues"] == "https://github.com/ricemath/ricemath-conv/issues"


def test_docs_install_section() -> None:
    """Given docs/python.md, then Install has pip, a source build, and no 'not published'."""
    text = DOCS.read_text(encoding="utf-8")
    install = text.split("## Install", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathconv" in install
    assert "maturin build" in install
    assert "not published" not in text
    assert "owner" not in text
