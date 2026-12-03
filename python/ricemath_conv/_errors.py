# Copyright (c) 2026 Kevin J. Rice
"""Error classes: one subclass per kind of the C library."""

from __future__ import annotations

from ricemath_conv import _native

KIND_MASK = 0xFF
SET_BITS = {
    "expected": 1,
    "found": 2,
    "index": 4,
    "expected_value": 8,
    "found_value": 16,
}


class ConvError(Exception):
    """A failed call of the C library, with the code and the detail of that call."""

    def __init__(self, status: int, detail: _native.Detail) -> None:
        """Keep the code and copy the detail fields."""
        self.status = status
        self.kind = status & 0xFF
        name = _native.load().rm_conv_error_kind_name(status)
        self.kind_name = name.decode() if name else ""
        self.name = detail.field.decode(errors="replace")
        self.reason = detail.reason.decode(errors="replace")
        self.position = (status >> 8) - 1 if status > KIND_MASK else None
        for field, bit in SET_BITS.items():
            setattr(self, field, getattr(detail, field) if detail.set & bit else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(ConvError, ValueError):
    """Kind 1: an input is invalid."""


class NoValueError(ConvError, ArithmeticError):
    """Kind 2: the numeric result does not exist."""


class NullPointerError(ConvError, ValueError):
    """Kind 3: a required pointer is null."""


class PanicError(ConvError, RuntimeError):
    """Kind 4: an internal panic was caught."""


class UnknownConvError(ConvError):
    """Kind 5 or any other kind."""


KINDS: dict[int, type[ConvError]] = {
    1: InvalidInputError,
    2: NoValueError,
    3: NullPointerError,
    4: PanicError,
}


def check(code: int, detail: _native.Detail) -> None:
    """Raise the class of the kind of `code` when `code` is not 0."""
    if code:
        raise KINDS.get(code & 0xFF, UnknownConvError)(code, detail)
