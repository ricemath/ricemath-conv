"""Write the Swift wrapper file and the function table of the Swift page.

The generator reads the C header `capi/include/ricemath_conv.h`, so a new C function gets a
Swift wrapper at the next run. With `--check` it writes nothing and fails when a file differs
from what it would write.
"""

import re
import sys
from pathlib import Path
from typing import NamedTuple

HEADER_FILE = "capi/include/ricemath_conv.h"
OUT_FILE = "swift/Sources/RiceMathConv/Functions.swift"
GUIDE = "docs/pages/functions.md"
PAGE = "swift/README.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_conv.h.\n"
SCALARS = {
    "size_t": "Int",
    "int32_t": "Int32",
    "int64_t": "Int64",
    "uint64_t": "UInt64",
    "double": "Double",
    "float": "Float",
}
KEYWORDS = {
    "in", "is", "as", "do", "if", "for", "let", "var", "func", "init", "case", "else",
    "enum", "self", "true", "false", "nil", "try", "throw", "while", "return", "switch",
    "default", "repeat", "defer", "import", "where", "guard", "break", "continue",
}  # fmt: skip
FIXED_NAMES = {"left": 2, "right": 2, "limits": 5, "std_position": 2, "std_width": 2}
SHARED_LENGTH = {"out_hi": "min(outLo.count, outHi.count)"}
OWN_TEXT = {
    "errorkind": (
        "Turns a native error code into its kind.",
        "`code`: the native error code, from 0 to 5.",
        "Returns the kind of the error.",
    ),
    "errorkindname": (
        "Gives the name of a native error code.",
        "`code`: the native error code, from 0 to 5.",
        "Returns the name as text.",
    ),
    "version": (
        "Tells the version of the native library.",
        "No input.",
        "Returns the version as text, for example `0.1.2`.",
    ),
}
KEPT_LABELS = ("In plain words", "Inputs", "Result", "It fails when")


class Param(NamedTuple):
    """One parameter of a C function."""

    ctype: str
    name: str


class CFunc(NamedTuple):
    """One C function with its comment."""

    symbol: str
    params: list[Param]
    doc: str


class Arg(NamedTuple):
    """One Swift parameter with the C argument text and the lines it needs."""

    decl: str
    call: list[str]
    pre: list[str]


def norm(name: str) -> str:
    """Return a name without case and punctuation."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def camel(name: str) -> str:
    """Return a snake case name in camel case."""
    head, *tail = name.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in tail)


def ident(name: str) -> str:
    """Return a name that Swift accepts as an identifier."""
    text = camel(name)
    return f"`{text}`" if text in KEYWORDS else text


def parse_header(text: str) -> list[CFunc]:
    """Read the functions of the C header with the comment before each one."""
    pattern = re.compile(
        r"(?:/\*\s*(.*?)\s*\*/\n)?(?:const char \*|int32_t )(rm_conv_\w+)\(([^)]*)\);", re.DOTALL
    )
    found = []
    for match in pattern.finditer(text):
        doc, symbol, raw = match.groups()
        params = []
        for item in filter(None, (part.strip() for part in raw.split(","))):
            if item == "void":
                continue
            ctype, name = re.match(r"(.*?)(\w+)$", item).groups()  # type: ignore[union-attr]
            params.append(Param(ctype.strip(), name))
        found.append(CFunc(symbol, params, doc or ""))
    return found


def base_name(symbol: str) -> str:
    """Return the function name of a C symbol without prefix and single precision ending."""
    return symbol.removeprefix("rm_conv_").removesuffix("_f32")


def is_single(symbol: str) -> bool:
    """Tell whether a C symbol is the single precision form."""
    return symbol.endswith("_f32")


def peak_type(ctype: str) -> str:
    """Return the Swift peak type of a C type that holds a peak."""
    return "PeakF32" if "_f32" in ctype else "Peak"


def fixed_count(func: CFunc, name: str) -> int:
    """Return how many values an unpaired input array has."""
    if name in FIXED_NAMES:
        return FIXED_NAMES[name]
    symbol = func.symbol
    if name in {"shape", "k_shape", "sigma", "order"}:
        return 2 if re.search(r"_2d|_axis", symbol) else 3
    message = f"unknown fixed array: {symbol} {name}"
    raise SystemExit(message)


def array_arg(param: Param, length: str, shared: str | None) -> Arg:
    """Return the Swift parameter of a pointer and its length."""
    name, scalar = ident(param.name), param.ctype.replace("const ", "").strip(" *")
    const = param.ctype.startswith("const ")
    count = shared or f"{name}Count"
    pre = [] if shared else [f"let {name}Count = {name}.count"]
    if scalar.startswith("RmConvComplex"):
        elem = "Float" if scalar.endswith("_f32") else "Double"
        decl = f"{name}: inout [{elem}]"
        return Arg(decl, [f"{name}Pointer", f"{name}Length"], pre)
    if scalar.startswith("RmConvPeak"):
        kind = peak_type(scalar)
        pre = [f"var {name}C = [{scalar}](repeating: {scalar}(), count: {name}.count)"]
        pre.append(f"let {name}Count = {name}.count")
        return Arg(f"{name}: inout [{kind}]", [f"&{name}C", f"{name}Count"], pre)
    swift = SCALARS[scalar]
    if const:
        return Arg(f"{name}: [{swift}]", [name, count], pre)
    return Arg(f"{name}: inout [{swift}]", [f"&{name}", count], pre)


def scalar_arg(param: Param) -> Arg:
    """Return the Swift parameter of a plain C value."""
    name = ident(param.name)
    swift = SCALARS[param.ctype]
    default = " = 0" if param.name == "mode" else ""
    return Arg(f"{name}: {swift}{default}", [name], [])


def pointer_arg(func: CFunc, param: Param) -> Arg:
    """Return the Swift parameter of a pointer with no length."""
    name, scalar = ident(param.name), param.ctype.replace("const ", "").strip(" *")
    if scalar.startswith("RmConvPeak"):
        return Arg(f"{name}: {peak_type(scalar)}", [f"&{name}C"], [f"var {name}C = {name}.c"])
    swift = SCALARS[scalar]
    if scalar == "uint64_t":
        return Arg(f"{name}: inout [{swift}]", [f"&{name}"], [])
    count = fixed_count(func, param.name)
    check = f"try requireCount({name}.count, {count}, \"{param.name}\")"
    return Arg(f"{name}: [{swift}]", [name], [check])


def build_args(func: CFunc) -> tuple[list[Arg], list[Param]]:
    """Return the Swift parameters and the C result pointers of a function."""
    args: list[Arg] = []
    results: list[Param] = []
    items = [p for p in func.params if p.name != "detail"]
    skip = False
    for i, param in enumerate(items):
        if skip:
            skip = False
            continue
        following = items[i + 1] if i + 1 < len(items) else None
        paired = bool(following and following.ctype == "size_t" and following.name[0] == "n")
        if "*" not in param.ctype:
            args.append(scalar_arg(param))
        elif paired and following:
            shared = SHARED_LENGTH.get(param.name)
            args.append(array_arg(param, following.name, shared))
            skip = True
        elif param.ctype.startswith("const ") or "Peak" in param.ctype or "uint64" in param.ctype:
            args.append(pointer_arg(func, param))
        else:
            results.append(param)
    return args, results


def has_scalar_of_type(func: CFunc) -> bool:
    """Tell whether a parameter has the float type of the function, so overloading works."""
    word = "float" if is_single(func.symbol) else "double"
    peak = "_f32" if is_single(func.symbol) else "RmConvPeak *"
    return any(
        re.search(rf"\b{word}\b", p.ctype) or (p.name != "detail" and "Peak" in p.ctype and peak in p.ctype + "*")  # noqa: E501
        for p in func.params
    )
