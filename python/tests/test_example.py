# Copyright (c) 2026 Kevin J. Rice
"""The example runs, its output equals the block of docs/python.md and the C example block."""

from __future__ import annotations

import os
import re
import subprocess
import sys
from pathlib import Path

import ricemath_conv as rc

ROOT = Path(__file__).resolve().parents[2]
PYTHON_MARKER = "<!-- expected output of python/examples/example.py -->"
C_MARKER = "<!-- expected output of capi/examples/example.c -->"


def block_after(path: str, marker: str) -> str:
    """Return the `text` block that follows the marker in a document."""
    text = (ROOT / path).read_text(encoding="utf-8")
    match = re.search(re.escape(marker) + r"\n```text\n(.*?)```", text, re.DOTALL)
    assert match, f"no block after the marker in {path}"
    return match.group(1)


def run_example() -> str:
    """Run the example in a subprocess and return its output."""
    env = {**os.environ, "PYTHONPATH": str(ROOT / "python")}
    done = subprocess.run(
        [sys.executable, str(ROOT / "python" / "examples" / "example.py")],
        capture_output=True,
        text=True,
        env=env,
        check=False,
        timeout=60,
    )
    assert done.returncode == 0, done.stderr
    return done.stdout


def test_example_output_equals_python_block() -> None:
    """Given the example, its output equals the block of docs/python.md, which is not empty."""
    block = block_after("docs/python.md", PYTHON_MARKER)
    assert block.strip()
    assert run_example() == block


def test_python_block_equals_c_block() -> None:
    """Given both documents, the Python block equals the C example block, except no difference."""
    python_block = block_after("docs/python.md", PYTHON_MARKER)
    assert python_block == block_after("docs/c-api.md", C_MARKER)


def test_api_table_names_every_public_name() -> None:
    """Given docs/python.md, the API section names every name of __all__."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    api = text.split("## API", 1)[1].split("\n## ", 1)[0]
    missing = [name for name in rc.__all__ if f"`{name}`" not in api]
    assert not missing, missing
