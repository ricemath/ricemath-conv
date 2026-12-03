"""Generate jagged batch references from independent per-signal formulas."""
import argparse
import datetime as dt
import math
import pathlib
import platform
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as fo
import gen_fixtures as gf
import mirror as mi


def block(w: gf.Out, function: str, c: gf.Case, mode: str) -> tuple[str, ...]:
    """Evaluate route O, check the mirror bound, and retain route X within four bounds."""
    kk = gf.pairs(c.k)
    if function == "correlate_batch":
        kk = [(a, -b) for a, b in reversed(kk)]
    start, n = fo.window(len(c.x[0]), len(kk), mode)
    method = fo.choose(len(c.x[0]), len(kk), is_complex=c.is_complex, finite=c.finite())
    single = gf.x_linear(function.replace("batch", "auto"), c, mode, w.dtype)
    assert single is not None, (function, c.name, "route X unavailable")
    xr = gf.cx_np(single, w.dtype)
    oracle = [] if not c.finite() else [
        (float(v.real), float(v.imag)) for v in fo.full_mp(
            fo.to_pairs(*c.x), [(fo.exact(a), fo.exact(b)) for a, b in kk])]
    if method == "direct":
        direct, scales, ratio = gf.direct_values(c, kk, "linear", w)
        factor = gf.direct_k(function, c, min(len(c.x[0]), len(kk)), ratio)
        oracle = (oracle if c.finite() else direct)[start:start + n]
        scales = scales[start:start + n]
        tol, scale = f"elem:{factor}", gf.lst(scales)
        keep = gf.x_elem(xr, oracle, scales, factor, w)
    else:
        oracle = oracle[start:start + n]
        xs, ks = gf.to_np(c.x, w.dtype), gf.to_np(([a for a, _ in kk], [b for _, b in kk]), w.dtype)
        size = (fo.fft_len if method == "fft" else fo.oa_block_len)(len(c.x[0]), len(kk))
        mirror = mi.fft_full(xs, ks) if method == "fft" else mi.oa_full(xs, ks, size)
        norm_scale = gf.norm_scale(c, size)
        ratio = gf.err_ratio_norm((mirror[0][start:start + n], mirror[1][start:start + n]),
                                  oracle, norm_scale, w)
        assert ratio <= 1, (function, c.name, ratio)
        tol, scale = "norm:4", gf.fmt(norm_scale)
        keep = gf.x_norm(xr, oracle, norm_scale, 4, w)
    assert keep, (function, c.name, "route X exceeds four bounds")
    return (gf.lst(gf.expected_values(oracle, is_complex=c.is_complex)), tol, scale,
            gf.lst(gf.x_list(xr, is_complex=c.is_complex)))


def rows(w: gf.Out, function: str) -> list[str]:
    """Cover one, three and five signals, all modes, all methods, NaN and input errors."""
    result = []
    cases = [([1], 1, "full", "r"), ([1, 65, 300], 32, "same", "c"),
             ([32, 33, 65, 127, 300], 32, "valid", "c"),
             ([7, 2, 10], 4, "same", "r"),
             ([3, 5, 7], 2, "full", "nan")]
    for index, (lens, nk, mode, kind) in enumerate(cases):
        def values(n: int, kind: str = kind) -> gf.Cx:
            re = [float(w.dtype(((i * 7 + 3) % 19 - 9) / 11)) for i in range(n)]
            return re, [float(w.dtype(v / 3 + 0.2)) for v in re] if kind == "c" else None
        x, k = values(sum(lens)), values(nk)
        if kind == "nan":
            x[0][lens[0] + 1] = math.nan
        blocks, offset = [], 0
        for n in lens:
            part = (x[0][offset:offset + n], None if x[1] is None else x[1][offset:offset + n])
            blocks.append(block(w, function, gf.Case(str(index), part, k), mode))
            offset += n
        o, tol, scale, xr = zip(*blocks, strict=True)
        fields = [function, str(index), "c" if kind == "c" else "r", mode, "-",
                  gf.lst(gf.flat(x)), gf.lst(gf.flat(k)),
                  str(sum(fo.window(n, nk, mode)[1] for n in lens)),
                  "-", ",".join(o), ";".join(tol), ";".join(scale), ",".join(xr),
                  ",".join(map(str, lens))]
        result.append("\t".join(fields))
    errors = [([], [], [], "full", 0, "x"), ([1], [], [], "full", 0, "lens"),
              ([1], [0, 1], [], "full", 0, "lens"), ([1, 2], [1], [], "full", 0, "lens"),
              ([1], [2], [], "full", 0, "lens"), ([1], [1], [], "full", 0, "k"),
              ([1, 2, 3], [2, 1], [1, 2], "valid", 0, "k"),
              ([1, 2], [1, 1], [1], "full", 1, "out"), ([1], [1], [1], "full", 1, "scratch"),
              ([1], [2**64 - 1, 1], [1], "full", 1, "lens")]
    for index, (x, lens, k, mode, out, error) in enumerate(errors):
        param = "short" if error == "scratch" else "-"
        result.append("\t".join([function, f"error{index}", "r", mode, param,
                                 gf.lst(x), gf.lst(k),
                                 str(out), f"InvalidInput:{error}", "-", "-", "-", "-",
                                 ",".join(map(str, lens)) or "empty"]))
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    header = (f"# gen_batch.py v1; Python {platform.python_version()}; "
              f"{gf.versions()}; {args.date}\n"
              "# O: full_mp and direct sums; X: scipy auto in type, within four bounds.\n"
              "# Per signal: elem:K=pow2(2*(terms+2)); norm:4, mirror error <= 1; "
              "scale as values.tsv.\n"
              f"# {gf.COLUMNS}\tlens; tol and scale blocks separated by semicolons\n")
    for name, suffix in (("f64", ""), ("f32", "_f32")):
        writer = gf.Out(name)
        path = gf.ROOT / "tests" / "data" / f"batch{suffix}.tsv"
        path.parent.mkdir(parents=True, exist_ok=True)
        data = rows(writer, "convolve_batch") + rows(writer, "correlate_batch")
        path.write_text(header + "\n".join(data) + "\n", encoding="utf-8")
