# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON.

Run it in a fresh process: `python gil_probe.py`. The compare function is used by test_gil_probe.py.
"""

from __future__ import annotations

import importlib
import json
import sys


def gil_state() -> bool | None:
    """Return whether the GIL is on, or None when this Python cannot tell."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return None if probe is None else bool(probe())


def compare(*, before: bool | None, after: bool | None, free_threaded: bool) -> str | None:
    """Return the fault of a pair of values, or None when the pair is good."""
    if free_threaded:
        if before is not False or after is not False:
            return f"free-threaded Python: the GIL is {before} before and {after} after the import"
        return None
    if before != after:
        return f"the import changed the GIL from {before} to {after}"
    return None


def main() -> None:
    """Read the state, import the package, read the state again and print both."""
    before = gil_state()
    importlib.import_module("pyrmathconv")

    print(json.dumps({"before": before, "after": gil_state()}))


if __name__ == "__main__":
    main()
