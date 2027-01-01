# Copyright (c) 2026 Kevin J. Rice
"""Given the shared inventory, prove Python dispatch and its numeric boundaries."""

from __future__ import annotations

import csv
import inspect
import struct
import sys
from fractions import Fraction
from pathlib import Path

import pyrmathconv as rc
import pytest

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
def test_real_bool_is_refused(value: bool) -> None:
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
    from pyrmathconv._number_forms import ORIGINALS

    f = rc.noise_std
    assert inspect.signature(f) == inspect.signature(ORIGINALS["noise_std"])
    expected = ORIGINALS["noise_std"]([1.0, 3.0])
    assert struct.pack("d", f([1.0, 3.0])) == struct.pack("d", expected)


def test_numpy_is_not_imported_by_package() -> None:
    """Given no numpy import, when loading the package, then it needs no numpy."""
    # The gate also runs these tests in an installed environment; a subprocess has fresh imports.
    import subprocess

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
    from pyrmathconv._number_forms import FORMS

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
            assert f"`{name}`" in page and "conversion workspace" in page
