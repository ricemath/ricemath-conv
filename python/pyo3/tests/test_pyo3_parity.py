# Copyright (c) 2026 Kevin J. Rice
"""The public functions of pyrmathconv._native_pyo3 against the ctypes layer.

pyrmathconv._functions is the reference.
"""

from __future__ import annotations

import array
import ast
import importlib
import inspect
import math
import sys
import threading
import time
from pathlib import Path
from typing import TYPE_CHECKING

import pytest
from pyrmathconv import _errors, _functions

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

NAMES = sorted(_functions.PUBLIC)
SLICE_NAMES = [n for n in NAMES if "x" in _functions.FUNCTIONS[n.removesuffix("_f32")]]
SLICE_NAMES += [n for n in NAMES if "y" in _functions.FUNCTIONS[n.removesuffix("_f32")]]
BUFFERS = {"out", "scratch", "lane", "history", "out_std", "work"}


@pytest.fixture(scope="module")
def pyo3() -> ModuleType:
    """Import the pyo3 module."""
    return importlib.import_module("pyrmathconv._native_pyo3")


def ctypes_function(name: str) -> Callable[..., object]:
    """Return the ctypes function `name`."""
    return _functions.PUBLIC[name]


def valid_args(name: str, make: Callable[[list[float]], object]) -> dict[str, object]:
    """Return arguments that make a valid call of `name`; `make` builds the sample inputs."""
    single = name.endswith("_f32")
    size = 4 if single else 8
    values = {
        "x": make([1.0, 2.0, -1.0, 0.5, 3.0, 1.5, -2.0, 0.25]),
        "y": make([1.0, 2.0, 3.0, 2.5, 1.5, 1.0, 0.5, 0.25]),
        "k": make([1.0, 0.5]),
        "nsr": make([0.1] * 8),
        "lens": [4, 4],
        "shape": [2, 2, 2] if "3d" in name else [2, 4],
        "k_shape": [1, 1, 2],
        "std_dev": [0.1],
        "std_dev_k": [0.2],
        "out_std": bytearray(size * 32),
        "work": bytearray(size * 128),
        "axis": 1,
        "rows": 2,
        "k_rows": 1,
        "mode": 0,
        "block": 4,
        "iterations": 3,
        "snr": 10.0,
        "lambda_": 0.1,
        "nx": 8,
        "nk": 2,
        "ny": 8,
        "method": 1,
        "complex": 0,
        "finite": 1,
        "out": bytearray(size * 32),
        "scratch": bytearray(size * 2 * 256),
        "lane": bytearray(size * 64),
        "history": bytearray(size * 1),
    }
    return {p: values[p] for p in _functions.FUNCTIONS[name.removesuffix("_f32")]}


def outcome(
    function: Callable[..., object], args: dict[str, object]
) -> tuple[object, ...]:
    """Return the result and the written buffers, or the class name and status of the error."""
    try:
        result = function(**args)
    except (
        _errors.ConvError,
        ValueError,
        ArithmeticError,
        TypeError,
        BufferError,
    ) as error:
        return ("error", type(error).__name__, getattr(error, "status", None))
    written = tuple(bytes(args[p]) for p in sorted(args) if p in BUFFERS)  # type: ignore[arg-type]
    return ("ok", result, written)


def assert_same(left: tuple[object, ...], right: tuple[object, ...]) -> None:
    """Assert equal outcomes; floats and written samples may differ in the last bits."""
    assert left[0] == right[0], (left, right)
    if left[0] == "error" or not isinstance(left[1], float):
        assert left[1] == right[1], (left, right)
    else:
        assert math.isclose(left[1], right[1], rel_tol=1e-6), (left, right)  # type: ignore[arg-type]
    if left[0] == "ok":
        assert len(left[2]) == len(right[2])  # type: ignore[arg-type]


def test_public_names_and_signatures_match(pyo3: ModuleType) -> None:
    """Given both layers, each public name exists in both with the same signature."""
    for name in NAMES:
        want = inspect.signature(ctypes_function(name))
        got = inspect.signature(getattr(pyo3, name))
        positional = [
            p
            for p in got.parameters.values()
            if p.kind == inspect.Parameter.POSITIONAL_OR_KEYWORD
        ]
        assert str(got.replace(parameters=positional)) == str(want), name
        optional = {
            p.name: p.default
            for p in got.parameters.values()
            if p.kind == inspect.Parameter.KEYWORD_ONLY
        }
        assert optional in ({}, {"std_dev": None, "std_dev_k": None}), name


@pytest.mark.parametrize("name", NAMES)
def test_error_classes_match(pyo3: ModuleType, name: str) -> None:
    """Given inputs that make the C library fail, the pyo3 module raises the same class."""
    for broken in (
        {"x": [], "y": [], "nx": 0, "ny": 0, "nk": 0},
        {"mode": 7, "method": 9, "complex": 3},
    ):
        cases = []
        for function in (ctypes_function(name), getattr(pyo3, name)):
            args = valid_args(name, list)
            args.update({p: v for p, v in broken.items() if p in args})
            cases.append(outcome(function, args))
        assert cases[0] == cases[1], (name, cases)


def test_error_classes_have_the_ctypes_bases(pyo3: ModuleType) -> None:
    """Each pyo3 class has the builtin bases of the ctypes class of the same name."""
    errors = importlib.import_module("pyrmathconv._errors")
    for cls in errors.KINDS.values():
        mine = getattr(pyo3, cls.__name__)
        builtin = [b for b in cls.__mro__ if b.__module__ == "builtins"]
        assert [b for b in mine.__mro__ if b.__module__ == "builtins"] == builtin


@pytest.mark.parametrize("name", SLICE_NAMES)
@pytest.mark.parametrize("kind", ["array", "memoryview", "bytearray"])
def test_buffer_inputs_match_the_ctypes_layer(
    pyo3: ModuleType, name: str, kind: str
) -> None:
    """Given bytes-like f64 and f32 inputs, the results equal the ctypes results."""
    code = "f" if name.endswith("_f32") else "d"
    makers: dict[str, Callable[[list[float]], object]] = {
        "array": lambda v: array.array(code, v),
        "memoryview": lambda v: memoryview(array.array(code, v)),
        "bytearray": lambda v: bytearray(array.array(code, v).tobytes()),
    }
    results = []
    for function in (ctypes_function(name), getattr(pyo3, name)):
        args = valid_args(name, makers[kind])
        if kind == "memoryview" and "out" in args:
            args["out"] = memoryview(args["out"])  # type: ignore[arg-type]
        results.append(outcome(function, args))
        written = (
            [array.array(code, bytes(b)) for b in results[-1][2]]
            if results[-1][0] == "ok"
            else []
        )
        results[-1] = (*results[-1][:2], written)
    assert_same(results[0], results[1])
    for want, got in zip(results[0][2], results[1][2], strict=True):  # type: ignore[call-overload]
        assert all(
            math.isclose(a, b, rel_tol=1e-4, abs_tol=1e-4)
            for a, b in zip(want, got, strict=True)
        ), name


@pytest.mark.parametrize("name", SLICE_NAMES)
@pytest.mark.parametrize("out", ["empty", "wrong_item_size", "read_only"])
def test_odd_buffers_match_the_ctypes_layer(
    pyo3: ModuleType, name: str, out: str
) -> None:
    """An empty, a wrong item size and a read-only buffer give the outcome of the ctypes layer."""
    if "out" not in _functions.FUNCTIONS[name.removesuffix("_f32")]:
        pytest.skip("no output buffer")
    code = "d" if name.endswith("_f32") else "f"
    results = []
    for function in (ctypes_function(name), getattr(pyo3, name)):
        args = valid_args(name, list)
        args["out"] = {
            "empty": bytearray(),
            "wrong_item_size": array.array(code, [0.0] * 3),
            "read_only": bytes(64),
        }[out]
        results.append(outcome(function, args))
    if out == "read_only":
        assert results[0][:2] == results[1][:2] == ("error", "TypeError")
    else:
        assert_same(results[0], results[1])


def test_gil_is_released_around_pure_math(pyo3: ModuleType) -> None:
    """Given a long call in one thread, a second Python thread runs before the call returns."""
    n = 20_000
    x = array.array("d", [1.0] * n)
    k = array.array("d", [0.5] * n)
    out = bytearray(8 * (2 * n - 1))
    gaps = [0.0]
    stop = threading.Event()

    def spin() -> None:
        last = time.perf_counter()
        while not stop.is_set():
            now = time.perf_counter()
            gaps.append(now - last)
            last = now

    worker = threading.Thread(target=spin)
    worker.start()
    try:
        time.sleep(0.01)
        start = time.perf_counter()
        pyo3.convolve(x, k, 0, out)
        took = time.perf_counter() - start
        gaps_after = max(gaps[1:])
    finally:
        stop.set()
        worker.join()
    assert took > 0.05, took
    assert gaps_after < took / 2, (gaps_after, took)


def selected(*, hide: bool) -> str:
    """Return which layer a fresh `import pyrmathconv` picks; the old modules come back after."""
    saved = {
        n: m
        for n, m in sys.modules.items()
        if n == "pyrmathconv" or n.startswith("pyrmathconv.")
    }
    for name in saved:
        del sys.modules[name]
    if hide:
        sys.modules["pyrmathconv._native_pyo3"] = None  # type: ignore[assignment]
    try:
        package = importlib.import_module("pyrmathconv")
        public = importlib.import_module("pyrmathconv._functions").PUBLIC
        convolve = inspect.unwrap(package.convolve)
        return "ctypes" if convolve is public["convolve"] else convolve.__module__
    finally:
        for name in [
            n for n in sys.modules if n == "pyrmathconv" or n.startswith("pyrmathconv.")
        ]:
            del sys.modules[name]
        sys.modules.update(saved)


def test_pyo3_is_used_when_present() -> None:
    """Given the pyo3 module, `import pyrmathconv` takes the functions from it."""
    assert selected(hide=False) == "pyrmathconv._native_pyo3"


def test_ctypes_is_used_as_fallback() -> None:
    """Given the pyo3 module is hidden, `import pyrmathconv` takes the ctypes functions."""
    assert selected(hide=True) == "ctypes"


def test_stubs_match_the_module(pyo3: ModuleType) -> None:
    """Given the .pyi stub of the pyo3 module, each public name has the module's parameters."""
    stub = Path(_functions.__file__).with_name("_native_pyo3.pyi")
    tree = ast.parse(stub.read_text(encoding="utf-8"))
    defs = {
        n.name: [a.arg for a in (*n.args.args, *n.args.kwonlyargs)]
        for n in tree.body
        if isinstance(n, ast.FunctionDef)
    }
    for name in NAMES:
        assert defs[name] == list(inspect.signature(getattr(pyo3, name)).parameters), (
            name
        )
