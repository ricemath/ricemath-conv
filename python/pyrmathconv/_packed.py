# Copyright (c) 2026 Kevin J. Rice
"""Implementations with many parameters take one record; the public signature stays the same."""

from __future__ import annotations

import ast
import inspect
from types import SimpleNamespace
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from collections.abc import Callable

Args = SimpleNamespace


def packed(spec: str) -> Callable[[Callable[..., Any]], Callable[..., Any]]:
    """Record the public parameters (as source text) of an implation that takes one record."""
    node = ast.parse(f"def f({spec}): pass").body[0]
    if not isinstance(node, ast.FunctionDef):  # pragma: no cover
        raise TypeError(spec)
    names = node.args.args
    defaults: list[ast.expr | None] = [None] * (len(names) - len(node.args.defaults))
    defaults.extend(node.args.defaults)
    params = [
        inspect.Parameter(
            arg.arg,
            inspect.Parameter.POSITIONAL_OR_KEYWORD,
            default=inspect.Parameter.empty if d is None else ast.literal_eval(d),
            annotation=inspect.Parameter.empty if arg.annotation is None else ast.unparse(arg.annotation),
        )
        for arg, d in zip(names, defaults, strict=True)
    ]

    def mark(impl: Callable[..., Any]) -> Callable[..., Any]:
        ret = inspect.signature(impl).return_annotation
        impl.__dict__["__packed__"] = inspect.Signature(params, return_annotation=ret)
        return impl

    return mark


def call_packed(impl: Callable[..., Any], sig: inspect.Signature, *args: object, **named: object) -> object:
    """Bind the arguments to the public signature and call `impl` with one record."""
    bound = sig.bind(*args, **named)
    bound.apply_defaults()
    single = named.pop("single", None)  # never reached: `single` is not public
    del single
    return impl(Args(**bound.arguments))
