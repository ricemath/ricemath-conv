# Copyright (c) 2026 Kevin J. Rice
"""Given the shared inventory, prove Python dispatch and its numeric boundaries."""

from __future__ import annotations

import csv
import dataclasses
import inspect
import operator
import runpy
import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path
from typing import TYPE_CHECKING, cast

import pyrmathconv as rc
import pytest
from pyrmathconv import _native
from pyrmathconv._number_forms import FORMS, ORIGINALS

if TYPE_CHECKING:
    from typing import SupportsFloat

ROOT = Path(__file__).resolve().parents[2]


def test_integer_and_ratio_dispatch() -> None:
    """Given scalar exact inputs, when dispatched, then the C rounded form agrees."""
    assert rc.gaussian_kernel_len(2, 4) == rc.gaussian_kernel_len(2.0, 4.0)
    assert rc.gaussian_kernel_len(Fraction(2), Fraction(4)) == 17
    assert rc.gaussian_kernel_len(Fraction(3, 2), Fraction(2)) == 7
    assert rc.gaussian_kernel_len(Fraction(2), 4.0) == 17


@pytest.mark.parametrize("value", [2**53 + 1, -(2**53 + 1), Fraction(2**53 + 1)])
def test_rounded_ratio_rejects_unrepresentable_integer(value: int | Fraction) -> None:
    """Given an inexact integer, when rounded dispatch runs, then it raises an error."""
    with pytest.raises((ValueError, OverflowError)):
        rc.gaussian_kernel_len(value, 4)
    with pytest.raises((ValueError, OverflowError)):
        rc.gaussian_kernel_len(value, 4.0)


@pytest.mark.parametrize("value", [True, False])
def test_real_bool_is_refused(value: int) -> None:
    """Given bool real inputs, when dispatched, then they are refused."""
    with pytest.raises(TypeError):
        rc.gaussian_kernel_len(value)
    with pytest.raises(TypeError):
        rc.noise_std([value, 1.0])


def test_zero_denominator_is_refused() -> None:
    """Given a zero denominator, when a Fraction is made, then it cannot reach C."""
    with pytest.raises(ZeroDivisionError):
        rc.gaussian_kernel_len(Fraction(1, 0), Fraction(4))


def test_plain_bits_and_signature_are_preserved() -> None:
    """Given plain floats, when dispatched, then the original call and signature survive."""
    f = rc.noise_std
    assert inspect.signature(f) == inspect.signature(ORIGINALS["noise_std"])
    expected = ORIGINALS["noise_std"]([1.0, 3.0])
    assert struct.pack("d", f([1.0, 3.0])) == struct.pack("d", expected)


def test_numpy_is_not_imported_by_package() -> None:
    """Given no numpy import, when loading the package, then it needs no numpy."""
    # The gate also runs these tests in an installed environment; a subprocess has fresh imports.
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathconv, sys; assert 'numpy' not in sys.modules"],
        check=False, capture_output=True, text=True,
    )
    assert result.returncode == 0, result.stderr


def test_single_precision_selection_and_overflow() -> None:
    """Given float32 values, when dispatched, then the f32 backend and range apply."""
    np = pytest.importorskip("numpy")
    assert rc.noise_std([np.float32(1), np.float32(3)]) == rc.noise_std_f32([1.0, 3.0])
    assert rc.gaussian_kernel_len(np.float32(2), np.float32(4)) == 17
    assert rc.gaussian_kernel_len(np.float32(2)) == 17
    with pytest.raises((ValueError, OverflowError)):
        rc.gaussian_kernel_len_f32(1e40)


def test_inventory_coverage() -> None:
    """Given every listed form, when coverage runs, then a binding or page reason exists."""
    page = (ROOT / "python/README.md").read_text()
    with (ROOT / "docs/number-forms.tsv").open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    real = {r["function"] for r in rows if r["f64"] != "-"}
    assert set(FORMS) == real
    for r in rows:
        if r["function"] not in real:
            continue
        name = r["function"]
        assert callable(getattr(rc, name))
        if r["f32"] != "-":
            assert callable(getattr(rc, name + "_f32"))
        if r["ratio"] != "-" and not FORMS[name]["ratio"]:
            assert f"`{name}`" in page
            assert "conversion workspace" in page


def _split(text: str) -> list[str]:
    """Split Rust example arguments outside nested lists and structures."""
    parts, depth = [""], 0
    for char in text:
        depth += (char in "[({") - (char in "])}")
        if char == "," and depth == 0:
            parts.append("")
        else:
            parts[-1] += char
    return [p.strip() for p in parts if p.strip()]


def _example_value(text: str) -> object:
    """Translate the input notation of the shared examples, without evaluating code."""
    text = text.removeprefix("&").replace("_f64", "")
    if text == "Peak::default()":
        return rc.Peak(0, 0.0, 0.0, 0.0, 0.0, 0, 0, 0.0, 0.0, 0.0)
    if text.startswith("Edge::"):
        return text.removeprefix("Edge::").lower()
    if text.startswith("["):
        inner = text[1:-1]
        if ";" in inner:
            value, count = inner.split(";")
            values = [_example_value(value.strip())] * int(count)
        else:
            values = [_example_value(p) for p in _split(inner)]
        return values
    if "{" in text:
        fields = _split(text.split("{", 1)[1].rsplit("}", 1)[0])
        return {key.strip(): _example_value(value.strip())
                for key, value in (field.split(":", 1) for field in fields)}
    if text == "None":
        return None
    return float(text) if any(char in text for char in ".eE") else int(text)


def _example(row: dict[str, str]) -> tuple[list[object], dict[str, object]]:
    """Adapt caller-buffer Rust examples to the existing allocating Python interface."""
    args, kwargs = [], {}
    for part in _split(row["example"]):
        if part.startswith("&mut"):
            if row["function"] == "resample_fourier":
                args.append(int(part.split(";")[1].strip(" ]")))
            continue
        value = _example_value(part)
        if isinstance(value, dict):
            if part.startswith("&PeakLimits"):
                kwargs.update(value)
            else:
                args.extend(value.values())
        else:
            args.append(value)
    return args, kwargs


def _inventory() -> list[dict[str, str]]:
    """Read real-valued rows directly so an untested new form fails coverage."""
    with (ROOT / "docs/number-forms.tsv").open() as stream:
        return [r for r in csv.DictReader(stream, delimiter="\t") if r["f64"] != "-"]


@pytest.mark.parametrize("row", _inventory(), ids=operator.itemgetter("function"))
def test_each_listed_example_plain_and_single(row: dict[str, str]) -> None:
    """Given each shared example, then plain bits and the selected f32 call agree."""
    np = pytest.importorskip("numpy")
    name = row["function"]
    args, kwargs = _example(row)
    if name == "peak_resolution":
        peaks = rc.find_peaks([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
                              [0.0, 1.0, 0.0, 2.0, 0.0, 3.0, 0.0])
        args = peaks[:2]
    plain = ORIGINALS[name]
    expected = plain(*args, **kwargs)
    actual = getattr(rc, name)(*args, **kwargs)
    assert repr(actual) == repr(expected)
    bound = inspect.signature(plain).bind(*args, **kwargs)
    for param, kind in FORMS[name]["real"].items():
        if kind == "peak" or param not in bound.arguments or bound.arguments[param] is None:
            continue
        value = bound.arguments[param]
        bound.arguments[param] = (
            [np.float32(v) for v in value] if kind == "list" else np.float32(value)
        )
    # A Peak's real fields, rather than its integer indices, select its sample type.
    for param, value in list(bound.arguments.items()):
        if isinstance(value, rc.Peak):
            bound.arguments[param] = dataclasses.replace(value, **{
                f.name: np.float32(getattr(value, f.name))
                for f in dataclasses.fields(value)
                if f.name not in {"index", "left_base", "right_base"}
            })
    expected = getattr(rc, name + "_f32")(*bound.args, **bound.kwargs)
    actual = getattr(rc, name)(*bound.args, **bound.kwargs)
    assert repr(actual) == repr(expected)


@pytest.mark.parametrize("value", ["2", b"2", bytearray(b"2")])
def test_text_does_not_become_a_numeric_input(value: str | bytes | bytearray) -> None:
    """Given text, when a real input is required, then legacy refusal is preserved."""
    with pytest.raises(TypeError):
        # Deliberately bypass the input hint to verify runtime rejection of text.
        rc.gaussian_kernel_len(cast("SupportsFloat", value))


@pytest.mark.parametrize("value", [Fraction(2**63), Fraction(1, 2**63)])
def test_ratio_fields_fit_the_c_abi(value: Fraction) -> None:
    """Given fields beyond signed 64 bits, when converted, then no C truncation occurs."""
    with pytest.raises(OverflowError):
        rc.gaussian_kernel_len(value, Fraction(4))


def test_fraction_without_a_conversion_workspace_is_explained() -> None:
    """Given a ratio list without C workspace, when called, then the error explains why."""
    with pytest.raises(TypeError, match="conversion workspace"):
        rc.noise_std([Fraction(1), Fraction(3)])


def test_generator_checks_without_the_library(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given checked source files, when generation is checked, then C is not loaded."""
    def unavailable() -> None:
        pytest.fail("generation must not load the C library")

    monkeypatch.setattr(_native, "load", unavailable)
    monkeypatch.setattr(sys, "argv", ["gen_python_number_forms.py", "--check"])
    with pytest.raises(SystemExit) as result:
        runpy.run_path(str(ROOT / "tools/gen_python_number_forms.py"), run_name="__main__")
    assert result.value.code == 0


def test_integer_and_fraction_inputs_use_the_c_ratio_export(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Given exact inputs, when dispatched, then the generated C ratio export does the work."""
    library = _native.load()
    symbol = "rm_conv_gaussian_kernel_len_ratio"
    native = getattr(library, symbol)
    calls = []

    def record(*args: object) -> int:
        calls.append(args[:2])
        return native(*args)

    monkeypatch.setattr(library, symbol, record)
    assert rc.gaussian_kernel_len(2, 4) == 17
    assert rc.gaussian_kernel_len(Fraction(3, 2), Fraction(2)) == 7
    assert len(calls) == 2
    assert [(a.num, a.den, b.num, b.den) for a, b in calls] == [(2, 1, 4, 1), (3, 2, 2, 1)]
    assert rc.gaussian_kernel_len(2.0, 4.0) == 17
    assert len(calls) == 2
