"""Generate MEX adapters and namespace wrappers from the C header."""

import argparse
import difflib
import re
from pathlib import Path

# Resampling and smoothing functions: MATLAB and Octave get them in a later row.
PENDING = {
    "upfirdn_len", "upfirdn", "upfirdn_u", "resample_poly_len", "kaiser_filter_len",
    "kaiser_lowpass", "resample_poly", "resample_poly_u", "resample_poly_kaiser",
    "resample_fourier", "resample_fourier_u", "savgol_coeffs_work_len",
    "savgol_filter_work_len", "savgol_coeffs", "savgol_filter", "savgol_filter_u",
    "gaussian_kernel_len", "gaussian_kernel", "gaussian_filter_1d", "gaussian_filter_1d_u",
    "gaussian_filter_2d", "gaussian_filter_3d",
    # Baseline correction and peak finding take a peak record or a work buffer of another type.
    "baseline_asls_work_len", "baseline_two_ranges", "baseline_polynomial", "baseline_asls",
    "baseline_blank", "baseline_blank_u", "find_peaks_work_len", "find_peaks", "peak_area",
    "peak_area_baseline", "peak_area_u", "peak_area_baseline_u", "peak_resolution",
    "peak_resolution_u", "noise_std", "peak_snr", "peak_snr_u",
}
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
    elif "k_shape" in call:
        lines += ["    size_t nout = 0;",
                  f"    if ({call['nshape']} != 3 || {call['nk_shape']} != 3) {{",
                  ('        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", '
                   '"Expected three dimensions");'),
                  "    }"]
        if "mode" in call:
            lines.append("    (void)rm_conv_output_len_3d(shape, k_shape, mode, &nout, &detail);")
        else:
            lines.extend(("    const size_t circular_count = nx;",
                          "    nout = circular_count;"))
    elif name == "convolve_exact":
        lines.append("    const size_t nout = output_size(nx, nk, 0, &detail);")
    elif "mode" in call:
        lines.append("    const size_t nout = output_size(nx, nk, mode, &detail);")
    elif name in {"overlap_save", "direct_fir"}:
        lines.extend(("    const size_t total = add_size(nx, nk);",
                      "    const size_t nout = total == 0 ? 0 : total - 1;"))
    elif "double *out" in params:
        lines.append("    const size_t nout = nx;")
    lines += scratch_lengths(name, params, call, length)
    lines += extra_lengths(name, call)
    return lines


def extra_lengths(name: str, call: dict[str, str]) -> list[str]:
    """Size uncertainty and exact-integer workspaces."""
    lines = []
    if name.endswith("_u"):
        count = ("mul_size(nx, 2)" if "y" in call
                 else "add_size(mul_size(add_size(nx, nk), 2), nout)")
        lines.append(f"    const size_t nwork = {count};")
    if name == "convolve_exact":
        lines += ["    size_t nscratch = 0;",
                  "    (void)rm_conv_exact_scratch_len(nx, nk, &nscratch, &detail);"]
    return lines


def scratch_lengths(name: str, params: list[str], call: dict[str, str],
                    length: str) -> list[str]:
    """Choose the existing C scratch helper for the algorithm."""
    lines = []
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


def vector_inputs(inputs: list[tuple[str, str]], real: str, suffix: str
                  ) -> tuple[list[str], dict[str, str], list[str]]:
    """Decode input vectors and scalars while preserving integer storage."""
    lines, call, free = [], {}, []
    for i, (kind, arg) in enumerate(inputs):
        if "const" in kind:
            ctype = "size_t" if "size_t" in kind else real
            if "int64_t" in kind:
                ctype = "int64_t"
                lines += [f"    if (!mxIsInt64(a[{i}])) {{",
                          ('        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", '
                           '"Expected int64 samples");'),
                          "    }",
                          (f"    int64_t *{arg} = buffer(mxGetNumberOfElements(a[{i}]), "
                           "sizeof(int64_t));"),
                          (f"    memcpy({arg}, mxGetData(a[{i}]), "
                           f"mxGetNumberOfElements(a[{i}]) * sizeof(int64_t));")]
            else:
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
    return lines, call, free


def vector_result(name: str, real: str) -> list[str]:
    """Copy returned arrays into independent MATLAB values and structures."""
    fields = [("values", "out", real)]
    if name.endswith("_u"):
        fields.append(("std_dev", "out_std", real))
    if name.startswith("tikhonov_lcurve"):
        fields.append(("lambda", "&lambda", real))
    if name == "convolve_exact":
        fields = [("lo", "out_lo", "uint64_t"), ("hi", "out_hi", "int64_t")]
    classes = {"double": "mxDOUBLE_CLASS", "float": "mxSINGLE_CLASS",
               "uint64_t": "mxUINT64_CLASS", "int64_t": "mxINT64_CLASS"}
    lines = []
    structured = len(fields) > 1
    if structured:
        names = ", ".join(f'"{field}"' for field, _, _ in fields)
        lines += [f"    const char *fields[] = {{{names}}};",
                  f"    mxArray *result = mxCreateStructMatrix(1, 1, {len(fields)}, fields);"]
    for field, pointer, ctype in fields:
        count = "(code == 0 ? 1 : 0)" if field == "lambda" else "written"
        variable = f"result_{field}" if structured else "result"
        lines += [(f"    mxArray *{variable} = mxCreateNumericMatrix((mwSize){count}, "
                   f"1, {classes[ctype]}, mxREAL);"),
                  f"    memcpy(mxGetData({variable}), {pointer}, {count} * sizeof({ctype}));"]
        if structured:
            lines.append(f'    mxSetField(result, 0, "{field}", {variable});')
    return lines


def typed_vector(name: str, params: list[str], inputs: list[tuple[str, str]],
                 precision: tuple[str, str, str]) -> str:
    """Render one precision of a vector adapter."""
    suffix, real, complex_type = precision
    lines, call, free = vector_inputs(inputs, real, suffix)
    nx, nk = call.get("nx", call.get("ny")), call["nk"]
    lines += [f"    const size_t nx = {nx}, nk = {nk};", "    size_t written = 0;",
              "    RmConvErrorDetail detail = {0};"]
    call["ny" if "y" in call else "nx"], call["nk"] = "nx", "nk"
    lines += vector_lengths(name, params, call)
    lines += ["    if (detail.code != 0) {", "        *failure = detail;"]
    lines += [f"        mxFree({arg});" for arg in free]
    lines += ["        return mxCreateDoubleMatrix(0, 0, mxREAL);", "    }"]
    for arg, count, ctype in (("scratch", "nscratch",
                               ("uint64_t" if name == "convolve_exact"
                                else real if name == "richardson_lucy" else complex_type)),
                              ("history", "nk == 0 ? 0 : nk - 1", real),
                              ("lane", "add_size(nx, nout)", real), ("out", "nout", real),
                              ("work", "nwork", real), ("out_std", "nout", real),
                              ("out_lo", "nout", "uint64_t"), ("out_hi", "nout", "int64_t")):
        if not any(p.endswith(f"*{arg}") for p in params):
            continue
        if arg in {"history", "lane", "out_std"}:
            lines.append(f"    const size_t n{arg} = {count};")
        lines.append(f"    {ctype} *{arg} = buffer({count}, sizeof({ctype}));")
        call[arg], call[f"n{arg}"] = arg, f"n{arg}"
        free.append(arg)
    call.update(written="&value" if name == "tikhonov_gcv" else "&written", detail="&detail")
    if name.startswith("tikhonov_lcurve"):
        lines.append(f"    {real} lambda = 0;")
        call["lambda"] = "&lambda"
    if name == "tikhonov_gcv_u":
        lines += [f"    {real} value = 0, deviation = 0;"]
        call.update(score="&value", score_std="&deviation")
    if name == "tikhonov_gcv":
        lines.append(f"    {real} value = 0;")
    call["nout"] = "nout"
    args = ", ".join(call[p.rsplit(" ", 1)[1].lstrip("*")] for p in params)
    lines += [f"    const int32_t code = rm_conv_{name}{suffix}({args});"]
    lines += ["    if (code != 0) { *failure = detail; written = 0; }"]
    if name in {"tikhonov_gcv", "tikhonov_gcv_u"}:
        lines += ["    if (code == 0) { written = 1; }", f"    const {real} *out = &value;"]
    if name == "tikhonov_gcv_u":
        lines.append(f"    const {real} *out_std = &deviation;")
    if name.startswith("tikhonov_lcurve"):
        lines.append("    if (code == 0) { written = nout; }")
    lines += vector_result(name, real)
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
        if "const" not in kind and "*" in param:
            continue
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
    if "3d" in name or name == "u3_work_len":
        wrapper = wrapper.replace("shape has two entries", "shape and k_shape have three entries")
    if name.endswith("_u"):
        wrapper = wrapper.replace("%   Work buffers",
                                  "%   Fields: values and std_dev; independent sample errors.\n"
                                  "%   Work buffers")
    if name == "convolve_exact":
        wrapper = wrapper.replace("full real vectors", "full int64 vectors")
        wrapper = wrapper.replace("%   Work buffers",
                                  "%   Result fields: hi (int64), lo (uint64);\n"
                                  "%   value = hi * 2^64 + lo.\n%   Work buffers")
    header = (ROOT / "capi/include/ricemath_conv.h").read_text()
    if f"rm_conv_{name}_u(" in header:
        wrapper = optional_wrapper(name, inputs, wrapper)
    if name in {"output_len_3d", "u3_work_len"}:
        return shape_adapter(name), wrapper, len(inputs)
    bodies = [typed_vector(name, params, inputs, precision)
              for precision in ((("", "double", "RmConvComplex"),) if name == "convolve_exact"
                                else (("", "double", "RmConvComplex"),
                                      ("_f32", "float", "RmConvComplex_f32")))]
    narrow = name if name == "convolve_exact" else f"{name}_f32"
    dispatch = (f"vector_{name}(a, failure)" if name == "convolve_exact" else
                f"single ? vector_{narrow}(a, failure) : vector_{name}(a, failure)")
    bodies.append(f"static mxArray *vector_{name}_dispatch(const mxArray **a, bool single, "
                  "RmConvErrorDetail *failure) {\n"
                  f"    (void)single; return {dispatch};\n}}\n")
    return "".join(bodies), wrapper, len(inputs)


def optional_wrapper(name: str, inputs: list[tuple[str, str]], wrapper: str) -> str:
    """Accept optional sample uncertainties in the measured-sample MATLAB API."""
    args = [arg for _, arg in inputs]
    kernel = "y" not in args
    optional = ["std_dev", "std_dev_k"] if kernel else ["std_dev"]
    ordered = [*args, *optional]
    if "mode" in args:
        ordered = [*args[:-1], *optional, "mode"]
    call = ", ".join(ordered)
    arguments = ", ".join(args)
    wrapper = wrapper.replace(f"{name}({arguments})", f"{name}({arguments}, varargin)", 1)
    body = ("    if ~isempty(varargin)\n"
            f"        if numel(varargin) > {len(optional)}\n"
            "            error('ricemath:conv:invalid_input', 'Too many uncertainty arguments');\n"
            "        end\n"
            "        std_dev = varargin{1};\n")
    if kernel:
        body += ("        std_dev_k = 0;\n"
                 "        if numel(varargin) == 2\n"
                 "            std_dev_k = varargin{2};\n"
                 "        end\n")
    body += (f"        [result, err] = ricemath_conv_call(nargout, '{name}_u', {{{call}}});\n"
             "        return;\n    end\n")
    return wrapper.replace("%   Work buffers",
                           "%   std_dev: scalar or one per sample; finite, nonnegative.\n"
                           "%   Returns values and std_dev; sample errors are independent.\n"
                           "%   Work buffers").replace("    [result, err] =",
                                                       body + "    [result, err] =", 1)


def shape_adapter(name: str) -> str:
    """Wrap three-dimensional shape-only length helpers."""
    return (
        f"static mxArray *vector_{name}_dispatch(const mxArray **a, bool single, "
        "RmConvErrorDetail *failure) {\n"
        "    (void)single;\n"
        "    if (mxGetNumberOfElements(a[0]) != 3 || mxGetNumberOfElements(a[1]) != 3) {\n"
        '        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", "Expected three dimensions");\n'
        "    }\n"
        "    size_t *shape = input(a[0], false, true), *k_shape = input(a[1], false, true);\n"
        "    const int32_t mode = (int32_t)scalar(a[2], false);\n"
        "    size_t value = 0;\n"
        f"    (void)rm_conv_{name}(shape, k_shape, mode, &value, failure);\n"
        "    mxFree(shape); mxFree(k_shape);\n"
        "    return mxCreateDoubleScalar((double)value);\n}\n")


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Return generated paths, bound names, and skipped buffer functions."""
    header = (ROOT / "capi/include/ricemath_conv.h").read_text()
    files = {"miss_hit.cfg": "enable: false\n"}
    entries, adapters, skipped = [], [], []
    for name, signature in re.findall(r"int32_t rm_conv_(\w+)\(([^;]+)\);", header):
        if name.endswith("_f32") or name == "error_kind":
            continue
        if name in PENDING:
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
        narrow = name if name == "exact_scratch_len" else f"{name}_f32"
        invocation = (f"rm_conv_{name}({call})" if name == "exact_scratch_len" else
                      f"single ? rm_conv_{narrow}({call}) : rm_conv_{name}({call})")
        adapters.append(
            f"static int32_t call_{name}(const double *a, bool single, "
            "double *out, RmConvErrorDetail *detail) {\n"
            f"    {output_type} value = 0;\n"
            f"    (void)single; int32_t code = {invocation};\n"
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
