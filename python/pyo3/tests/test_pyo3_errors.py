# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 module pyrmathconv._native_pyo3 against the ctypes layer pyrmathconv._errors."""

from __future__ import annotations

import importlib
from typing import TYPE_CHECKING

import pytest
from pyrmathconv import _errors, _native

if TYPE_CHECKING:
    from types import ModuleType

CLASS_NAMES = [
    "ConvError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownConvError",
]
# Kinds 1 to 5, kind 0 with a position, a positioned null pointer, and unknown kinds.
STATUSES = [1, 2, 3, 4, 5, 0x0103, 0x0201, 6, 99, 0xFF, 0x0100]


@pytest.fixture(scope="module")
def pyo3() -> ModuleType:
    """Import the pyo3 module."""
    return importlib.import_module("pyrmathconv._native_pyo3")


def ctypes_error(status: int) -> _errors.ConvError:
    """Return the exception that the ctypes layer raises for `status`."""
    with pytest.raises(_errors.ConvError) as info:
        _errors.check(status, _native.Detail())
    return info.value


def pyo3_error(pyo3: ModuleType, status: int) -> Exception:
    """Return the exception that the pyo3 module raises for `status`."""
    with pytest.raises(pyo3.ConvError) as info:
        pyo3.raise_status(status)
    return info.value


def test_native_module_imports(pyo3: ModuleType) -> None:
    """Given the built package, when it is imported, then __name__ is the full module name."""
    assert pyo3.__name__ == "pyrmathconv._native_pyo3"


def test_exception_classes_match_the_ctypes_layer(pyo3: ModuleType) -> None:
    """Names, base classes, field names and status numbers equal those of _errors.py."""
    for name in CLASS_NAMES:
        ours, theirs = getattr(pyo3, name), getattr(_errors, name)
        assert ours.__name__ == theirs.__name__
        assert ours.__module__ == "pyrmathconv._native_pyo3"
        assert [b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__]
        assert [b for b in ours.__bases__ if b.__module__ == "builtins"] == [
            b for b in theirs.__bases__ if b.__module__ == "builtins"
        ]
    assert {k: c.__name__ for k, c in pyo3.KINDS.items()} == {
        k: c.__name__ for k, c in _errors.KINDS.items()
    }
    assert pyo3.KIND_MASK == _errors.KIND_MASK
    assert pyo3.SET_BITS == _errors.SET_BITS
    assert sorted(vars(pyo3_error(pyo3, 1))) == sorted(vars(ctypes_error(1)))


@pytest.mark.parametrize("status", STATUSES)
def test_status_maps_to_the_same_exception_class(pyo3: ModuleType, status: int) -> None:
    """Each status, an unknown one included, raises the class the ctypes layer raises."""
    ours, theirs = pyo3_error(pyo3, status), ctypes_error(status)
    assert type(ours).__name__ == type(theirs).__name__
    for field in ["status", "kind", "kind_name", "position", *_errors.SET_BITS]:
        assert getattr(ours, field) == getattr(theirs, field), field
    for base in (ValueError, ArithmeticError, RuntimeError):
        assert isinstance(ours, base) == isinstance(theirs, base)


def test_status_zero_raises_nothing(pyo3: ModuleType) -> None:
    """Status 0 is success in both layers."""
    assert pyo3.raise_status(0) is None
    assert _errors.check(0, _native.Detail()) is None


@pytest.mark.parametrize(
    ("kind", "status", "name"),
    [("invalid_input", 1, "InvalidInputError"), ("no_value", 2, "NoValueError")],
)
def test_core_error_maps_to_the_class_of_its_c_status(
    pyo3: ModuleType, kind: str, status: int, name: str
) -> None:
    """A Rust core error raises the class that the ctypes layer raises for its C status."""
    with pytest.raises(pyo3.ConvError) as info:
        pyo3.raise_core_error(kind)
    assert type(info.value).__name__ == name == type(ctypes_error(status)).__name__
    assert info.value.status == status
    assert info.value.reason


def test_core_error_rejects_an_unknown_kind(pyo3: ModuleType) -> None:
    """An unknown kind name is a plain ValueError, not a ConvError."""
    with pytest.raises(ValueError, match="kind must be") as info:
        pyo3.raise_core_error("other")
    assert not isinstance(info.value, pyo3.ConvError)
