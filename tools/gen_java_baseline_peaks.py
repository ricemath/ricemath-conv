"""Write the Java methods for baseline and peaks into java/src/main/java/com/ricemath/conv/Conv.java.

Run once from the repository root; the block between the two marker lines is replaced each time.
"""

from pathlib import Path

BEGIN = "    // BEGIN baseline and peaks (made by tools/gen_java_baseline_peaks.py)\n"
END = "    // END baseline and peaks\n"
P = {
    "x": "x values", "y": "y values", "baseline": "caller buffer for the baseline",
    "corrected": "caller buffer for y minus baseline", "left": "low and high of the left range",
    "right": "low and high of the right range", "degree": "polynomial degree, 0 to 8",
    "clips": "rounds of clipping", "lambda": "smoothness weight", "p": "asymmetry weight",
    "maxIter": "largest number of solves", "tol": "stop tolerance", "work": "work buffer",
    "blank": "blank curve", "scale": "blank scale", "stdY": "standard uncertainties of y",
    "stdBlank": "standard uncertainties of the blank",
    "outStd": "caller buffer for the standard uncertainty of the corrected curve",
    "limits": "min height, min prominence, min distance, min width and width fraction; NaN means no limit",
    "peaks": "caller buffer for the peaks", "lo": "low end of the range in x units",
    "hi": "high end of the range in x units", "n": "curve length in samples", "a": "first peak",
    "b": "second peak", "stdPosition": "two position uncertainties", "stdWidth": "two width uncertainties",
    "noise": "noise standard deviation", "stdProminence": "standard uncertainty of the prominence",
    "stdNoise": "standard uncertainty of the noise", "peak": "the peak",
}
out: list[str] = []


def m(sym: str, text: str, ret: str, rtype: str, params: list, body: str, suffix: str = "") -> None:
    """Add one documented public method."""
    name = "".join(w.capitalize() if i else w for i, w in enumerate(sym[8:].replace("_f32", "").split("_")))
    if sym.endswith("work_len_f32"):
        name += "F32"
    sig = ", ".join(f"{t} {n}" for t, n in params)
    s = f"    /** Calls {{@code {sym}}}: {text}\n"
    for _, n in params:
        s += f"     * @param {n} {P[n]}\n"
    s += f"     * @return {ret}\n     */\n"
    s += f"    public static {rtype} {name}({sig}) {{\n{body}    }}\n\n"
    out.append(s)


for f32 in (False, True):
    sfx = "_f32" if f32 else ""
    R = "float" if f32 else "double"
    A = R + "[]"
    PK = "PeakF32" if f32 else "Peak"
    flag = "true" if f32 else "false"
    conv = (lambda e: f"Float.intBitsToFloat((int) {e})") if f32 else (lambda e: f"Double.longBitsToDouble({e})")

    def c(name: str, args: str) -> str:
        return f'        return call("rm_conv_{name}{sfx}", {args});\n'

    def pair(r: str) -> str:
        return f"new {A}{{{conv(r + '[0]')}, {conv(r + '[1]')}}}"

    m("rm_conv_baseline_asls_work_len" + sfx, "work length.", "work length in double values", "long",
      [("long", "n")], c("baseline_asls_work_len", "n"))
    m("rm_conv_find_peaks_work_len" + sfx, "work length.", "work length in size_t words", "long",
      [("long", "n")], c("find_peaks_work_len", "n"))
    m("rm_conv_baseline_two_ranges" + sfx, "baseline from two x ranges.", "sample count", "long",
      [(A, "x"), (A, "y"), (A, "left"), (A, "right"), (A, "baseline"), (A, "corrected")],
      c("baseline_two_ranges", "x, y, new Ptr(left), new Ptr(right), new Out(baseline), new Out(corrected)"))
    m("rm_conv_baseline_polynomial" + sfx, "polynomial baseline with clipping.", "sample count", "long",
      [(A, "x"), (A, "y"), ("long", "degree"), ("long", "clips"), (A, "baseline"), (A, "corrected")],
      c("baseline_polynomial", "x, y, degree, clips, new Out(baseline), new Out(corrected)"))
    m("rm_conv_baseline_asls" + sfx, "asymmetric least squares baseline.", "number of solves", "long",
      [(A, "y"), (R, "lambda"), (R, "p"), ("long", "maxIter"), (R, "tol"), (A, "baseline"), (A, "corrected"),
       ("double[]", "work")],
      c("baseline_asls", "y, lambda, p, maxIter, tol, new Out(baseline), new Out(corrected), new Out(work)"))
    m("rm_conv_baseline_blank" + sfx, "baseline = scale * blank.", "sample count", "long",
      [(A, "y"), (A, "blank"), (R, "scale"), (A, "baseline"), (A, "corrected")],
      c("baseline_blank", "y, blank, scale, new Out(baseline), new Out(corrected)"))
    m("rm_conv_baseline_blank_u" + sfx, "blank baseline with standard uncertainties.", "sample count", "long",
      [(A, "y"), (A, "blank"), (R, "scale"), (A, "stdY"), (A, "stdBlank"), (A, "baseline"), (A, "corrected"),
       (A, "outStd")],
      c("baseline_blank_u", "y, blank, scale, stdY, stdBlank, new Out(baseline), new Out(corrected), new Out(outStd)"))
    m("rm_conv_find_peaks" + sfx, "find peaks and measure them.", "peak count", "long",
      [(A, "x"), (A, "y"), (A, "limits"), (PK + "[]", "peaks"), ("long[]", "work")],
      "        double[] fields = new double[peaks.length * 10];\n"
      "        for (int i = 0; i < peaks.length; i++)\n"
      "            if (peaks[i] != null) System.arraycopy(peaks[i].fields(), 0, fields, i * 10, 10);\n"
      f'        long n = call("rm_conv_find_peaks{sfx}", x, y, new Ptr(limits), new Peaks(fields, {flag}, true), new Out(work));\n'
      f"        for (int i = 0; i < n; i++) peaks[i] = {PK}.of(fields, i);\n        return n;\n")
    m("rm_conv_peak_area" + sfx, "area of the curve between lo and hi.", "area", R,
      [(A, "x"), (A, "y"), (R, "lo"), (R, "hi")],
      f'        long[] r = run("rm_conv_peak_area{sfx}", false, x, y, lo, hi, new Res());\n        return {conv("r[0]")};\n')
    m("rm_conv_peak_area_baseline" + sfx, "area above the chord between the curve values at lo and hi.", "area", R,
      [(A, "x"), (A, "y"), (R, "lo"), (R, "hi")],
      f'        long[] r = run("rm_conv_peak_area_baseline{sfx}", false, x, y, lo, hi, new Res());\n        return {conv("r[0]")};\n')
    for nm, tx in (("peak_area_u", "area with standard uncertainty."),
                   ("peak_area_baseline_u", "baseline area with standard uncertainty.")):
        m(f"rm_conv_{nm}{sfx}", tx, "value and standard uncertainty", A,
          [(A, "x"), (A, "y"), (A, "stdY"), (R, "lo"), (R, "hi")],
          f'        long[] r = run("rm_conv_{nm}{sfx}", false, x, y, stdY, lo, hi, new Res(), new Res());\n        return {pair("r")};\n')
    m("rm_conv_peak_resolution" + sfx, "resolution of two peaks.", "resolution", R, [(PK, "a"), (PK, "b")],
      f'        long[] r = run("rm_conv_peak_resolution{sfx}", false, new Peaks(a.fields(), {flag}, false), new Peaks(b.fields(), {flag}, false), new Res());\n        return {conv("r[0]")};\n')
    m("rm_conv_peak_resolution_u" + sfx, "resolution with standard uncertainty.", "value and standard uncertainty", A,
      [(PK, "a"), (PK, "b"), (A, "stdPosition"), (A, "stdWidth")],
      f'        long[] r = run("rm_conv_peak_resolution_u{sfx}", false, new Peaks(a.fields(), {flag}, false), new Peaks(b.fields(), {flag}, false), new Ptr(stdPosition), new Ptr(stdWidth), new Res(), new Res());\n        return {pair("r")};\n')
    m("rm_conv_noise_std" + sfx, "noise of a curve without a peak.", "noise standard deviation", R, [(A, "y")],
      f'        long[] r = run("rm_conv_noise_std{sfx}", false, y, new Res());\n        return {conv("r[0]")};\n')
    m("rm_conv_peak_snr" + sfx, "signal to noise ratio of a peak.", "ratio", R, [(PK, "peak"), (R, "noise")],
      f'        long[] r = run("rm_conv_peak_snr{sfx}", false, new Peaks(peak.fields(), {flag}, false), noise, new Res());\n        return {conv("r[0]")};\n')
    m("rm_conv_peak_snr_u" + sfx, "ratio with standard uncertainty.", "value and standard uncertainty", A,
      [(PK, "peak"), (R, "noise"), (R, "stdProminence"), (R, "stdNoise")],
      f'        long[] r = run("rm_conv_peak_snr_u{sfx}", false, new Peaks(peak.fields(), {flag}, false), noise, stdProminence, stdNoise, new Res(), new Res());\n        return {pair("r")};\n')

path = Path("java/src/main/java/com/ricemath/conv/Conv.java")
text = path.read_text(encoding="utf-8")
block = BEGIN + "".join(out) + END
if BEGIN in text:
    head, rest = text.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    text = head + block + tail
else:
    text = text.rstrip()[:-1] + "\n" + block + "}\n"
path.write_text(text, encoding="utf-8")
