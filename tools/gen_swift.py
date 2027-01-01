"""Write the Swift wrapper file and the function table of the Swift page.

The generator reads the C header `capi/include/ricemath_conv.h`, so a new C function gets a
Swift wrapper at the next run. With `--check` it writes nothing and fails when a file differs
from what it would write.
"""

import importlib
import re
import sys
from pathlib import Path
from typing import NamedTuple

HEADER_FILE = "capi/include/ricemath_conv.h"
OUT_FILE = "swift/Sources/RiceMathConv/Functions.swift"
GUIDE = "docs/pages/functions.md"
PAGE = "swift/README.md"
sys.path.insert(0, str(Path(__file__).resolve().parent))
KOTLIN = importlib.import_module("gen_kotlin")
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
        r"(?:/\*\s*((?:(?!\*/).)*?)\s*\*/\n)?(?:const char \*|int32_t )(rm_conv_\w+)\(([^)]*)\);",
        re.DOTALL,
    )
    found = []
    for match in pattern.finditer(text):
        doc, symbol, raw = match.groups()
        # the forms of this language come with its own task
        if symbol.endswith(("_ratio", "_i64")) and symbol.rsplit("_", 1)[0] + "(" in text:
            continue
        params = []
        for item in filter(None, (part.strip() for part in raw.split(","))):
            if item == "void":
                continue
            ctype, name = item.rsplit(None, 1)
            if name.startswith("*"):
                ctype, name = ctype + " *", name.lstrip("*")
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


def array_arg(param: Param, shared: str | None) -> Arg:
    """Return the Swift parameter of a pointer and its length."""
    name, scalar = ident(param.name), param.ctype.replace("const ", "").strip(" *")
    const = param.ctype.startswith("const ")
    count = shared or f"{name}Count"
    pre = [] if shared else [f"let {name}Count = {name}.count"]
    if scalar.startswith("RmConvComplex"):
        elem = "Float" if scalar.endswith("_f32") else "Double"
        decl = f"{name}: inout [{elem}]"
        return Arg(decl, [f"{name}Pointer", f"{name}Length"], [])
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
    check = f'try requireCount({name}.count, {count}, "{param.name}")'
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
            args.append(array_arg(param, shared))
            skip = True
        elif param.ctype.startswith("const ") or "Peak" in param.ctype or "uint64" in param.ctype:
            args.append(pointer_arg(func, param))
        else:
            results.append(param)
    return args, results


def has_float_param(func: CFunc) -> bool:
    """Tell whether a parameter has the float type of the function, so overloading works."""
    pattern = r"\bfloat\b|_f32" if is_single(func.symbol) else r"\bdouble\b|RmConvPeak\b|Complex\b"
    return any(re.search(pattern, p.ctype) for p in func.params if p.name != "detail")


def swift_name(func: CFunc) -> str:
    """Return the Swift function name; a function with no float parameter keeps an F32 ending."""
    name = camel(base_name(func.symbol))
    if is_single(func.symbol) and not has_float_param(func):
        name += "F32"
    return name


def result_type(results: list[Param]) -> str:
    """Return the Swift return type for the C result pointers."""
    kinds = [SCALARS[r.ctype.strip(" *")] for r in results]
    if not kinds:
        return "()"
    if len(kinds) == 1:
        return kinds[0]
    return f"Uncertain<{kinds[0]}>"


def call_text(func: CFunc, args: list[Arg], results: list[Param]) -> str:
    """Return the text of the call of the C function."""
    out = []
    items = [p for p in func.params if p.name != "detail"]
    mapped = iter(args)
    skip = False
    for i, param in enumerate(items):
        if skip:
            skip = False
            continue
        following = items[i + 1] if i + 1 < len(items) else None
        if param in results:
            out.append(f"&result{results.index(param)}")
            continue
        arg = next(mapped)
        out.extend(arg.call)
        if "*" in param.ctype and following and following.ctype == "size_t":
            skip = following.name[0] == "n"
    out.append("&detail")
    return f"{func.symbol}({', '.join(out)})"


def render_function(func: CFunc) -> str:
    """Return the Swift text of one wrapper."""
    args, results = build_args(func)
    name = swift_name(func)
    decl = ", ".join(a.decl for a in args)
    ret = result_type(results)
    lines = [f"/// {func.doc or 'Calls `' + func.symbol + '`.'}".replace("\n", " ")]
    lines.append("/// Throws `ConvError` when the library rejects an argument.")
    arrow = "" if ret == "()" else f" -> {ret}"
    lines.append(f"public func {name}({decl}) throws{arrow} {{")
    body = [line for a in args for line in a.pre]
    body.append("var detail = RmConvErrorDetail()")
    for i, res in enumerate(results):
        body.append(f"var result{i}: {SCALARS[res.ctype.strip(' *')]} = 0")
    call = call_text(func, args, results)
    complex_args = [a for a in args if a.call and a.call[0].endswith("Pointer")]
    if complex_args:
        arg = complex_args[0].call[0].removesuffix("Pointer")
        helper = "withComplex32" if "Float" in complex_args[0].decl else "withComplex64"
        body.append(f"let code = {helper}(&{arg}) {{ {arg}Pointer, {arg}Length in {call} }}")
    else:
        body.append(f"let code = {call}")
    body.append("try check(code, detail)")
    for arg in args:
        peak = re.match(r"(\w+): inout \[(Peak\w*)\]", arg.decl)
        if peak:
            n = peak[1]
            limit = f"min(Int(result0), {n}.count)"
            body.append(f"for i in 0..<{limit} {{ {n}[i] = {peak[2]}({n}C[i]) }}")
    if len(results) == 1:
        body.append("return result0")
    elif len(results) == 2:
        body.append("return Uncertain(value: result0, standardDeviation: result1)")
    lines.extend(f"    {line}" for line in body)
    lines.append("}")
    return "\n".join(lines) + "\n"


def render_extras() -> str:
    """Return the three functions that have no detail argument."""
    return (
        "/// Gives the kind of a native error code.\n"
        "public func errorKind(_ code: Int32) -> ConvErrorKind {\n"
        "    ConvErrorKind(rawValue: rm_conv_error_kind(code)) ?? .unknownError\n}\n\n"
        "/// Gives the name of the kind of a native error code.\n"
        "public func errorKindName(_ code: Int32) -> String {\n"
        "    String(cString: rm_conv_error_kind_name(code))\n}\n\n"
        "/// Tells the version of the native library.\n"
        "public func version() -> String {\n"
        "    String(cString: rm_conv_version())\n}\n"
    )


def render_swift(funcs: list[CFunc]) -> str:
    """Return the text of the generated Swift source file."""
    parts = [BANNER + "// One wrapper for each C function that has a detail argument.\n"]
    parts.append("import CRiceMathConv\n")
    parts.extend(render_function(f) for f in funcs if f.params and f.params[-1].name == "detail")
    parts.append(render_extras())
    return "\n".join(parts)


def own_labels(key: str, func: CFunc) -> dict[str, str]:
    """Return the labelled text of a function that the guide does not have."""
    fallback = (func.doc, "See the C header.", "See the C header.")
    plain, inputs, result = O
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 3914 bytes)
