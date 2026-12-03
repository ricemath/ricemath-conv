# Copyright (c) 2026 Kevin J. Rice
"""Replay native fixture results through the public Python bindings."""

from __future__ import annotations

import os
import struct
from pathlib import Path
from typing import NamedTuple


class Row(NamedTuple):
    """One native call, with results retained as exact IEEE hex words."""

    precision: str
    function: str
    case: str
    args: tuple[float, ...]
    results: tuple[str, ...]
    status: int
    detail: str


def decode_line(line: str) -> Row:
    """Decode one eight-column R line without rounding its f64 argument slots."""
    fields = line.split("\t")
    assert len(fields) == 8 and fields[0] == "R", f"bad replay line: {line[:100]}"
    _, precision, function, case, args, results, status, detail = fields
    assert precision in {"f32", "f64"}, f"bad precision: {precision}"
    words = () if args == "-" else args.split(",")
    values = tuple(struct.unpack(">d", bytes.fromhex(word))[0] for word in words)
    bits = () if results == "-" else tuple(results.split(","))
    return Row(precision, function, case, values, bits, int(status), detail)


def read_results() -> tuple[list[Row], int]:
    """Read the required native results; reject malformed or incomplete streams."""
    path = os.environ.get("RICEMATH_CONV_RESULTS")
    assert path, "RICEMATH_CONV_RESULTS must name the native fixture_results.tsv"
    rows: list[Row] = []
    end = None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        if not line:
            continue
        assert end is None, "data after END"
        if line.startswith(("END ", "END\t")):
            end = int(line[4:])
        else:
            rows.append(decode_line(line))
    assert end is not None, "missing END count"
    return rows, end


def test_every_function_covered() -> None:
    """Given native results, every function is mapped and END counts every R row."""
    rows, end = read_results()
    assert len(rows) == end and rows, f"{len(rows)} R rows, END {end}"
    assert {row.function for row in rows} == set(FUNCTIONS)


def test_fixture_rows_replay() -> None:
    """Given native results, all calls return equal status, fields and result bits."""
    rows, _ = read_results()
    differences = []
    for row in rows:
        difference = compare_call(row)
        if difference and len(differences) < 10:
            differences.append(difference)
    assert not differences, "\n".join(differences)
