# Copyright (c) 2026 Kevin J. Rice
"""Four-thread test for free-threaded Python: same bits as one thread, and the GIL stays off."""

from __future__ import annotations

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from .test_replay import read_results
from .test_threads import outcome

THREADS = 4
GIL_CHECK = (
    "import sys\n"
    "probe = getattr(sys, '_is_gil_enabled', None)\n"
    "before = None if probe is None else probe()\n"
    "import pyrmathconv\n"
    "after = None if probe is None else probe()\n"
    "sys.exit(1 if before is False and after is not False else 0)\n"
)


def test_four_threads_equal_one_thread_bits() -> None:
    """Given 4 threads that run the replay rows, each result has the bits of the one-thread run."""
    rows, _ = read_results()
    single = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        batches = [pool.submit(lambda: [outcome(row) for row in rows]) for _ in range(THREADS)]
        results = [batch.result() for batch in batches]
    assert len(results) == THREADS
    for result in results:
        assert result == single


def test_import_keeps_the_gil_off() -> None:
    """Given sys._is_gil_enabled is False before the import, it is still False after it."""
    done = subprocess.run(
        [sys.executable, "-X", "gil=0", "-c", GIL_CHECK] if hasattr(sys, "_is_gil_enabled") else [sys.executable, "-c", GIL_CHECK],
        check=False,
        capture_output=True,
        text=True,
    )
    assert done.returncode == 0, done.stderr
