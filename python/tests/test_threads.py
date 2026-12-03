# Copyright (c) 2026 Kevin J. Rice
"""Thread test: concurrent calls of every function give the serial bits."""

from __future__ import annotations

import struct
import time
from concurrent.futures import ThreadPoolExecutor

import ricemath_conv as rc

from .test_replay import FUNCTIONS, Row, call_row, read_results

REPEATS = 4
WORKERS = 8

# The C library has no state, each call makes its own detail struct and its own buffers,
# and ctypes releases the interpreter lock during a foreign call, so the calls really overlap.
Outcome = tuple[str, tuple[str, ...] | tuple[type, int, str]]


def outcome(row: Row) -> Outcome:
    """Run one row and return the result bits, or the class, status and name of the error."""
    try:
        values = call_row(row)
    except rc.ConvError as error:
        return ("error", (type(error), error.status, error.name))
    return ("value", tuple(struct.pack(">d", value).hex() for value in values))


def test_threads_equal_serial_bits() -> None:
    """Given 8 threads that run every row 4 times, each outcome equals the serial outcome."""
    started = time.monotonic()
    rows, _ = read_results()
    assert {row.function for row in rows} == set(FUNCTIONS)
    serial = [outcome(row) for row in rows]
    jobs = [row for _ in range(REPEATS) for row in rows]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        results = list(pool.map(outcome, jobs))
    assert len(results) == REPEATS * len(rows)
    for index, result in enumerate(results):
        position = index % len(rows)
        assert result == serial[position], f"{rows[position].function} {rows[position].case}"
    assert time.monotonic() - started < 20, "thread replay must finish within 20 seconds"
