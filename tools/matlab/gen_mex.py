"""Generate MEX adapters and namespace wrappers from the C header."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "matlab/generated"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


def vector_lengths(name: str, params: list[str], call: dict[str, str]) -> list[str]:
    """Size output and workspace through the core length helpers."""
    lines = []
    length = "nx"
    if "batch" in name:
        lines += ["    size_t nout = 0; size_t longest = 0;",
                  f"    for (size_t i = 0; i < {call['nlens']}; ++i) {{",
                  "        nout = add_size(nout, output_size(lens[i], nk, mode, &detail));",
                  "        if (lens[i] > longest) { longest = lens[i]; }", "    }"]
        length = "longest"
    elif "axis" in name:
        lines += [f"    if ({call['nshape']} != 2) {{",
                  ('        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", '
                   '"Invalid shape or axis");'),
                  "    }", "    const size_t longest = axis > 1 ? 0 : shape[axis];",
                  ("    const size_t nout = mul_size(output_size(longest, nk, mode, &detail), "
                   "axis > 1 ? 0 : shape[1 - axis]);")]
        length = "longest"
    elif "mode" in call:
        lines.append("    const size_t nout = output_size(nx, nk, mode, &detail);")
    elif name in {"overlap_save", "direct_fir"}:
        lines.extend(("    const size_t total = add_size(nx, nk);",
                      "    const size_t nout = total == 0 ? 0 : total - 1;"))
    elif "double *out" in params:
        lines.append("    const size_t nout = nx;")
    if "RmConvComplex *scratch" in params:
        if name == "overlap_save":
            helper_args = "nk, block"
            helper = "stream_scratch_len"
        elif "y" in call:
            helper_args, helper = "nx", "wiener_scratch_len"
        else:
            helper_args = f"{length}, nk"
            helper = "oa_scratch_len" if name.startswith("oa") else "fft_scratch_len"
        guard = ("if (detail.code == 0 && longest != 0) "
                 if "batch" in name else "if (detail.code == 0) ")
        lines.extend(("    size_t nscratch = 0;",
                      (f"    {guard}{{ (void)rm_conv_{helper}({helper_args}, "
                       "&nscratch, &detail); }")))
    elif name == "richardson_lucy":
        lines.extend(("    const size_t nscratch = mul_size(nx, 2);",
                      "    size_t checked_length = 0;",
                      "    (void)rm_conv_wiener_scratch_len(nx, &checked_length, &detail);"))
    return lines


def typed_vector(name: str, params: list[str], inputs: list[tuple[str, str]],
                 precision: tuple[str, str, str]) -> str:
    """Render one precision of a vector adapter."""
    suffix, real, complex_type = precision
    lines, call, free = [], {}, []
    for i, (kind, arg) in enumerate(inputs):
        if "const" in kind:
            ctype = "size_t" if "size_t" in kind else real
            lines.append(f"    {ctype} *{arg} = input(a[{i}], {str(bool(suffix)).lower()}, "
                         f"{str(ctype == 'size_t').lower()});")
            free.append(arg)
            call[arg] = arg
            call[f"n{arg}"] = f"mxGetNumberOfElements(a[{i}])"
        else:
            value = (f"scalar(a[{i}], {str(kind == 'size_t').lower()})"
                     if kind in {"size_t", "int32_t"} else f"real_scalar(a[{i}])")
            ctype = real if kind == "double" else kind
            cast = "" if ctype == "double" else f"({ctype})"
            lines.append(f"    const {ctype} {arg} = {cast}{value};")
            call[arg] = arg
    nx, nk = call.get("nx", call.get("ny")), call["nk"]
    lines += [f"    const size_t nx = {nx}, nk = {nk};", "    size_t written = 0;",
              "    RmConvErrorDetail detail = {0};"]
    call["ny" if "y" in call else "nx"], call["nk"] = "nx", "nk"
    lines += vector_lengths(name, params, call)
    lines += ["    if (detail.code != 0) {", "        *failure = detail;"]
    lines += [f"        mxFree({arg});" for arg in free]
    lines += ["        return mxCreateDoubleMatrix(0, 0, mxREAL);", "    }"]
    for arg, count, ctype in (("scratch", "nscratch",
                               real if name == "richardson_lucy" else complex_type),
                              ("history", "nk == 0 ? 0 : nk - 1", real),
                              ("lane", "add_size(nx, nout)", real), ("out", "nout", real)):
        if not any(p.endswith(f"*{arg}") for p in params):
            continue
        if arg not in {"scratch", "out"}:
            lines.append(f"    const size_t n{arg} = {count};")
        lines.append(f"    {ctype} *{arg} = buffer({count}, sizeof({ctype}));")
        call[arg], call[f"n{arg}"] = arg, f"n{arg}"
        free.append(arg)
    call.update(written="&value" if name == "tikhonov_gcv" else "&written", detail="&detail")
    if name == "tikhonov_gcv":
        lines.append(f"    {real} value = 0;")
    args = ", ".join(call[p.rsplit(" ", 1)[1].lstrip("*")] for p in params)
    lines += [f"    const int32_t code = rm_conv_{name}{suffix}({args});"]
    lines += ["    if (code != 0) { *failure = detail; written = 0; }"]
    if name == "tikhonov_gcv":
        lines += ["    if (code == 0) { written = 1; }", f"    const {real} *out = &value;"]
    lines += [(f"    mxArray *result = mxCreateNumericMatrix((mwSize)written, 1, "
              f"{'mxSINGLE_CLASS' if suffix else 'mxDOUBLE_CLASS'}, mxREAL);"),
              f"    memcpy(mxGetData(result), out, written * sizeof({real}));"]
    lines += [f"    mxFree({arg});" for arg in free]
    lines.append("    return result;")
    return (f"static mxArray *vector_{name}{suffix}(const mxArray **a, "
            "RmConvErrorDetail *failure) {\n"
                  + "\n".join(lines) + "\n}\n")


def vector_adapter(name: str, params: list[str]) -> tuple[str, str, int]:
    """Build typed slice adapters, with private caller-owned work buffers."""
    inputs = []
    for param in params:
        kind, arg = param.rsplit(" ", 1)
        arg = arg.lstrip("*")
        if arg in {"detail", "written", "out", "scratch", "history", "lane"}:
            continue
        if arg.startswith("n") and arg != "nsr":
            continue
        inputs.append((kind, arg))
    arguments = ", ".join(arg for _, arg in inputs)
    wrapper = (
        f"function [result, err] = {name}({arguments})\n"
        f"% {name.upper()} Call the C {name} function.\n"
        f"%   result = ricemath.conv.{name}({arguments})\n"
        "%   Inputs: full real vectors; rows, k_rows, axis, mode, block, iterations are scalars.\n"
        "%   lens and shape contain integer lengths; shape has two entries; axis is zero-based.\n"
        "%   Output: column vector, single if any input is single; GCV returns a scalar.\n"
        "%   Work buffers are private; FIR history starts at zero on every call.\n"
        "%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.\n"
        + COPYRIGHT
        + f"\n    [result, err] = ricemath_conv_call(nargout, '{name}', {{{arguments}}});\nend\n")
    bodies = [typed_vector(name, params, inputs, precision)
              for precision in (("", "double", "RmConvComplex"),
                                ("_f32", "float", "RmConvComplex_f32"))]
    bodies.append(f"static mxArray *vector_{name}_dispatch(const mxArray **a, bool single, "
                  "RmConvErrorDetail *failure) {\n"
                  f"    return single ? vector_{name}_f32(a, failure) "
                  f": vector_{name}(a, failure);\n}}\n")
    return "".join(bodies), wrapper, len(inputs)


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Return generated paths, bound names, and skipped buffer functions."""
    header = (ROOT / "capi/include/ricemath_conv.h").read_text()
    files = {"miss_hit.cfg": "enable: false\n"}
    entries, adapters, skipped = [], [], []
    for name, signature in re.findall(r"int32_t rm_conv_(\w+)\(([^;]+)\);", header):
        if name.endswith("_f32") or name == "error_kind":
            continue
        params = signature.split(", ")
        if len(re.findall(r"\*", signature)) != 2 or "const " in signature:
            adapter, wrapper, count = vector_adapter(name, params)
            adapters.append(adapter)
            files[f"+ricemath/+conv/{name}.m"] = wrapper
            entries.append(f'    {{"{name}", {count}, NULL, vector_{name}_dispatch}},\n')
            continue
        inputs = [param.rsplit(" ", 1) for param in params[:-2]]
        output_type = params[-2].split(" *")[0]
        args = [f"({kind})checked(a[{i}], {str(kind == 'size_t').lower()})"
                for i, (kind, _) in enumerate(inputs)]
        call = ", ".join([*args, "&value", "detail"])
        adapters.append(
            f"static int32_t call_{name}(const double *a, bool single, "
            "double *out, RmConvErrorDetail *detail) {\n"
            f"    {output_type} value = 0;\n"
            f"    int32_t code = single ? rm_conv_{name}_f32({call}) "
            f": rm_conv_{name}({call});\n"
            "    *out = (double)value;\n    return code;\n}\n")
        entries.append(f'    {{"{name}", {len(inputs)}, call_{name}, NULL}},\n')
        arguments = ", ".join(item[1] for item in inputs)
        help_inputs = "".join(
            f"%   {param}: real integer array ({'samples' if kind == 'size_t' else 'code'}).\n"
            for kind, param in inputs)
        files[f"+ricemath/+conv/{name}.m"] = (
            f"function [result, err] = {name}({arguments})\n"
            f"% {name.upper()} Call the C {name} function.\n"
            f"%   result = ricemath.conv.{name}({arguments})\n{help_inputs}"
            "%   Output: real array, broadcast input shape; single if any input is single.\n"
            "%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.\n"
            + COPYRIGHT
            + f"\n    [result, err] = ricemath_conv_call(nargout, '{name}', {arguments});\nend\n")
    names = [re.search(r'"(\w+)"', entry)[1] for entry in entries]
    files["+ricemath/+conv/version.m"] = (
        "function [result, err] = version()\n% VERSION Return the core library version string.\n"
        "%   result = ricemath.conv.version() takes no inputs.\n"
        "%   Output: version text. Errors: none.\n" + COPYRIGHT
        + "\n    [result, err] = ricemath_conv_call(nargout, 'version');\nend\n")
    files["ricemath_conv_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
        + "".join(adapters) + "static const Entry entries[] = {\n"
        + "".join(entries) + "};\n")
    return files, [*names, "version"], skipped


def main() -> int:
    """Write outputs or compare every generated file without changing disk."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--list-skipped", action="store_true")
    args = parser.parse_args()
    files, names, skipped = generate()
    if args.list or args.list_skipped:
        for name in skipped if args.list_skipped else names:
            print(name)
        return 0
    paths = {str(path.relative_to(OUTPUT)) for path in OUTPUT.rglob("*") if path.is_file()}
    failed = False
    for name in sorted(paths | files.keys()):
        path = OUTPUT / name
        before = path.read_text() if path.exists() else ""
        after = files.get(name, "")
        if args.check and (before != after or name not in files):
            diff = "".join(difflib.unified_diff(before.splitlines(keepends=True),
                                              after.splitlines(keepends=True),
                                              fromfile=name, tofile=f"generated/{name}"))
            print(diff or f"--- {name}\n+++ /dev/null\n")
            print(f"Generated file differs: {name}")
            failed = True
        elif not args.check and name in files:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(after)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
