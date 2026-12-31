"""The wheel holds assistant.json, equal to docs/assistant/functions.json."""

import json
from importlib import resources
from pathlib import Path

DOCS = Path(__file__).resolve().parents[2] / "docs" / "assistant" / "functions.json"


def test_package_has_assistant_json() -> None:
    """The package file opens through importlib.resources and equals the page copy."""
    text = resources.files("pyrmathconv").joinpath("assistant.json").read_text(encoding="utf-8")
    data = json.loads(text)
    assert data["library"] == "pyrmathconv"
    assert data["functions"]
    if DOCS.is_file():
        assert text == DOCS.read_text(encoding="utf-8")
