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
        lines += [
            "    size_t nout = 0; size_t longest = 0;",
            f"    for (size_t i = 0; i < {call['nlens']}; ++i) {{",
            "        nout = add_size(nout, output_size(lens[i], nk, mode, &detail));",
            "        if (lens[i] > longest) { longest = lens[i]; }",
            "    }",
        ]
        length = "longest"
    elif "axis" in name:
        lines += [
            f"    if ({call['nshape']} != 2) {{",
            (
                '        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", '
                '"Invalid shape or axis");'
            ),
            "    }",
            "    const size_t longest = axis > 1 ? 0 : shape[axis];",
            (
                "    const size_t nout = mul_size(output_size(longest, nk, mode, &detail), "
                "axis > 1 ? 0 : shape[1 - axis]);"
            ),
        ]
        length = "longest"
    elif "k_shape" in call:
        lines += [
            "    size_t nout = 0;",
            f"    if ({call['nshape']} != 3 || {call['nk_shape']} != 3) {{",
            (
                '        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", '
                '"Expected three dimensions");'
            ),
            "    }",
        ]
        if "mode" in call:
            lines.append(
                "    (void)rm_conv_output_len_3d(shape, k_shape, mode, &nout, &detail);"
            )
        else:
            lines.extend(
                ("    const size_t circular_count = nx;", "    nout = circular_count;")
            )
    elif name == "convolve_exact":
        lines.append("    const size_t nout = output_size(nx, nk, 0, &detail);")
    elif "mode" in call:
        lines.append("    const size_t nout = output_size(nx, nk, mode, &detail);")
    elif name in {"overlap_save", "direct_fir"}:
        lines.extend(
            (
                "    const size_t total = add_size(nx, nk);",
                "    const size_t nout = total == 0 ? 0 : total - 1;",
            )
        )
    elif "double *out" in params:
        lines.append("    const size_t nout = nx;")
    lines += scratch_lengths(name, params, call, length)
    lines += extra_lengths(name, call)
    return lines


def extra_lengths(name: str, call: dict[str, str]) -> list[str]:
    """Size uncertainty and exact-integer workspaces."""
    lines = []
    if name.endswith("_u"):
        count = (
            "mul_size(nx, 2)"
            if "y" in call
            else "add_size(mul_size(add_size(nx, nk), 2), nout)"
        )
        lines.append(f"    const size_t nwork = {count};")
    if name == "convolve_exact":
        lines += [
            "    size_t nscratch = 0;",
            "    (void)rm_conv_exact_scratch_len(nx, nk, &nscratch, &detail);",
        ]
    return lines


def scratch_lengths(
    name: str, params: list[str], call: dict[str, str], length: str
) -> list[str]:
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
        guard = (
            "if (detail.code == 0 && longest != 0) "
            if "batch" in name
            else "if (detail.code == 0) "
        )
        lines.extend(
            (
                "    size_t nscratch = 0;",
                (
                    f"    {guard}{{ (void)rm_conv_{helper}({helper_args}, "
                    "&nscratch, &detail); }"
                ),
            )
        )
    elif name == "richardson_lucy":
        lines.extend(
            (
                "    const size_t nscratch = mul_size(nx, 2);",
                "    size_t checked_length = 0;",
                "    (void)rm_conv_wiener_scratch_len(nx, &checked_length, &detail);",
            )
        )
    return lines


def vector_inputs(
    inputs: list[tuple[str, str]], real: str, suffix: str
) -> tuple[list[str], dict[str, str], list[str]]:
    """Decode input vectors and scalars while preserving integer storage."""
    lines, call, free = [], {}, []
    for i, (kind, arg) in enumerate(inputs):
        if "const" in kind:
            ctype = "size_t" if "size_t" in kind else real
            if "int64_t" in kind:
                ctype = "int64_t"
                lines += [
                    f"    if (!mxIsInt64(a[{i}])) {{",
                    (
                        '        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", '
                        '"Expected int64 samples");'
                    ),
                    "    }",
                    (
                        f"    int64_t *{arg} = buffer(mxGetNumberOfElements(a[{i}]), "
                        "sizeof(int64_t));"
                    ),
                    (
                        f"    memcpy({arg}, mxGetData(a[{i}]), "
                        f"mxGetNumberOfElements(a[{i}]) * sizeof(int64_t));"
                    ),
                ]
            else:
                lines.append(
                    f"    {ctype} *{arg} = input(a[{i}], {str(bool(suffix)).lower()}, "
                    f"{str(ctype == 'size_t').lower()});"
                )
            free.append(arg)
            call[arg] = arg
            call[f"n{arg}"] = f"mxGetNumberOfElements(a[{i}])"
        else:
            value = (
                f"scalar(a[{i}], {str(kind == 'size_t').lower()})"
                if kind in {"size_t", "int32_t"}
                else f"real_scalar(a[{i}])"
            )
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
    classes = {
        "double": "mxDOUBLE_CLASS",
        "float": "mxSINGLE_CLASS",
        "uint64_t": "mxUINT64_CLASS",
        "int64_t": "mxINT64_CLASS",
    }
    lines = []
    structured = len(fields) > 1
    if structured:
        names = ", ".join(f'"{field}"' for field, _, _ in fields)
        lines += [
            f"    const char *fields[] = {{{names}}};",
            f"    mxArray *result = mxCreateStructMatrix(1, 1, {len(fields)}, fields);",
        ]
    for field, pointer, ctype in fields:
        count = "(code == 0 ? 1 : 0)" if field == "lambda" else "written"
        variable = f"result_{field}" if structured else "result"
        lines += [
            (
                f"    mxArray *{variable} = mxCreateNumericMatrix((mwSize){count}, "
                f"1, {classes[ctype]}, mxREAL);"
            ),
            f"    memcpy(mxGetData({variable}), {pointer}, {count} * sizeof({ctype}));",
        ]
        if structured:
            lines.append(f'    mxSetField(result, 0, "{field}", {variable});')
    return lines


def typed_vector(
    name: str,
    params: list[str],
    inputs: list[tuple[str, str]],
    precision: tuple[str, str, str],
) -> str:
    """Render one precision of a vector adapter."""
    suffix, real, complex_type = precision
    lines, call, free = vector_inputs(inputs, real, suffix)
    nx, nk = call.get("nx", call.get("ny")), call["nk"]
    lines += [
        f"    const size_t nx = {nx}, nk = {nk};",
        "    size_t written = 0;",
        "    RmConvErrorDetail detail = {0};",
    ]
    call["ny" if "y" in call else "nx"], call["nk"] = "nx", "nk"
    lines += vector_lengths(name, params, call)
    lines += ["    if (detail.code != 0) {", "        *failure = detail;"]
    lines += [f"        mxFree({arg});" for arg in free]
    lines += ["        return mxCreateDoubleMatrix(0, 0, mxREAL);", "    }"]
    for arg, count, ctype in (
        (
            "scratch",
            "nscratch",
            (
                "uint64_t"
                if name == "convolve_exact"
                else real
                if name == "richardson_lucy"
                else complex_type
            ),
        ),
        ("history", "nk == 0 ? 0 : nk - 1", real),
        ("lane", "add_size(nx, nout)", real),
        ("out", "nout", real),
        ("work", "nwork", real),
        ("out_std", "nout", real),
        ("out_lo", "nout", "uint64_t"),
        ("out_hi", "nout", "int64_t"),
    ):
        if not any(p.endswith(f"*{arg}") for p in params):
            continue
        if arg in {"history", "lane", "out_std"}:
            lines.append(f"    const size_t n{arg} = {count};")
        lines.append(f"    {ctype} *{arg} = buffer({count}, sizeof({ctype}));")
        call[arg], call[f"n{arg}"] = arg, f"n{arg}"
        free.append(arg)
    call.update(
        written="&value" if name == "tikhonov_gcv" else "&written", detail="&detail"
    )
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
        lines += [
            "    if (code == 0) { written = 1; }",
            f"    const {real} *out = &value;",
        ]
    if name == "tikhonov_gcv_u":
        lines.append(f"    const {real} *out_std = &deviation;")
    if name.startswith("tikhonov_lcurve"):
        lines.append("    if (code == 0) { written = nout; }")
    lines += vector_result(name, real)
    lines += [f"    mxFree({arg});" for arg in free]
    lines.append("    return result;")
    return (
        f"static mxArray *vector_{name}{suffix}(const mxArray **a, "
        "RmConvErrorDetail *failure) {\n" + "\n".join(lines) + "\n}\n"
    )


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
        + f"\n    [result, err] = ricemath_conv_call(nargout, '{name}', {{{arguments}}});\nend\n"
    )
    if "3d" in name or name == "u3_work_len":
        wrapper = wrapper.replace(
            "shape has two entries", "shape and k_shape have three entries"
        )
    if name.endswith("_u"):
        wrapper = wrapper.replace(
            "%   Work buffers",
            "%   Fields: values and std_dev; independent sample errors.\n"
            "%   Work buffers",
        )
    if name == "convolve_exact":
        wrapper = wrapper.replace("full real vectors", "full int64 vectors")
        wrapper = wrapper.replace(
            "%   Work buffers",
            "%   Result fields: hi (int64), lo (uint64);\n"
            "%   value = hi * 2^64 + lo.\n%   Work buffers",
        )
    header = (ROOT / "capi/include/ricemath_conv.h").read_text()
    if f"rm_conv_{name}_u(" in header:
        wrapper = optional_wrapper(name, inputs, wrapper)
    if name in {"output_len_3d", "u3_work_len"}:
        return shape_adapter(name), wrapper, len(inputs)
    bodies = [
        typed_vector(name, params, inputs, precision)
        for precision in (
            (("", "double", "RmConvComplex"),)
            if name == "convolve_exact"
            else (
                ("", "double", "RmConvComplex"),
                ("_f32", "float", "RmConvComplex_f32"),
            )
        )
    ]
    narrow = name if name == "convolve_exact" else f"{name}_f32"
    dispatch = (
        f"vector_{name}(a, failure)"
        if name == "convolve_exact"
        else f"single ? vector_{narrow}(a, failure) : vector_{name}(a, failure)"
    )
    bodies.append(
        f"static mxArray *vector_{name}_dispatch(const mxArray **a, bool single, "
        "RmConvErrorDetail *failure) {\n"
        f"    (void)single; return {dispatch};\n}}\n"
    )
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
    wrapper = wrapper.replace(
        f"{name}({arguments})", f"{name}({arguments}, varargin)", 1
    )
    body = (
        "    if ~isempty(varargin)\n"
        f"        if numel(varargin) > {len(optional)}\n"
        "            error('ricemath:conv:invalid_input', "
        "'Too many uncertainty arguments');\n"
        "        end\n"
        "        std_dev = varargin{1};\n"
    )
    if kernel:
        body += (
            "        std_dev_k = 0;\n"
            "        if numel(varargin) == 2\n"
            "            std_dev_k = varargin{2};\n"
            "        end\n"
        )
    body += (
        f"        [result, err] = ricemath_conv_call(nargout, '{name}_u', {{{call}}});\n"
        "        return;\n    end\n"
    )
    return wrapper.replace(
        "%   Work buffers",
        "%   std_dev: scalar or one per sample; finite, nonnegative.\n"
        "%   Returns values and std_dev; sample errors are independent.\n"
        "%   Work buffers",
    ).replace("    [result, err] =", body + "    [result, err] =", 1)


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
        "    return mxCreateDoubleScalar((double)value);\n}\n"
    )


# Resampling and smoothing: name -> (inputs, sizing, buffers, call, results).
# Input kinds: V real vector, I size vector, S size scalar, E int32 scalar, D real scalar.
LENGTHS = {
    "upfirdn_len": "SSSS",
    "resample_poly_len": "SSS",
    "kaiser_filter_len": "SSS",
    "savgol_coeffs_work_len": "SS",
    "savgol_filter_work_len": "SS",
    "gaussian_kernel_len": "DD",
    "baseline_asls_work_len": "S",
    "find_peaks_work_len": "S",
}
_UX = "std_dev, nstd_dev, "
RESAMPLE_BODY = {
    "upfirdn": (
        "V:x V:h S:up S:down",
        "len:upfirdn_len(nx, nh, up, down)=nout",
        "out:nout",
        "x, nx, h, nh, up, down, out, nout",
        "values:out",
    ),
    "upfirdn_u": (
        "V:x V:h S:up S:down V:std_dev",
        "len:upfirdn_len(nx, nh, up, down)=nout",
        "out:nout out_std:nout",
        "x, nx, h, nh, up, down, " + _UX + "out, nout, out_std, nout",
        "values:out std_dev:out_std",
    ),
    "kaiser_lowpass": (
        "S:up S:down S:half_width D:beta",
        "len:kaiser_filter_len(up, down, half_width)=nh",
        "h:nh",
        "up, down, half_width, beta, h, nh",
        "values:h",
    ),
    "resample_poly": (
        "V:x S:up S:down V:h",
        "len:resample_poly_len(nx, up, down)=nout",
        "out:nout",
        "x, nx, up, down, h, nh, out, nout",
        "values:out",
    ),
    "resample_poly_u": (
        "V:x S:up S:down V:h V:std_dev",
        "len:resample_poly_len(nx, up, down)=nout",
        "out:nout out_std:nout",
        "x, nx, up, down, h, nh, " + _UX + "out, nout, out_std, nout",
        "values:out std_dev:out_std",
    ),
    "resample_poly_kaiser": (
        "V:x S:up S:down S:half_width D:beta",
        (
            "len:resample_poly_len(nx, up, down)=nout "
            "len:kaiser_filter_len(up, down, half_width)=nfilter"
        ),
        "out:nout filter:nfilter",
        "x, nx, up, down, half_width, beta, out, nout, filter, nfilter",
        "values:out filter:filter",
    ),
    "resample_fourier": (
        "V:x S:nout",
        "",
        "out:nout",
        "x, nx, out, nout",
        "values:out",
    ),
    "resample_fourier_u": (
        "V:x S:nout V:std_dev",
        "",
        "out:nout out_std:nout",
        "x, nx, " + _UX + "out, nout, out_std, nout",
        "values:out std_dev:out_std",
    ),
    "savgol_coeffs": (
        "S:window S:degree S:deriv D:delta",
        "len:savgol_coeffs_work_len(window, degree)=nwork",
        "coeffs:window work:nwork:double",
        "window, degree, deriv, delta, coeffs, window, work, nwork",
        "values:coeffs:window",
    ),
    "savgol_filter": (
        "V:x S:window S:degree S:deriv D:delta E:edge D:cval",
        "len:savgol_filter_work_len(window, degree)=nwork",
        "out:nx work:nwork:double",
        "x, nx, window, degree, deriv, delta, edge, cval, out, nx, work, nwork",
        "values:out:nx",
    ),
    "savgol_filter_u": (
        "V:x S:window S:degree S:deriv D:delta E:edge D:cval V:std_dev",
        "len:savgol_filter_work_len(window, degree)=nwork",
        "out:nx out_std:nx work:nwork:double",
        "x, nx, window, degree, deriv, delta, edge, cval, "
        + _UX
        + "out, nx, out_std, nx, work, nwork",
        "values:out:nx std_dev:out_std:nx",
    ),
    "gaussian_kernel": (
        "D:sigma S:order D:truncate",
        "len:gaussian_kernel_len(sigma, truncate)=nkernel",
        "kernel:nkernel",
        "sigma, order, truncate, kernel, nkernel",
        "values:kernel",
    ),
    "gaussian_filter_1d": (
        "V:x D:sigma S:order D:truncate E:edge D:cval",
        "len:gaussian_kernel_len(sigma, truncate)=nkernel",
        "kernel:nkernel out:nx",
        "x, nx, sigma, order, truncate, edge, cval, kernel, nkernel, out, nx",
        "values:out:nx",
    ),
    "gaussian_filter_1d_u": (
        "V:x D:sigma S:order D:truncate E:edge D:cval V:std_dev",
        "len:gaussian_kernel_len(sigma, truncate)=nkernel",
        "kernel:nkernel out:nx out_std:nx",
        "x, nx, sigma, order, truncate, edge, cval, "
        + _UX
        + "kernel, nkernel, out, nx, out_std, nx",
        "values:out:nx std_dev:out_std:nx",
    ),
}
_BASE = "baseline:baseline:@ny corrected:corrected:@ny"
RESAMPLE_BODY.update(
    {
        "baseline_two_ranges": (
            "V:x V:y V:left V:right",
            "need:left=2 need:right=2",
            "baseline:nx corrected:nx",
            "x, nx, y, ny, left, right, baseline, nx, corrected, nx",
            "baseline:baseline:@nx corrected:corrected:@nx",
        ),
        "baseline_polynomial": (
            "V:x V:y S:degree S:clips",
            "",
            "baseline:nx corrected:nx",
            "x, nx, y, ny, degree, clips, baseline, nx, corrected, nx",
            "baseline:baseline:@nx corrected:corrected:@nx",
        ),
        "baseline_asls": (
            "V:y D:lambda D:p S:max_iter D:tol",
            "len:baseline_asls_work_len(ny)=nwork",
            "baseline:ny corrected:ny work:nwork:double",
            "y, ny, lambda, p, max_iter, tol, baseline, ny, corrected, ny, work, nwork",
            _BASE,
        ),
        "baseline_blank": (
            "V:y V:blank D:scale",
            "",
            "baseline:ny corrected:ny",
            "y, ny, blank, nblank, scale, baseline, ny, corrected, ny",
            _BASE,
        ),
        "baseline_blank_u": (
            "V:y V:blank D:scale V:std_y V:std_blank",
            "",
            "baseline:ny corrected:ny out_std:ny",
            (
                "y, ny, blank, nblank, scale, std_y, nstd_y, std_blank, nstd_blank, "
                "baseline, ny, corrected, ny, out_std, ny"
            ),
            _BASE + " std_dev:out_std:@ny",
        ),
    }
)
for _dim in (2, 3):
    RESAMPLE_BODY[f"gaussian_filter_{_dim}d"] = (
        "V:x I:shape V:sigma I:order D:truncate E:edge D:cval",
        f"dims:{_dim}",
        "kernel:nkernel work:nx out:nx",
        "x, nx, shape, sigma, order, truncate, edge, cval, kernel, nkernel, work, nx, out, nx",
        "values:out:nx",
    )
UNCERTAIN = {"baseline_blank": 2}
RESAMPLE = set(LENGTHS) | set(RESAMPLE_BODY)


def resample_inputs(name: str) -> list[tuple[str, str]]:
    """Return (kind, argument) pairs for a resampling or smoothing function."""
    if name in LENGTHS:
        header = (ROOT / "capi/include/ricemath_conv.h").read_text()
        found = re.search(rf"int32_t rm_conv_{name}\(([^;]+)\);", header)
        if found is None:
            message = f"no prototype for {name}"
            raise ValueError(message)
        text = found[1]
        args = [p.rsplit(" ", 1)[1] for p in text.split(", ")][: len(LENGTHS[name])]
        return list(zip(LENGTHS[name], args, strict=False))
    return [
        (kind, arg)
        for kind, arg in (i.split(":") for i in RESAMPLE_BODY[name][0].split())
    ]


INPUT_LINES = {
    "V": (
        "    {real} *{arg} = input(a[{i}], {single}, false);",
        "    const size_t n{arg} = mxGetNumberOfElements(a[{i}]);",
    ),
    "I": (
        "    size_t *{arg} = input(a[{i}], false, true);",
        "    const size_t n{arg} = mxGetNumberOfElements(a[{i}]);",
    ),
    "S": ("    const size_t {arg} = (size_t)scalar(a[{i}], true);",),
    "E": ("    const int32_t {arg} = (int32_t)scalar(a[{i}], false);",),
    "D": ("    const {real} {arg} = {cast}real_scalar(a[{i}]);",),
}


def input_lines(
    inputs: list[tuple[str, str]], real: str, single: str
) -> tuple[list[str], list[str]]:
    """Render the argument conversions and name the buffers to free."""
    lines, free = [], []
    cast = "" if real == "double" else f"({real})"
    for i, (kind, arg) in enumerate(inputs):
        templates = INPUT_LINES.get(kind, INPUT_LINES["D"])
        lines += [
            t.format(real=real, arg=arg, i=i, single=single, cast=cast)
            for t in templates
        ]
        if kind in {"V", "I"}:
            free.append(arg)
    return lines, free


def sizing_lines(sizing: str, suffix: str) -> list[str]:
    """Render the output length queries of one function."""
    lines = []
    if sizing.startswith("dims:"):
        dims = int(sizing[5:])
        kernel_len = (
            f"rm_conv_gaussian_kernel_len{suffix}(sigma[i], truncate, &one, &detail)"
        )
        lines += [
            f"    if (nshape != {dims} || nsigma != {dims} || norder != {dims}) {{",
            (
                '        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", '
                f'"Expected {dims} dimensions");'
            ),
            "    }",
            "    size_t nkernel = 0;",
            f"    for (size_t i = 0; i < {dims}; ++i) {{",
            "        size_t one = 0;",
            f"        (void){kernel_len};",
            "        if (one > nkernel) { nkernel = one; }",
            "    }",
        ]
    for var, size in re.findall(r"need:(\w+)=(\d+)", sizing):
        lines += [
            f"    if (n{var} != {size}) {{",
            (
                '        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", '
                f'"{var} needs {size} values");'
            ),
            "    }",
        ]
    for call_text, var in re.findall(r"len:(\w+\([^)]*\))=(\w+)", sizing):
        query = call_text.replace("(", suffix + "(", 1)[:-1]
        lines += [
            f"    size_t {var} = 0;",
            f"    (void)rm_conv_{query}, &{var}, &detail);",
        ]
    return lines


def result_lines(name: str, results: str, real: str, suffix: str) -> list[str]:
    """Render the copy of each output buffer into a MATLAB value."""
    lines = []
    fields = [item.split(":") for item in results.split()]
    structured = len(fields) > 1
    if structured:
        names = ", ".join(f'"{f[0]}"' for f in fields)
        lines += [
            f"    const char *fields[] = {{{names}}};",
            f"    mxArray *result = mxCreateStructMatrix(1, 1, {len(fields)}, fields);",
        ]
    cls = "mxSINGLE_CLASS" if suffix else "mxDOUBLE_CLASS"
    for field in fields:
        count = "written"
        if len(field) > 2 and field[2].startswith("@"):
            count = f"(code == 0 ? {field[2][1:]} : 0)"
        elif field[0] == "filter":
            count = "(code == 0 ? nfilter : 0)"
        elif name.startswith("savgol_coeffs"):
            count = "(code == 0 ? window : 0)"
        var = f"result_{field[0]}" if structured else "result"
        lines += [
            f"    mxArray *{var} = mxCreateNumericMatrix((mwSize){count}, 1, {cls}, mxREAL);",
            f"    memcpy(mxGetData({var}), {field[1]}, {count} * sizeof({real}));",
        ]
        if structured:
            lines.append(f'    mxSetField(result, 0, "{field[0]}", {var});')
    return lines


def resample_typed(name: str, suffix: str) -> str:
    """Render one precision of a resampling or smoothing adapter."""
    real = "float" if suffix else "double"
    inputs = resample_inputs(name)
    lines, free = input_lines(inputs, real, "true" if suffix else "false")
    lines.append("    RmConvErrorDetail detail = {0};")
    if name not in LENGTHS:
        lines.append("    size_t written = 0;")
    release = "".join(f"        mxFree({arg});\n" for arg in free)
    fail = (
        "    if (detail.code != 0) {\n        *failure = detail;\n"
        + release
        + "        return mxCreateDoubleMatrix(0, 0, mxREAL);\n    }"
    ).split("\n")
    head = (
        f"static mxArray *vector_{name}{suffix}(const mxArray **a, "
        "RmConvErrorDetail *failure) {\n"
    )
    if name in LENGTHS:
        args = ", ".join(arg for _, arg in inputs)
        lines += [
            "    size_t value = 0;",
            f"    (void)rm_conv_{name}{suffix}({args}, &value, &detail);",
            *fail,
            "    return mxCreateDoubleScalar((double)value);",
        ]
        return head + "\n".join(lines) + "\n}\n"
    _, sizing, buffers, call, results = RESAMPLE_BODY[name]
    lines += sizing_lines(sizing, suffix) + fail
    for item in buffers.split():
        parts = item.split(":")
        ctype = parts[2] if len(parts) > 2 else real
        lines.append(f"    {ctype} *{parts[0]} = buffer({parts[1]}, sizeof({ctype}));")
        free.append(parts[0])
    lines += [
        f"    const int32_t code = rm_conv_{name}{suffix}({call}, &written, &detail);",
        "    if (code != 0) { *failure = detail; written = 0; }",
    ]
    lines += result_lines(name, results, real, suffix)
    lines += [f"    mxFree({arg});" for arg in free]
    lines.append("    return result;")
    return head + "\n".join(lines) + "\n}\n"


def resample_adapter(name: str) -> tuple[str, str, int]:
    """Build both precisions, the dispatcher and the MATLAB wrapper."""
    inputs = resample_inputs(name)
    arguments = ", ".join(arg for _, arg in inputs)
    body = resample_typed(name, "") + resample_typed(name, "_f32")
    body += (
        f"static mxArray *vector_{name}_dispatch(const mxArray **a, bool single, "
        "RmConvErrorDetail *failure) {\n"
        f"    return single ? vector_{name}_f32(a, failure)\n"
        f"                  : vector_{name}(a, failure);\n}}\n"
    )
    header = (ROOT / "capi/include/ricemath_conv.h").read_text()
    note = re.search(rf"/\* Core `{name}`([^*]*)\*/", header)
    summary = note[1].strip(" ;.") if note else "length helper"
    optional = f"rm_conv_{name}_u(" in header
    count_u = UNCERTAIN.get(name, 1)
    extra = ", ".join(f"varargin{{{i + 1}}}" for i in range(count_u))
    sig = f"{arguments}, varargin" if optional else arguments
    text = (
        f"function [result, err] = {name}({sig})\n"
        f"% {name.upper()} Call the C {name} function.\n"
        f"%   result = ricemath.conv.{name}({sig})\n"
        "%   Inputs: real vectors; counts, orders, up, down, window, degree and edge are\n"
        "%   nonnegative integers; sigma, truncate, beta, delta and cval are real scalars.\n"
        "%   Output: column vector, single if any input is single;\n"
        "%   length helpers return a scalar.\n"
        "%   Fields: values, plus std_dev for the _u form and filter for\n"
        "%   resample_poly_kaiser.\n"
        f"%   Note: {summary or 'see the C header'}.\n"
        "%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.\n"
        + COPYRIGHT
        + "\n"
    )
    if optional:
        text += (
            "    if ~isempty(varargin)\n"
            f"        if numel(varargin) ~= {count_u}\n"
            "            error('ricemath:conv:invalid_input', "
            "'Too many uncertainty arguments');\n"
            "        end\n"
            f"        [result, err] = ricemath_conv_call(nargout, '{name}_u', "
            f"{{{arguments}, {extra}}});\n        return;\n    end\n"
        )
    text += f"    [result, err] = ricemath_conv_call(nargout, '{name}', {{{arguments}}});\nend\n"
    return body, text, len(inputs)


# Peak and measure functions: name -> (inputs, C call text before the outputs, std output).
# Input kind P is a peak: a vector of 10 values (index, position, height, fit_height,
# prominence, left_base, right_base, width, left_x, right_x; the indices count from 0).
MEASURE = {
    "peak_area": ("V:x V:y D:lo D:hi", "x, nx, y, ny, lo, hi", False),
    "peak_area_baseline": ("V:x V:y D:lo D:hi", "x, nx, y, ny, lo, hi", False),
    "peak_area_u": (
        "V:x V:y D:lo D:hi V:std_y",
        "x, nx, y, ny, std_y, nstd_y, lo, hi",
        True,
    ),
    "peak_area_baseline_u": (
        "V:x V:y D:lo D:hi V:std_y",
        "x, nx, y, ny, std_y, nstd_y, lo, hi",
        True,
    ),
    "peak_resolution": ("P:first P:second", "&first, &second", False),
    "peak_resolution_u": (
        "P:first P:second V:std_position V:std_width",
        "&first, &second, std_position, std_width",
        True,
    ),
    "noise_std": ("V:y", "y, ny", False),
    "peak_snr": ("P:peak D:noise", "&peak, noise", False),
    "peak_snr_u": (
        "P:peak D:noise D:std_prominence D:std_noise",
        "&peak, noise, std_prominence, std_noise",
        True,
    ),
    "find_peaks": ("V:x V:y V:limits", "", False),
}
UNCERTAIN.update(
    {"peak_area": 1, "peak_area_baseline": 1, "peak_resolution": 2, "peak_snr": 2}
)
PEAK_LINES = (
    "    {real} *{arg}_raw = input(a[{i}], {single}, false);\n"
    "    if (mxGetNumberOfElements(a[{i}]) != 10) {{\n"
    '        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", "A peak has 10 values");\n'
    "    }}\n"
    "    {peak} {arg} = {{(size_t)checked({arg}_raw[0], true), {arg}_raw[1], {arg}_raw[2],\n"
    "        {arg}_raw[3], {arg}_raw[4], (size_t)checked({arg}_raw[5], true),\n"
    "        (size_t)checked({arg}_raw[6], true), {arg}_raw[7], {arg}_raw[8], {arg}_raw[9]}};\n"
    "    mxFree({arg}_raw);"
)


def measure_typed(name: str, suffix: str) -> str:
    """Render one precision of a peak, area, noise or find_peaks adapter."""
    real = "float" if suffix else "double"
    inputs = [tuple(i.split(":")) for i in MEASURE[name][0].split()]
    cast = f"({real})" if suffix else ""
    lines, free = [], []
    for i, (kind, arg) in enumerate(inputs):
        if kind == "P":
            lines.append(
                PEAK_LINES.format(
                    real=real,
                    arg=arg,
                    i=i,
                    peak="RmConvPeak" + suffix,
                    single="true" if suffix else "false",
                )
            )
            continue
        templates = INPUT_LINES[kind]
        lines += [
            t.format(
                real=real, arg=arg, i=i, single="true" if suffix else "false", cast=cast
            )
            for t in templates
        ]
        if kind == "V":
            free.append(arg)
            lines.append(f"    (void)n{arg};")
    if name == "peak_resolution_u":
        lines += [
            "    if (nstd_position != 2 || nstd_width != 2) {",
            (
                '        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", '
                '"Each uncertainty vector needs 2 values");'
            ),
            "    }",
        ]
    lines.append("    RmConvErrorDetail detail = {0};")
    release = "".join(f"    mxFree({arg});\n" for arg in free)
    cls = "mxSINGLE_CLASS" if suffix else "mxDOUBLE_CLASS"
    head = (
        f"static mxArray *vector_{name}{suffix}(const mxArray **a, "
        "RmConvErrorDetail *failure) {\n"
    )
    fail = (
        "    if (code != 0) {\n        *failure = detail;\n"
        + release.replace("    m", "        m")
        + "        return mxCreateDoubleMatrix(0, 0, mxREAL);\n    }"
    )
    if name == "find_peaks":
        lines += [
            "    if (nlimits != 5) {",
            (
                '        mexErrMsgIdAndTxt("ricemath:conv:invalid_input", '
                '"limits needs 5 values");'
            ),
            "    }",
            "    size_t nwork = 0;",
            f"    (void)rm_conv_find_peaks_work_len{suffix}(nx, &nwork, &detail);",
            f"    {real} *unused = NULL; (void)unused;",
            "    size_t *work = buffer(nwork, sizeof(size_t));",
            f"    RmConvPeak{suffix} *peaks = buffer(512, sizeof(RmConvPeak{suffix}));",
            "    size_t written = 0;",
            "    int32_t code = detail.code;",
            "    if (code == 0) {",
            (
                f"        code = rm_conv_find_peaks{suffix}(x, nx, y, ny, limits, peaks, 512, "
                "work, nwork, &written, &detail);"
            ),
            "    }",
            "    mxFree(work);",
            *fail.replace(
                "        return", "        mxFree(peaks);\n        return"
            ).split("\n"),
            (
                f"    mxArray *result = mxCreateNumericMatrix("
                f"(mwSize)written, 10, {cls}, mxREAL);"
            ),
            f"    {real} *out = mxGetData(result);",
        ]
        for k, part in enumerate(
            (
                "index",
                "position",
                "height",
                "fit_height",
                "prominence",
                "left_base",
                "right_base",
                "width",
                "left_x",
                "right_x",
            )
        ):
            cast = f"({real})" if part in ("index", "left_base", "right_base") else ""
            lines.append(
                f"    for (size_t i = 0; i < written; ++i) "
                f"{{ out[{k} * written + i] = {cast}peaks[i].{part}; }}"
            )
        lines += ["    mxFree(peaks);", release.rstrip("\n"), "    return result;"]
        return head + "\n".join(lines) + "\n}\n"
    std = MEASURE[name][2]
    lines += [
        f"    {real} value = 0;",
        f"    {real} out_std = 0;",
        "    (void)out_std;",
        f"    const int32_t code = rm_conv_{name}{suffix}({MEASURE[name][1]}, &value, "
        + ("&out_std, " if std else "")
        + "&detail);",
        *fail.split("\n"),
    ]
    lines.append(release.rstrip("\n"))
    lines.extend(
        (
            f"    mxArray *value_array = mxCreateNumericMatrix(1, 1, {cls}, mxREAL);",
            f"    *({real} *)mxGetData(value_array) = value;",
        )
    )
    if std:
        lines += [
            '    const char *fields[] = {"value", "std_dev"};',
            "    mxArray *result = mxCreateStructMatrix(1, 1, 2, fields);",
            f"    mxArray *std_array = mxCreateNumericMatrix(1, 1, {cls}, mxREAL);",
            f"    *({real} *)mxGetData(std_array) = out_std;",
            '    mxSetField(result, 0, "value", value_array);',
            '    mxSetField(result, 0, "std_dev", std_array);',
            "    return result;",
        ]
    else:
        lines.append("    return value_array;")
    return head + "\n".join(lines) + "\n}\n"


def measure_adapter(name: str) -> tuple[str, str, int]:
    """Build both precisions, the dispatcher and the MATLAB wrapper of a measure function."""
    inputs = [tuple(i.split(":")) for i in MEASURE[name][0].split()]
    arguments = ", ".join(arg for _, arg in inputs)
    body = measure_typed(name, "") + measure_typed(name, "_f32")
    body += (
        f"static mxArray *vector_{name}_dispatch(const mxArray **a, bool single, "
        "RmConvErrorDetail *failure) {\n"
        f"    return single ? vector_{name}_f32(a, failure)\n"
        f"                  : vector_{name}(a, failure);\n}}\n"
    )
    header = (ROOT / "capi/include/ricemath_conv.h").read_text()
    optional = f"rm_conv_{name}_u(" in header
    count_u = UNCERTAIN.get(name, 1)
    extra = ", ".join(f"varargin{{{i + 1}}}" for i in range(count_u))
    sig = f"{arguments}, varargin" if optional else arguments
    note = re.search(rf"/\* Core `{name}`([^*]*)\*/", header)
    summary = note[1].strip(" ;.") if note else "see the C header"
    text = (
        f"function [result, err] = {name}({sig})\n"
        f"% {name.upper()} Call the C {name} function.\n"
        f"%   result = ricemath.conv.{name}({sig})\n"
        "%   Inputs: real vectors and real scalars; a peak is a vector of 10 values:\n"
        "%   index, position, height, fit_height, prominence, left_base, right_base,\n"
        "%   width, left_x, right_x (the indices count from 0).\n"
        "%   Output: a real value; find_peaks gives one row of 10 values for each peak;\n"
        "%   the _u form gives a struct with value and std_dev.\n"
        f"%   Note: {summary}.\n"
        "%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.\n"
        + COPYRIGHT
        + "\n"
    )
    if optional:
        text += (
            "    if ~isempty(varargin)\n"
            f"        if numel(varargin) ~= {count_u}\n"
            "            error('ricemath:conv:invalid_input', "
            "'Wrong number of uncertainty arguments');\n"
            "        end\n"
            f"        [result, err] = ricemath_conv_call(nargout, '{name}_u', "
            f"{{{arguments}, {extra}}});\n        return;\n    end\n"
        )
    text += f"    [result, err] = ricemath_conv_call(nargout, '{name}', {{{arguments}}});\nend\n"
    return body, text, len(inputs)


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Return generated paths, bound names, and skipped buffer functions."""
    header = (ROOT / "capi/include/ricemath_conv.h").read_text()
    files = {"miss_hit.cfg": "enable: false\n"}
    entries, adapters, skipped = [], [], []
    for name, signature in re.findall(r"int32_t rm_conv_(\w+)\(([^;]+)\);", header):
        # the forms of this language come with its own task
        if name.endswith(("_ratio", "_i64")):
            skipped.append(name)
            continue
        if name.endswith("_f32") or name == "error_kind":
            continue
        if name in MEASURE:
            adapter, wrapper, count = measure_adapter(name)
            adapters.append(adapter)
            files[f"+ricemath/+conv/{name}.m"] = wrapper
            entries.append(
                f'    {{"{name}", {count}, NULL, vector_{name}_dispatch}},\n'
            )
            continue
        prefixes = ("baseline_", "find_peaks", "peak_", "noise_std")
        if name.startswith(prefixes) and name not in RESAMPLE:
            skipped.append(name)  # no MATLAB adapter
            continue
        if name in RESAMPLE:
            adapter, wrapper, count = resample_adapter(name)
            adapters.append(adapter)
            files[f"+ricemath/+conv/{name}.m"] = wrapper
            entries.append(
                f'    {{"{name}", {count}, NULL, vector_{name}_dispatch}},\n'
            )
            continue
        params = signature.split(", ")
        if len(re.findall(r"\*", signature)) != 2 or "const " in signature:
            adapter, wrapper, count = vector_adapter(name, params)
            adapters.append(adapter)
            files[f"+ricemath/+conv/{name}.m"] = wrapper
            entries.append(
                f'    {{"{name}", {count}, NULL, vector_{name}_dispatch}},\n'
            )
            continue
        inputs = [param.rsplit(" ", 1) for param in params[:-2]]
        output_type = params[-2].split(" *")[0]
        args = [
            f"({kind})checked(a[{i}], {str(kind == 'size_t').lower()})"
            for i, (kind, _) in enumerate(inputs)
        ]
        call = ", ".join([*args, "&value", "detail"])
        narrow = name if name == "exact_scratch_len" else f"{name}_f32"
        invocation = (
            f"rm_conv_{name}({call})"
            if name == "exact_scratch_len"
            else f"single ? rm_conv_{narrow}({call}) : rm_conv_{name}({call})"
        )
        adapters.append(
            f"static int32_t call_{name}(const double *a, bool single, "
            "double *out, RmConvErrorDetail *detail) {\n"
            f"    {output_type} value = 0;\n"
            f"    (void)single; int32_t code = {invocation};\n"
            "    *out = (double)value;\n    return code;\n}\n"
        )
        entries.append(f'    {{"{name}", {len(inputs)}, call_{name}, NULL}},\n')
        arguments = ", ".join(item[1] for item in inputs)
        help_inputs = "".join(
            f"%   {param}: real integer array ({'samples' if kind == 'size_t' else 'code'}).\n"
            for kind, param in inputs
        )
        files[f"+ricemath/+conv/{name}.m"] = (
            f"function [result, err] = {name}({arguments})\n"
            f"% {name.upper()} Call the C {name} function.\n"
            f"%   result = ricemath.conv.{name}({arguments})\n{help_inputs}"
            "%   Output: real array, broadcast input shape; single if any input is single.\n"
            "%   Errors: ricemath:conv:<C kind>; invalid_input for invalid arguments.\n"
            + COPYRIGHT
            + f"\n    [result, err] = ricemath_conv_call(nargout, '{name}', {arguments});\nend\n"
        )
    names = [m.group(1) for m in (re.search(r'"(\w+)"', e) for e in entries) if m]
    files["+ricemath/+conv/version.m"] = (
        "function [result, err] = version()\n% VERSION Return the core library version string.\n"
        "%   result = ricemath.conv.version() takes no inputs.\n"
        "%   Output: version text. Errors: none.\n"
        + COPYRIGHT
        + "\n    [result, err] = ricemath_conv_call(nargout, 'version');\nend\n"
    )
    files["ricemath_conv_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
        + "".join(adapters)
        + "static const Entry entries[] = {\n"
        + "".join(entries)
        + "};\n"
    )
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
    paths = {
        str(path.relative_to(OUTPUT)) for path in OUTPUT.rglob("*") if path.is_file()
    }
    failed = False
    for name in sorted(paths | files.keys()):
        path = OUTPUT / name
        before = path.read_text() if path.exists() else ""
        after = files.get(name, "")
        if args.check and (before != after or name not in files):
            diff = "".join(
                difflib.unified_diff(
                    before.splitlines(keepends=True),
                    after.splitlines(keepends=True),
                    fromfile=name,
                    tofile=f"generated/{name}",
                )
            )
            print(diff or f"--- {name}\n+++ /dev/null\n")
            print(f"Generated file differs: {name}")
            failed = True
        elif not args.check and name in files:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(after)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
