# Copyright (c) 2026 Kevin J. Rice
"""Tests that the import of the package does not turn the GIL on."""

from __future__ import annotations

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

from .gil_probe import compare

ROOT = Path(__file__).resolve().parents[2]


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is right."""
    done = subprocess.run(
        [sys.executable, "python/tests/gil_probe.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
        timeout=60,
    )
    assert done.returncode == 0, done.stderr
    found = json.loads(done.stdout.splitlines()[-1])
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert compare(before=found["before"], after=found["after"], free_threaded=free) is None
    if free:
        assert found == {"before": False, "after": False}


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when it is compared, then a fault is returned."""
    assert compare(before=False, after=True, free_threaded=False) is not None
    assert compare(before=False, after=True, free_threaded=True) is not None
    assert compare(before=True, after=True, free_threaded=True) is not None
    assert compare(before=True, after=True, free_threaded=False) is None
    assert compare(before=False, after=False, free_threaded=True) is None
