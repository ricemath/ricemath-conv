"""Generate the PHP package files from the C header (standard library only)."""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_conv.h"
GUIDE = ROOT / "docs/pages/functions.md"
README = ROOT / "php/README.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
HIDDEN = {"scratch", "work", "lane", "history"}
PROTO = re.compile(r"^(?:int32_t |const char \*)(rm_conv_\w+)\((.*)\);$")
PARAM = re.compile(r"^(const )?([A-Za-z0-9_]+) (\*?)(\w+)$")
UNCERTAIN_KEYS = ({"out", "outStd"}, {"value", "outStd"}, {"score", "scoreStd"})
FALLBACK = {
    "error_kind_name": ("code: error code, no unit", "string: the name of the error kind"),
    "version": ("none", "string: the version of the C library"),
}


@dataclass
class Param:
    """One C parameter."""

    name: str
    ctype: str
    pointer: bool
    const: bool


@dataclass
class Func:
    """One C function with its PHP descriptor."""

    symbol: str
    params: list[Param]
    text: bool = False
    desc: list[list[str]] = field(default_factory=list)

    @property
    def base(self) -> str:
        """Return the symbol without prefix and without the f32 suffix."""
        return self.symbol.removeprefix("rm_conv_").removesuffix("_f32")

    @property
    def single(self) -> bool:
        """Return true for the float (f32) form."""
        return self.symbol.endswith("_f32")


def camel(name: str) -> str:
    """Return lowerCamelCase for a snake_case name."""
    head, *rest = name.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in rest)


def php_name(func: Func) -> str:
    """Return the PHP method name."""
    return camel(func.base) + ("F32" if func.single else "")


def parse_param(text: str) -> Param:
    """Parse one C parameter declaration."""
    match = PARAM.match(text.strip())
    if match is None:
        message = f"cannot parse parameter: {text}"
        raise ValueError(message)
    const, ctype, star, name = match.groups()
    return Param(name, ctype, bool(star), bool(const))


def parse_header(text: str) -> tuple[list[str], list[Func]]:
    """Return the typedef lines and the functions of the header."""
    types, funcs = [], []
    for line in text.splitlines():
        if line.startswith("typedef struct"):
            types.append(line)
        match = PROTO.match(line)
        if match:
            raw = [] if match[2] == "void" else match[2].split(",")
            params = [parse_param(item) for item in raw]
            funcs.append(Func(match[1], params, text=line.startswith("const char")))
    return types, funcs


def count_name(param: Param, sizes: set[str]) -> str | None:
    """Return the name of the size parameter that counts a pointer, or None."""
    for candidate in ("n" + param.name, "nout" if param.name.startswith("out_") else ""):
        if candidate in sizes:
            return candidate
    return None


def describe_params(func: Func) -> list[list[str]]:
    """Build the descriptor list: role, PHP name, C type, link."""
    sizes = {p.name for p in func.params if not p.pointer and p.ctype == "size_t"}
    counted = {count_name(p, sizes): p.name for p in func.params if p.pointer and p.const}
    return [describe_one(param, sizes, counted) for param in func.params]


def describe_one(param: Param, sizes: set[str], counted: dict[str | None, str]) -> list[str]:
    """Build the descriptor of one parameter."""
    name = camel(param.name)
    if param.ctype == "RmConvErrorDetail":
        return ["detail", name, param.ctype, ""]
    if not param.pointer:
        if param.name in counted:
            return ["len", name, param.ctype, camel(counted[param.name])]
        return ["scalar", name, param.ctype, ""]
    counter = count_name(param, sizes)
    if param.const:
        role = "struct" if param.ctype.startswith("RmConv") else "array"
        return [role, name, param.ctype, "counted" if counter else "fixed"]
    if counter:
        return ["buf", name, param.ctype, camel(counter)]
    return ["out", name, param.ctype, ""]


def visible(func: Func) -> list[tuple[str, str]]:
    """Return the PHP parameters (type, name) of a function in C order."""
    result = []
    for role, name, ctype, _link in func.desc:
        if role == "array":
            result.append(("array", name))
        elif role == "struct":
            result.append(("Peak", name))
        elif role == "scalar":
            result.append(("float" if ctype in {"double", "float"} else "int", name))
    return result


def outputs(func: Func) -> list[str]:
    """Return the names of the returned outputs."""
    bufs = [d[1] for d in func.desc if d[0] == "buf" and d[1] not in HIDDEN]
    if "kernel" in bufs and len(bufs) > 1:
        bufs.remove("kernel")
    outs = [d[1] for d in func.desc if d[0] == "out" and (d[1] != "written" or not bufs)]
    return sorted(bufs + outs, key=lambda name: name.endswith("Std"))


def returns(func: Func) -> str:
    """Return the PHP return shape: scalar, array, uncertain or result."""
    names = outputs(func)
    if func.text:
        return "string"
    if any(set(names) == keys for keys in UNCERTAIN_KEYS):
        return "Uncertain"
    if len(names) == 1:
        return scalar_shape(func, names[0]) if no_buffer(func) else "array"
    return "Result"


def scalar_shape(func: Func, name: str) -> str:
    """Return int or float for a single scalar output."""
    for role, pname, ctype, _link in func.desc:
        if role == "out" and pname == name:
            return "float" if ctype in {"double", "float"} else "int"
    return "array"


def no_buffer(func: Func) -> bool:
    """Return true when the function has no visible output buffer."""
    return not any(d[0] == "buf" and d[1] not in HIDDEN for d in func.desc)


def php_literal(items: list[list[str]]) -> str:
    """Return a PHP array literal for the descriptors."""
    rows = ["[" + ", ".join(f"'{cell}'" for cell in row) + "]" for row in items]
    return "[" + ", ".join(rows) + "]"


def render_signatures(funcs: list[Func]) -> str:
    """Return the PHP source of the signature table."""
    lines = [
        "<?php",
        "// DO NOT EDIT: generated by tools/gen_php.py from capi/include/ricemath_conv.h.",
        "declare(strict_types=1);",
        "namespace RiceMath\\Conv;",
        "/** @internal Signature table of the C functions. */",
        "final class Signatures",
        "{",
        "    public const TABLE = [",
    ]
    for func in funcs:
        outs = ", ".join(f"'{n}'" for n in outputs(func))
        lines.append(
            f"        '{php_name(func)}' => ['symbol' => '{func.symbol}', "
            f"'text' => {str(func.text).lower()}, 'outputs' => [{outs}], "
            f"'returns' => '{returns(func)}', 'params' => {php_literal(func.desc)}],"
        )
    lines += ["    ];", "}", ""]
    return "\n".join(lines)


def render_conv(funcs: list[Func]) -> str:
    """Return the PHP source of the wrapper class."""
    lines = [
        "<?php",
        "// DO NOT EDIT: generated by tools/gen_php.py from capi/include/ricemath_conv.h.",
        "declare(strict_types=1);",
        "namespace RiceMath\\Conv;",
        "/** Static wrappers of the C functions. See the page php/README.md. */",
        "final class Conv",
        "{",
    ]
    for func in funcs:
        params = ", ".join(f"{kind} ${name}" for kind, name in visible(func))
        shape = returns(func)
        ret = shape
        lines += [
            f"    /** Call {func.symbol}. */",
            f"    public static function {php_name(func)}({params}): {ret}",
            "    {",
            f"        return Native::call('{php_name(func)}', get_defined_vars());",
            "    }",
        ]
    lines += ["}", ""]
    return "\n".join(lines)


def render_declarations(types: list[str], funcs: list[Func], header: str) -> str:
    """Return the FFI declarations: no preprocessor lines, each type once."""
    lines = ["/* DO NOT EDIT: generated by tools/gen_php.py from the C header. */"]
    lines += list(dict.fromkeys(types))
    for line in header.splitlines():
        match = PROTO.match(line)
        if match:
            lines.append(re.sub(r"\bcomplex\b", "complex_flag", line))
    del funcs
    return "\n".join(lines) + "\n"


def guide_sections() -> dict[str, dict[str, str]]:
    """Read the plain words, inputs and result of each function of the guide."""
    text = GUIDE.read_text(encoding="utf-8")
    found = {}
    pattern = r"^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)"
    for match in re.finditer(pattern, text, re.MULTILINE | re.DOTALL):
        name, body = match.groups()
        plain = re.search(
            r"\*\*In plain words:\*\*[ \t]*(?:\n)?([^\n]+(?:\n(?!\n|\*\*|#)[^\n]+)*)", body
        )
        inputs = re.search(r"\*\*Inputs:\*\*\n\n((?:- [^\n]*\n?)+)", body)
        result = re.search(r"\*\*Result:\*\* ([^\n]+)", body)
        found.setdefault(
            name.strip("` "),
            {
                "plain": plain[1].strip() if plain else "",
                "inputs": inputs[1] if inputs else "",
                "result": result[1] if result else "",
            },
        )
    return found


def short_inputs(bullets: str) -> str:
    """Return one line from the bullets of the guide."""
    parts = []
    for line in bullets.splitlines():
        clause = line.removeprefix("- ").split(";")[0].replace("|", "/")
        parts.append(clause.strip())
    return "; ".join(parts)


def unit_of(bullets: str, name: str) -> str:
    """Return the unit that the guide gives to an output name."""
    for line in bullets.splitlines():
        if f"`{name}`" in line.split(":")[0]:
            match = re.search(r"in `([^`]+)`", line)
            if match:
                return match[1]
    return ""


def group_forms(funcs: list[Func]) -> dict[str, list[Func]]:
    """Group the f32 and uncertain forms under the base function."""
    bases = {f.base for f in funcs}
    groups: dict[str, list[Func]] = {}
    for func in funcs:
        key = func.base
        if key.endswith("_u") and key.removesuffix("_u") in bases:
            key = key.removesuffix("_u")
        groups.setdefault(key, []).append(func)
    return groups


def named_unit(name: str, bullets: str) -> str:
    """Return an output name with its unit, when the guide gives one."""
    unit = unit_of(bullets, name)
    return f"`{name}` in `{unit}`" if unit else f"`{name}`"


def result_text(func: Func, guide: dict[str, str]) -> str:
    """Describe the PHP result of the first form of a group."""
    names = outputs(func)
    shape = returns(func)
    bullets = guide.get("inputs", "")
    units = ", ".join(named_unit(n, bullets) for n in names)
    if shape in {"int", "float"}:
        first = guide.get("result", "").split(". ")[0].rstrip(".")
        return f"`{shape}`: {units}. {first}.".replace("..", ".")
    return f"`{shape}`: {units}"


def snake(name: str) -> str:
    """Return snake_case for a lowerCamelCase name."""
    return re.sub(r"([A-Z])", lambda m: "_" + m[1].lower(), name)


def input_cell(func: Func, bullets: str) -> str:
    """Describe the PHP parameters of a function with the units of the guide."""
    known = {}
    for line in bullets.splitlines():
        head, _, rest = line.removeprefix("- ").partition(":")
        for name in re.findall(r"`(\w+)`", head):
            known[name] = rest.split(";")[0].strip()
    parts = []
    for kind, name in visible(func):
        note = known.get(snake(name), "")
        parts.append(f"`{name}` ({kind}): {note}" if note else f"`{name}` ({kind})")
    return "; ".join(parts).replace("|", "/") or "none"


def table_row(key: str, forms: list[Func], guide: dict[str, dict[str, str]]) -> str:
    """Return one line of the function table."""
    entry = guide.get(key, {})
    names = ", ".join(f"`{php_name(f)}`" for f in forms)
    if key in FALLBACK:
        inputs, result = FALLBACK[key]
    else:
        inputs = input_cell(forms[0], entry.get("inputs", ""))
        result = result_text(forms[0], entry)
    return f"| {names} | {inputs} | {result} |"


def section(key: str, forms: list[Func], entry: dict[str, str]) -> list[str]:
    """Return the page section of one function."""
    calls = ", ".join(f"`Conv::{php_name(f)}({sig(f)})`" for f in forms[:1])
    return [
        f"### {key}",
        "",
        f"**In plain words:** {entry['plain']}",
        "",
        f"**Call:** {calls}. The other forms: "
        + ", ".join(f"`{php_name(f)}`" for f in forms[1:])
        + ".",
        "",
    ]


def sig(func: Func) -> str:
    """Return the PHP parameter list as text."""
    return ", ".join(f"{kind} ${name}" for kind, name in visible(func))


def render_page_block(funcs: list[Func]) -> str:
    """Return the generated text between the page markers."""
    guide = guide_sections()
    groups = group_forms(funcs)
    by_base: dict[str, list[Func]] = {}
    for func in funcs:
        by_base.setdefault(func.base, []).append(func)
    lines = [BEGIN, ""]
    omitted = [name for name in guide if name not in by_base]
    lines += ["Not in this language: " + ", ".join(omitted), ""]
    lines += ["| Function | Inputs | Result |", "| --- | --- | --- |"]
    lines += [table_row(k, v, guide) for k, v in groups.items()]
    lines.append("")
    for key in guide:
        if key in by_base:
            lines += section(key, by_base[key], guide[key])
    lines.append(END)
    return "\n".join(lines)


def render_readme(text: str, block: str) -> str:
    """Return the page text with the generated block replaced."""
    start, end = text.find(BEGIN), text.find(END)
    if start < 0 or end < 0:
        return text
    return text[:start] + block + text[end + len(END) :]


def outputs_of(root: Path) -> dict[Path, str]:
    """Return every generated file with its text."""
    header = HEADER.read_text(encoding="utf-8")
    types, funcs = parse_header(header)
    for func in funcs:
        func.desc = describe_params(func)
    files = {
        root / "php/src/declarations.h": render_declarations(types, funcs, header),
        root / "php/src/Signatures.php": render_signatures(funcs),
        root / "php/src/Conv.php": render_conv(funcs),
    }
    page = root / "php/README.md"
    if page.is_file():
        files[page] = render_readme(page.read_text(encoding="utf-8"), render_page_block(funcs))
    return files


def main(argv: list[str]) -> int:
    """Write the generated files, or compare them with --check."""
    files = outputs_of(ROOT)
    if "--check" in argv:
        stale = [str(p) for p, t in files.items() if p.read_text(encoding="utf-8") != t]
        for name in stale:
            print(f"stale generated file: {name}")
        return 1 if stale else 0
    for path, text in files.items():
        path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
