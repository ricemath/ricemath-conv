"""Write the Kotlin wrapper files and the function table of the Kotlin page.

The wrapper is a thin layer over the Java class `Conv`. The generator reads the Java
source, so a new Java method gets a Kotlin wrapper at the next run. With `--check` it
writes nothing and fails when a file differs from what it would write.
"""

import re
import sys
from pathlib import Path
from typing import NamedTuple

JAVA_FILE = "java/src/main/java/com/ricemath/conv/Conv.java"
KOTLIN_DIR = "kotlin/src/main/kotlin/com/ricemath/conv/kotlin"
GUIDE = "docs/pages/functions.md"
PAGE = "kotlin/README.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
HEADER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
KOTLIN_PACKAGE = "com.ricemath.conv.kotlin"

TYPES = {
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "long[]": "LongArray",
    "long": "Long",
    "int": "Int",
    "double": "Double",
    "float": "Float",
    "String": "String",
    "Peak[]": "Array<Peak?>",
    "PeakF32[]": "Array<PeakF32?>",
    "Peak": "Peak",
    "PeakF32": "PeakF32",
    "ConvException.Kind": "com.ricemath.conv.ConvException.Kind",
}
HARD_KEYWORDS = {
    "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in",
    "interface", "is", "null", "object", "package", "return", "super", "this", "throw",
    "true", "try", "typealias", "typeof", "val", "var", "when", "while",
}  # fmt: skip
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
    """One parameter of a Java method."""

    jtype: str
    name: str


class Method(NamedTuple):
    """One public static method of the Java class."""

    name: str
    ret: str
    params: list[Param]
    doc: str


def norm(name: str) -> str:
    """Return a name without case and punctuation."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def parse_methods(text: str) -> list[Method]:
    """Read the public static methods and their Javadoc from the Java text."""
    pattern = re.compile(
        r"/\*\*((?:(?!\*/).)*)\*/"
        r"(?:\s*//[^\n]*|\s*@[^\n]*)*"
        r"\s*public static ([\w.\[\]]+) (\w+)\(([^)]*)\) \{",
        re.DOTALL,
    )
    methods = []
    for match in pattern.finditer(text):
        doc, ret, name, raw = match.groups()
        params = []
        for item in filter(None, (part.strip() for part in raw.split(","))):
            jtype, pname = item.rsplit(" ", 1)
            params.append(Param(jtype, pname))
        methods.append(Method(name, ret, params, doc))
    return methods


def kotlin_type(jtype: str) -> str:
    """Return the Kotlin type of a Java type."""
    if jtype not in TYPES:
        message = f"unknown Java type: {jtype}"
        raise SystemExit(message)
    return TYPES[jtype]


def ident(name: str) -> str:
    """Return a name that Kotlin accepts as an identifier."""
    return f"`{name}`" if name in HARD_KEYWORDS else name


def doc_lines(doc: str) -> list[str]:
    """Return the Javadoc text as plain lines with Kotlin tags."""
    lines = []
    for raw in doc.splitlines():
        line = re.sub(r"^\s*\*?\s?", "", raw).rstrip()
        line = re.sub(r"\{@code ([^}]*)\}", r"`\1`", line)
        lines.append(line)
    while lines and not lines[0]:
        lines.pop(0)
    while lines and not lines[-1]:
        lines.pop()
    return [line for i, line in enumerate(lines) if line or (i and lines[i - 1])]


def kdoc(method: Method) -> str:
    """Return the KDoc comment of a wrapper."""
    out = ["/**"]
    out.extend(f" * {line}".rstrip() for line in doc_lines(method.doc))
    out.append(" */")
    return "\n".join(out)


def signature(method: Method) -> str:
    """Return the Kotlin signature of a wrapper, without the body."""
    parts = []
    for param in method.params:
        text = f"{ident(param.name)}: {kotlin_type(param.jtype)}"
        if param.name == "mode" and param.jtype == "int":
            text += " = 0"
        parts.append(text)
    return f"fun {method.name}({', '.join(parts)}): {kotlin_type(method.ret)}"


def render_wrapper(methods: list[Method]) -> str:
    """Return the text of the wrapper source file."""
    out = [
        HEADER + "// Each function calls the Java class of the same name and does nothing else.\n",
        f"package {KOTLIN_PACKAGE}\n",
        "import com.ricemath.conv.Conv as JavaConv\n",
    ]
    for method in methods:
        args = ", ".join(ident(param.name) for param in method.params)
        body = f"{signature(method)} =\n    JavaConv.{method.name}({args})"
        out.append(f"{kdoc(method)}\n{body}\n")
    return "\n".join(out)


def render_types() -> str:
    """Return the text of the source file with the result types."""
    return (
        HEADER
        + "\n"
        + f"package {KOTLIN_PACKAGE}\n\n"
        + "/** One peak found in a curve (double precision); read it by field name. */\n"
        + "typealias Peak = com.ricemath.conv.Peak\n\n"
        + "/** One peak found in a curve (single precision); read it by field name. */\n"
        + "typealias PeakF32 = com.ricemath.conv.PeakF32\n\n"
        + "/** The error that every call throws when the library rejects an argument. */\n"
        + "typealias ConvException = com.ricemath.conv.ConvException\n\n"
        + "/** The kind of an error: `error.kind()` gives one of these. */\n"
        + "typealias ConvErrorKind = com.ricemath.conv.ConvException.Kind\n"
    )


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


def kotlin_words(text: str) -> str:
    """Return guide text with the Kotlin spelling of a length."""
    return text.replace(".len()", ".size")


def own_labels(key: str) -> dict[str, str]:
    """Return the labelled text of a function that the guide does not have."""
    plain, inputs, result = OWN_TEXT[key]
    return {"In plain words": plain, "Inputs": f"\n\n- {inputs}", "Result": result}


def table_cell(text: str) -> str:
    """Return text that is safe inside one table cell."""
    return " ".join(text.split()).replace("|", "/")


def table_row(name: str, labels: dict[str, str]) -> str:
    """Return the table line of one function."""
    bullets = [line[2:] for line in labels.get("Inputs", "").splitlines() if line.startswith("- ")]
    inputs = "; ".join(bullet.split(";")[0].rstrip(".") for bullet in bullets) or "none"
    result = re.split(r"(?<=\.) ", labels.get("Result", ""))[0]
    return f"| `{name}` | {table_cell(kotlin_words(inputs))} | {table_cell(kotlin_words(result))} |"


def section(name: str, calls: list[str], labels: dict[str, str]) -> str:
    """Return the page section of one function."""
    out = [f"### {name}", ""]
    out.append("**Call:** " + "; ".join(f"`{call}`" for call in calls))
    for label in KEPT_LABELS:
        if label in labels:
            text = kotlin_words(labels[label])
            sep = "" if text.startswith("\n") else " "
            out.append(f"\n**{label}:**{sep}{text}")
    return "\n".join(out) + "\n"


def render_block(methods: list[Method], guide: dict[str, tuple[str, str]]) -> str:
    """Return the text between the two markers of the page."""
    groups: dict[str, list[Method]] = {}
    for method in methods:
        groups.setdefault(method.name.removesuffix("F32"), []).append(method)
    rows = ["| Function | Inputs | Result |", "| --- | --- | --- |"]
    sections = []
    for name, group in groups.items():
        key = norm(name)
        labels = labelled(guide[key][1]) if key in guide else own_labels(key)
        rows.append(table_row(name, labels))
        sections.append(section(name, [signature(m) for m in group], labels))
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
    methods = parse_methods((root / JAVA_FILE).read_text(encoding="utf-8"))
    guide = guide_sections((root / GUIDE).read_text(encoding="utf-8"))
    page = (root / PAGE).read_text(encoding="utf-8")
    base = root / KOTLIN_DIR
    return {
        base / "Conv.kt": render_wrapper(methods),
        base / "Types.kt": render_types(),
        root / PAGE: replace_block(page, render_block(methods, guide)),
    }


def main() -> None:
    """Write the files, or with `--check` compare them."""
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
        message = "gen_kotlin: out of date, run tools/gen_kotlin.py: " + ", ".join(bad)
        raise SystemExit(message)


if __name__ == "__main__":
    main()
