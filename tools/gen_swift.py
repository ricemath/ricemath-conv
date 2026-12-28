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
            body.append(f"for i in 0..<min(Int(result0), {n}.count) {{ {n}[i] = {peak[2]}({n}C[i]) }}")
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


def guide_sections(text: str) -> dict[str, tuple[str, str]]:
    """Return the guide sections as a map from a plain name to the raw name and body."""
    found = {}
    pattern = r"^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)"
    for match in re.finditer(pattern, text, re.MULTILINE | re.DOTALL):
        raw = match[1].strip("` ").removesuffix("()")
        found.setdefault(norm(raw), (raw, match[2]))
    return found


def labelled(body: str) -> dict[str, str]:
    """Return the labelled paragraphs of a guide section."""
    found = {}
    pattern = r"^\*\*([^*]+):\*\*[ \t]*(.*?)(?=^\*\*[^*]+:\*\*|\Z)"
    for match in re.finditer(pattern, body, re.MULTILINE | re.DOTALL):
        found[match[1]] = match[2].strip()
    return found


def own_labels(key: str, func: CFunc) -> dict[str, str]:
    """Return the labelled text of a function that the guide does not have."""
    if key in OWN_TEXT:
        plain, inputs, result = OWN_TEXT[key]
    else:
        plain, inputs, result = func.doc, "See the C header.", "See the C header."
    return {"In plain words": plain, "Inputs": f"\n\n- {inputs}", "Result": result}


def table_cell(text: str) -> str:
    """Return text that is safe inside one table cell."""
    return " ".join(text.replace(".len()", ".count").split()).replace("|", "/")


def table_row(name: str, labels: dict[str, str]) -> str:
    """Return the table line of one function."""
    bullets = [line[2:] for line in labels.get("Inputs", "").splitlines() if line.startswith("- ")]
    inputs = "; ".join(bullet.split(";")[0].rstrip(".") for bullet in bullets) or "none"
    result = re.split(r"(?<=\.) ", labels.get("Result", ""))[0]
    return f"| `{name}` | {table_cell(inputs)} | {table_cell(result)} |"


def calls_of(func: CFunc) -> str:
    """Return the Swift signature of a wrapper for the page."""
    if not func.params or func.params[-1].name != "detail":
        return {"error_kind": "errorKind(_ code: Int32) -> ConvErrorKind"}.get(
            base_name(func.symbol), f"{camel(base_name(func.symbol))}() -> String"
        )
    args, results = build_args(func)
    decl = ", ".join(a.decl for a in args)
    ret = result_type(results)
    arrow = "" if ret == "()" else f" -> {ret}"
    return f"func {swift_name(func)}({decl}) throws{arrow}"


def section(name: str, calls: list[str], labels: dict[str, str]) -> str:
    """Return the page section of one function."""
    out = [f"### {name}", ""]
    out.append("**Call:** " + "; ".join(f"`{call}`" for call in calls))
    for label in KEPT_LABELS:
        if label in labels:
            text = labels[label].replace(".len()", ".count")
            sep = "" if text.startswith("\n") else " "
            out.append(f"\n**{label}:**{sep}{text}")
    return "\n".join(out) + "\n"


def render_block(funcs: list[CFunc], guide: dict[str, tuple[str, str]]) -> str:
    """Return the text between the two markers of the page."""
    groups: dict[str, list[CFunc]] = {}
    for func in funcs:
        groups.setdefault(camel(base_name(func.symbol)), []).append(func)
    rows = ["| Function | Inputs | Result |", "| --- | --- | --- |"]
    sections = []
    for name, group in groups.items():
        key = norm(name)
        labels = labelled(guide[key][1]) if key in guide else own_labels(key, group[0])
        rows.append(table_row(name, labels))
        sections.append(section(name, [calls_of(f) for f in group], labels))
    used = {norm(name) for name in groups}
    omitted = [raw for key, (raw, _) in guide.items() if key not in used]
    tail = "Not in this language: " + ", ".join(omitted) + "\n"
    return "\n".join(rows) + "\n\n" + "\n".join(sections) + "\n" + tail


def replace_block(page: str, block: str) -> str:
    """Return the page with the text between the markers replaced."""
    start = page.index(BEGIN) + len(BEGIN)
    stop = page.index(END)
    return page[:start] + "\n" + block + page[stop:]


def outputs(root: Path) -> dict[Path, str]:
    """Return each file that the generator writes, with its text."""
    funcs = parse_header((root / HEADER_FILE).read_text(encoding="utf-8"))
    guide = guide_sections((root / GUIDE).read_text(encoding="utf-8"))
    page = (root / PAGE).read_text(encoding="utf-8")
    return {
        root / OUT_FILE: render_swift(funcs),
        root / PAGE: replace_block(page, render_block(funcs, guide)),
    }


def main() -> None:
    """Write the files, or with `--check` compare them."""
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    root = Path(__file__).resolve().parent.parent
    check = "--check" in sys.argv[1:]
    bad = []
    for path, text in outputs(root).items():
        current = path.read_text(encoding="utf-8") if path.is_file() else None
        if current == text:
            continue
        if check:
            bad.append(path.relative_to(root).as_posix())
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    if bad:
        message = "gen_swift: out of date, run tools/gen_swift.py: " + ", ".join(bad)
        raise SystemExit(message)


if __name__ == "__main__":
    main()
