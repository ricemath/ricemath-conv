"""Generate row-major axis references using independent sums and scipy N-D calls."""
import argparse
import datetime as dt
import pathlib
import platform
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import gen_batch as gb
import gen_fixtures as gf


def rows(w: gf.Out) -> list[str]:
    """Cover both axes, all modes, shapes, kinds, NaN locality and ordered errors."""
    result = []
    cases = [(1, 1, 0, 1, "full", "r"), (1, 7, 1, 8, "same", "c"),
             (7, 1, 0, 2, "valid", "c"), (3, 5, 1, 2, "full", "r"),
             (40, 3, 0, 32, "same", "c"), (3, 40, 1, 32, "valid", "c"),
             (3, 5, 0, 2, "full", "nan"), (3, 5, 1, 2, "same", "nan")]
    for index, (nr, nc, axis, nk, mode, kind) in enumerate(cases):
        function = "correlate_axis" if index % 2 else "convolve_axis"
        def values(n: int, kind: str = kind) -> gf.Cx:
            return ([((i * 7) % 19 - 9) / 8 for i in range(n)],
                    [((i * 3) % 11 - 5) / 16 for i in range(n)] if kind == "c" else None)
        x, k = gf.rounded(values(nr * nc), w.dtype), gf.rounded(values(nk), w.dtype)
        if kind == "nan":
            x[0][0] = float("nan")
        n, other = (nr, nc) if axis == 0 else (nc, nr)
        m = gb.fo.window(n, nk, mode)[1]
        blocks = []
        for j in range(other):
            ids = list(range(j, nr * nc, nc)) if axis == 0 else list(range(j * nc, (j + 1) * nc))
            part = ([x[0][i] for i in ids], None if x[1] is None else [x[1][i] for i in ids])
            blocks.append(gb.block(w, function.replace("axis", "batch"),
                                   gf.Case(str(index), part, k), mode))
        o, tol, scale, _ = zip(*blocks, strict=True)
        xx = gf.np.asarray(gf.x_list(gf.to_np(x, w.dtype), kind == "c")).reshape(
            (-1, 2) if kind == "c" else (nr, nc))
        if kind == "c":
            xx = (xx[:, 0] + 1j * xx[:, 1]).reshape(nr, nc)
        kk = gf.to_np(k, w.dtype)
        kernel = kk[0] if kind != "c" else kk[0] + 1j * kk[1]
        call = gf.signal.correlate if index % 2 else gf.signal.convolve
        xr = call(xx, kernel.reshape((nk, 1) if axis == 0 else (1, nk)), mode, method="direct")
        oracle = [s.split(',') for s in o]
        width = 2 if kind == "c" else 1
        ordered = [v for i in range(m) for b in oracle for v in b[i * width:(i + 1) * width]]
        fields = [function, str(index), "c" if kind == "c" else "r", mode, "-",
                  gf.lst(gf.flat(x)), gf.lst(gf.flat(k)), str(m * other), "-",
                  ','.join(ordered) if axis == 0 else ','.join(o), ';'.join(tol),
                  ';'.join(scale), gf.lst(gf.expected_values(
                      [(float(v.real), float(v.imag)) for v in xr.flat], kind == "c")),
                  str(nr), str(nc), str(axis)]
        result.append('\t'.join(fields))
    errors = [(0, 1, 0, [], [], "full", 0, "x"), (0, 1, 2, [1], [], "full", 0, "shape"),
              (2**64 - 1, 2, 0, [1], [], "full", 0, "shape"),
              (1, 1, 2, [1], [], "full", 0, "axis"), (1, 1, 0, [1], [], "full", 0, "k"),
              (1, 1, 0, [1], [1, 2], "valid", 0, "k"),
              (1, 1, 0, [1], [1], "full", 0, "out"),
              (1, 1, 0, [1], [1], "full", 1, "scratch"),
              (1, 1, 0, [1], [1], "full", 1, "lane")]
    for i, (nr, nc, axis, x, k, mode, out, error) in enumerate(errors):
        result.append('\t'.join(["correlate_axis" if i % 2 else "convolve_axis", f"error{i}",
                                 "r", mode, error, gf.lst(x), gf.lst(k), str(out),
                                 f"InvalidInput:{error}", "-", "-", "-", "-",
                                 str(nr), str(nc), str(axis)]))
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    header = (f"# gen_axis.py v1; Python {platform.python_version()}; {gf.versions()}; {args.date}\n"
              "# O: mpmath sums per lane; X: scipy N-D in type, within four bounds.\n"
              "# Per lane elem:pow2(2*(terms+2)), norm:4 (mirror <= 1); scale as batch.tsv.\n"
              f"# {gf.COLUMNS}\trows\tcols\taxis; tol/scale in lane order\n")
    for name, suffix in (("f64", ""), ("f32", "_f32")):
        (gf.ROOT / "tests" / "data" / f"axis{suffix}.tsv").write_text(
            header + '\n'.join(rows(gf.Out(name))) + '\n', encoding="utf-8")
