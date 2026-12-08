# Copyright (c) 2026 Kevin J. Rice
"""Replay native fixture results through the public Python bindings."""

from __future__ import annotations

import array
import importlib
import os
import struct
from pathlib import Path
from typing import TYPE_CHECKING, NamedTuple
from unittest.mock import patch

import pyrmathconv as rc
import pytest

if TYPE_CHECKING:
    from collections.abc import Callable

# The compiled module has only a .pyi stub in the source tree, so import it by name at run time.
_native_pyo3 = importlib.import_module("pyrmathconv._native_pyo3")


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
    assert len(fields) == 8, f"bad replay line: {line[:100]}"
    assert fields[0] == "R", f"bad replay line: {line[:100]}"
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


# Function -> public binding, integer positions in the serialized argument slots.
# Vector lengths and batch lane lengths are decoded separately below.
FUNCTIONS: dict[str, tuple[Callable[..., int | float], tuple[int, ...]]] = {
    "output_len": (rc.output_len, (0, 1, 2)),
    "fft_len": (rc.fft_len, (0, 1)),
    "fft_scratch_len": (rc.fft_scratch_len, (0, 1)),
    "oa_block_len": (rc.oa_block_len, (0, 1)),
    "oa_scratch_len": (rc.oa_scratch_len, (0, 1)),
    "stream_scratch_len": (rc.stream_scratch_len, (0, 1)),
    "wiener_scratch_len": (rc.wiener_scratch_len, (0,)),
    "method_cost": (rc.method_cost, (0, 1, 2, 3)),
    "choose_method": (rc.choose_method, (0, 1, 2, 3)),
    "circular_convolve": (rc.circular_convolve, (0,)),
    "circular_correlate": (rc.circular_correlate, (0,)),
    "circular_convolve_2d": (rc.circular_convolve_2d, (0, 1, 2)),
    "circular_correlate_2d": (rc.circular_correlate_2d, (0, 1, 2)),
    "convolve": (rc.convolve, (0, 1)),
    "correlate": (rc.correlate, (0, 1)),
    "fftconvolve": (rc.fftconvolve, (0, 1)),
    "fftcorrelate": (rc.fftcorrelate, (0, 1)),
    "oaconvolve": (rc.oaconvolve, (0, 1)),
    "oacorrelate": (rc.oacorrelate, (0, 1)),
    "convolve_auto": (rc.convolve_auto, (0, 1)),
    "correlate_auto": (rc.correlate_auto, (0, 1)),
    "convolve_batch": (rc.convolve_batch, (0, 1, 2)),
    "correlate_batch": (rc.correlate_batch, (0, 1, 2)),
    "convolve_axis": (rc.convolve_axis, (0, 1, 2, 3, 4)),
    "correlate_axis": (rc.correlate_axis, (0, 1, 2, 3, 4)),
    "overlap_save": (rc.overlap_save, (0, 1)),
    "direct_fir": (rc.direct_fir, (0,)),
    "wiener_deconvolve": (rc.wiener_deconvolve, (1,)),
    "wiener_deconvolve_nsr": (rc.wiener_deconvolve_nsr, (0, 1)),
    "tikhonov_gcv": (rc.tikhonov_gcv, (1,)),
    "richardson_lucy": (rc.richardson_lucy, (0, 1)),
}


def scratch_len(nx: int, nk: int) -> int:
    """Use the larger work buffer, as the native auto caller does."""
    return max(rc.fft_scratch_len(nx, nk), rc.oa_scratch_len(nx, nk))


def _batch(
    function: Callable[..., int | float],
    args: list[float | int],
    buffer: Callable[[int], array.array],
) -> list[float]:
    """Prepare and replay a batch call."""
    mode, nx, nl = (int(value) for value in args[:3])
    x = args[3 : 3 + nx]
    lens = [int(v) for v in args[3 + nx : 3 + nx + nl]]
    k = args[3 + nx + nl :]
    n, size = 0, 0
    for length in lens:
        n += rc.output_len(length, len(k), mode)
        size = max(size, scratch_len(length, len(k)))
    out = buffer(n)
    count = function(x, lens, k, mode, out, buffer(2 * size))
    return list(out[: int(count)])


def _axis(
    function: Callable[..., int | float],
    args: list[float | int],
    buffer: Callable[[int], array.array],
) -> list[float]:
    """Prepare and replay an axis call."""
    rows, cols, axis, mode, nx = (int(value) for value in args[:5])
    x, k = args[5 : 5 + nx], args[5 + nx :]
    length = (rows, cols)[axis] if axis < 2 else 0
    m = rc.output_len(length, len(k), mode)
    out = buffer(m * cols if axis == 0 else rows * m)
    size = scratch_len(length, len(k))
    count = function(x, (rows, cols), axis, k, mode, out, buffer(2 * size), buffer(rows + m))
    return list(out[: int(count)])


def _circular(
    function: Callable[..., int | float],
    args: list[float | int],
    buffer: Callable[[int], array.array],
) -> list[float]:
    """Prepare and replay a circular call."""
    name = function.__name__.removesuffix("_f32")
    offset = 2 if name.endswith("_2d") else 0
    nx = int(args[offset])
    x, k = args[offset + 1 : offset + 1 + nx], args[offset + 1 + nx :]
    out = buffer(nx)
    call_args = (x, args[0], k, args[1], out) if offset else (x, k, out)
    count = function(*call_args)
    return list(out[: int(count)])


def _stream(
    function: Callable[..., int | float],
    args: list[float | int],
    buffer: Callable[[int], array.array],
) -> list[float]:
    """Prepare and replay a stream call."""
    name = function.__name__.removesuffix("_f32")
    offset = int(name == "overlap_save")
    nx = int(args[offset])
    x, k = args[offset + 1 : offset + 1 + nx], args[offset + 1 + nx :]
    out, history = buffer(max(0, nx + len(k) - 1)), buffer(max(0, len(k) - 1))
    if offset:
        size = rc.stream_scratch_len(len(k), int(args[0]))
        count = function(x, k, args[0], out, buffer(2 * size), history)
    else:
        count = function(x, k, out, history)
    return list(out[: int(count)])


def _wiener(
    function: Callable[..., int | float],
    args: list[float | int],
    buffer: Callable[[int], array.array],
) -> list[float]:
    """Prepare and replay a wiener call."""
    name = function.__name__.removesuffix("_f32")
    nsr = name == "wiener_deconvolve_nsr"
    ny = int(args[0] if nsr else args[1])
    nk = int(args[1]) if nsr else 0
    y = args[2 : 2 + ny]
    k = args[2 + ny : 2 + ny + nk] if nsr else args[2 + ny :]
    scalar = args[2 + ny + nk :] if nsr else args[0]
    out = buffer(ny)
    size = rc.wiener_scratch_len(ny)
    if name == "tikhonov_gcv":
        return [float(function(y, k, scalar, buffer(2 * size)))]
    work = buffer(4 * ny if name == "richardson_lucy" else 2 * size)
    count = function(y, k, scalar, out, work)
    return list(out[: int(count)])


def _linear(
    function: Callable[..., int | float],
    args: list[float | int],
    buffer: Callable[[int], array.array],
) -> list[float]:
    """Prepare and replay a linear convolution or correlation call."""
    name = function.__name__.removesuffix("_f32")
    mode, nx = (int(value) for value in args[:2])
    x, k = args[2 : 2 + nx], args[2 + nx :]
    out = buffer(rc.output_len(nx, len(k), mode))
    if name in {"convolve", "correlate"}:
        count = function(x, k, mode, out)
    else:
        if name.startswith("fft"):
            size = rc.fft_scratch_len(nx, len(k))
        elif name.startswith("oa"):
            size = rc.oa_scratch_len(nx, len(k))
        else:
            size = scratch_len(nx, len(k))
        count = function(x, k, mode, out, buffer(2 * size))
    return list(out[: int(count)])


def call_row(row: Row) -> list[float]:
    """Call a public binding using the same preparation as wasm/src/lib.rs.

    Length-helper failures occur before the sample call in the native runner.
    Every buffer belongs to this call, so this helper is safe for thread replay.
    """
    function, positions = FUNCTIONS[row.function]
    single = row.precision == "f32"
    if single:
        function = getattr(rc, function.__name__ + "_f32")
    args = list(row.args)
    for position in positions:
        value = args[position]
        assert value.is_integer(), f"invalid integer slot {position}"
        assert value >= 0, f"negative integer slot {position}"
        args[position] = int(value)
    name = row.function
    if name.endswith("_len") or name in {"method_cost", "choose_method"}:
        return [float(function(*args))]

    def buffer(size: int) -> array.array:
        return array.array("f" if single else "d", [0.0]) * size

    if name.endswith("_batch"):
        adapter = _batch
    elif name.endswith("_axis"):
        adapter = _axis
    elif name.startswith("circular_"):
        adapter = _circular
    elif name in {"overlap_save", "direct_fir"}:
        adapter = _stream
    elif name in {
        "wiener_deconvolve",
        "wiener_deconvolve_nsr",
        "tikhonov_gcv",
        "richardson_lucy",
    }:
        adapter = _wiener
    else:
        adapter = _linear
    return adapter(function, args, buffer)


def compare_call(row: Row) -> str | None:
    """Return a diagnostic for one mismatch, or None for an exact replay.

    WASM fault_of uses an empty parameter table: its status is the core kind.
    The C binding additionally packs the C parameter position above that byte.
    Compare the core status and field across these two transports.
    """
    status, detail, results = 0, "-", []
    try:
        results = call_row(row)
    except rc.ConvError as error:
        status, detail = error.status & 0xFF, error.name or "-"
    bits = tuple(struct.pack(">d", value).hex() for value in results)
    actual = (status, detail, bits)
    expected = (row.status, row.detail, row.results)
    if actual != expected:
        return f"{row.precision} {row.function} {row.case}: {actual} != {expected}"
    return None


def test_every_function_covered() -> None:
    """Given native results, every function is mapped and END counts every R row."""
    rows, end = read_results()
    assert rows, "no R rows"
    assert len(rows) == end, f"{len(rows)} R rows, END {end}"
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


def test_replay_runs_through_pyo3() -> None:
    """Given the installed wheel, the public names are the functions of the pyo3 module."""
    for name in FUNCTIONS:
        for suffix in ("", "_f32"):
            assert getattr(rc, name + suffix) is getattr(_native_pyo3, name + suffix), name + suffix
    assert rc.ConvError is _native_pyo3.ConvError


@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_pyo3_replay_equal_bits(precision: str) -> None:
    """Given native results, every row of one precision replays through pyo3 with equal bits."""
    rows = [row for row in read_results()[0] if row.precision == precision]
    assert rows, f"no {precision} rows"
    differences = [difference for row in rows if (difference := compare_call(row))]
    assert not differences, "\n".join(differences[:10])


def test_missing_results_variable_fails() -> None:
    """Given no results variable, reading fails and names the required variable."""
    with (
        patch.dict(os.environ, clear=True),
        pytest.raises(AssertionError, match="RICEMATH_CONV_RESULTS"),
    ):
        read_results()


def test_incomplete_results_rejected() -> None:
    """Given a truncated or malformed stream, reading fails before replay."""
    for text, message in (
        ("", "missing END"),
        ("R", "bad replay line"),
        ("END 0\nEND 0", "data after END"),
    ):
        with (
            patch.dict(os.environ, {"RICEMATH_CONV_RESULTS": "unused"}),
            patch.object(Path, "read_text", return_value=text),
            pytest.raises(AssertionError, match=message),
        ):
            read_results()


def test_changed_results_rejected() -> None:
    """Given real fixture rows, a changed result bit, status or field is detected."""
    rows, _ = read_results()
    success = next(row for row in rows if row.status == 0 and row.results)
    failure = next(row for row in rows if row.status != 0 and row.detail != "-")
    changed = f"{int(success.results[0], 16) ^ 1:016x}"
    for row in (
        success._replace(results=(changed, *success.results[1:])),
        success._replace(results=()),
        failure._replace(status=0),
        failure._replace(detail=failure.detail + "_changed"),
    ):
        assert compare_call(row) is not None, f"missed change: {row}"
