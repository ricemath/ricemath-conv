"""Generate direct FIR references from exact sums and scipy lfilter values."""
import argparse
import datetime as dt
import pathlib
import platform
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import gen_fixtures as gf


def rows(w: gf.Out) -> list[str]:
    """Cover real and complex lengths, then six named input errors."""
    result = []
    for kind in ("r", "c"):
        for nx, nk in ((1, 1), (5, 2), (40, 7), (5, 7)):
            signals = []
            for n in (nx, nk):
                re = [float(w.dtype(((i * 7 + 3) % 19 - 9) / 11)) for i in range(n)]
                im = [float(w.dtype(v / 3 + 0.2)) for v in re] if kind == "c" else None
                signals.append((re, im))
            c = gf.Case(f"{kind}-{nx}-{nk}", *signals)
            oracle, scales, ratio = gf.direct_values(c, gf.pairs(c.k), "linear", w)
            factor = gf.direct_k("direct_fir", c, min(nx, nk), ratio)
            x, k = gf.as_np(c.x, w.dtype), gf.as_np(c.k, w.dtype)
            padded = gf.np.concatenate([x, gf.np.zeros(nk - 1, dtype=x.dtype)])
            filtered = gf.signal.lfilter(k, gf.np.ones(1, dtype=x.dtype), padded)
            xr = gf.cx_np(filtered.astype(x.dtype), w.dtype)
            assert gf.x_elem(xr, oracle, scales, factor, w), c.name
            result.append("\t".join([
                "direct_fir", c.name, kind, "full", "-", gf.lst(gf.flat(c.x)),
                gf.lst(gf.flat(c.k)), str(nx + nk - 1), "-",
                gf.lst(gf.expected_values(oracle, is_complex=c.is_complex)), f"elem:{factor}",
                gf.lst(scales), gf.lst(gf.x_list(xr, is_complex=c.is_complex))]))
    result.extend("\t".join([
            "direct_fir", f"error-{error}", "r", "full", error,
            "empty" if error == "x" else "1", "empty" if error == "k" else "1,2",
            "1" if error == "out" else "2", f"InvalidInput:{error}", "-", "-", "-", "-"])
                  for error in ("x", "k", "history", "out", "input", "output"))
    return result

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    header = (f"# gen_direct_fir.py v1; Python {platform.python_version()}; "
              f"{gf.versions()}; {args.date}\n"
              "# O: exact sums checked against mpmath; elem:K=pow2(2*(terms+2)); "
              "scale=sum |k| |x|. X: scipy.signal.lfilter in type, within four bounds.\n"
              f"# {gf.COLUMNS}\n")
    for name, suffix in (("f64", ""), ("f32", "_f32")):
        path = gf.ROOT / "tests" / "data" / f"direct_fir{suffix}.tsv"
        path.write_text(header + "\n".join(rows(gf.Out(name))) + "\n", encoding="utf-8")
