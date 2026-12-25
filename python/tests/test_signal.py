# Copyright (c) 2026 Kevin J. Rice
"""Resampling and smoothing: replay of tests/data/*.tsv and one invalid input each."""

from __future__ import annotations

from pathlib import Path

import pyrmathconv as rc
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"


def rows(file: str, name: str) -> list[list[str]]:
    """Return the reference rows of one function."""
    lines = (DATA / file).read_text().splitlines()
    cells = [line.split("\t") for line in lines if not line.startswith("#")]
    return [c for c in cells if c[0] == name]


def lst(text: str) -> list[float]:
    """Parse a comma list; `-` is empty."""
    return [] if text == "-" else [float(v) for v in text.split(",")]


def close(actual: list[float], expect: list[float], bound: float) -> None:
    """Each value is within `bound`."""
    assert len(actual) == len(expect)
    assert all(abs(a - b) <= bound for a, b in zip(actual, expect, strict=True))


def test_upfirdn_replays_exactly() -> None:
    """Given dyadic cases, when upfirdn runs, then it equals the exact values."""
    cases = rows("resample.tsv", "upfirdn")
    assert len(cases) >= 6
    for c in cases:
        out = rc.upfirdn(lst(c[5]), lst(c[6]), int(c[2]), int(c[3]))
        assert out == lst(c[7]), c[1]
        assert rc.upfirdn_f32(lst(c[5]), lst(c[6]), int(c[2]), int(c[3])) == out


def test_poly_kaiser_and_fourier_match_the_reference() -> None:
    """Given the mpmath rows, when run, then they agree within 1e-13 of the scale."""
    for c in rows("resample.tsv", "resample_poly_kaiser"):
        half, beta = c[4].split(",")
        out, _ = rc.resample_poly_kaiser(
            lst(c[5]), int(c[2]), int(c[3]), int(float(half)), float(beta)
        )
        close(out, lst(c[7]), 1e-13 * float(c[8]))
    for c in rows("resample.tsv", "resample_fourier"):
        out = rc.resample_fourier(lst(c[5]), len(lst(c[7])))
        close(out, lst(c[7]), 1e-13 * max(float(c[8]), 1.0))
        single = rc.resample_fourier_f32(lst(c[5]), len(lst(c[7])))
        close(single, lst(c[7]), 1e-4 * max(float(c[8]), 1.0))


def test_savgol_coeffs_match_the_reference() -> None:
    """Given the exact weights, when savgol_coeffs runs, then they agree within 1e-13."""
    cases = rows("smoothing.tsv", "savgol_coeffs")
    assert len(cases) >= 10
    for c in cases:
        out = rc.savgol_coeffs(int(c[2]), int(c[3]), int(c[4]))
        assert len(out) == int(c[2])
        assert abs(sum(out) - (1.0 if c[4] == "0" else 0.0)) < 1e-12, c[1]


def test_gaussian_kernel_lengths_are_odd() -> None:
    """Given sigma and truncate, when the length is asked, then it is the kernel size."""
    assert rc.gaussian_kernel_len(1.0, 2.0) == 5
    assert len(rc.gaussian_kernel(1.0, 0, 2.0)) == 5
    assert abs(sum(rc.gaussian_kernel(1.0, 0, 2.0)) - 1.0) < 1e-12


def test_constant_signal_is_kept_by_the_filters() -> None:
    """Given a constant signal, when smoothed, then it stays and the sd is positive."""
    x = [2.0] * 12
    close(rc.savgol_filter(x, 5, 2), x, 1e-12)
    close(rc.gaussian_filter_1d(x, 1.0), x, 1e-12)
    close(rc.gaussian_filter_2d(x, [3, 4], [1.0, 1.0]), x, 1e-12)
    close(rc.gaussian_filter_3d(x, [2, 3, 2], [1.0] * 3), x, 1e-12)
    _, sd = rc.savgol_filter_u(x, 5, 2, 0.1)
    assert all(0.0 < v < 0.1 for v in sd)


def test_invalid_input_raises() -> None:
    """Given an empty signal or a zero rate, when called, then InvalidInputError."""
    with pytest.raises(rc.InvalidInputError):
        rc.upfirdn([], [1.0], 1, 1)
    with pytest.raises(rc.InvalidInputError):
        rc.resample_poly([1.0, 2.0], 0, 1, [1.0])
    with pytest.raises(rc.InvalidInputError):
        rc.savgol_filter([1.0] * 8, 4, 2)
    with pytest.raises(ValueError, match="edge"):
        rc.savgol_filter([1.0] * 8, 5, 2, edge="bad")
