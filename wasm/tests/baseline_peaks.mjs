// Replay of tests/data/baseline.tsv and tests/data/peaks.tsv through the module (calls 74 to 90),
// with the tolerance of the Rust tests, and one invalid input for each family.
// Usage: RICEMATH_CONV_WASM=<module.wasm> node --test wasm/tests/baseline_peaks.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { load, ConvError } from "../js/conv.js";

const path = process.env.RICEMATH_CONV_WASM ?? process.argv.find((a) => a.endsWith(".wasm"));
assert.ok(path, "set RICEMATH_CONV_WASM to the module");
const m = (await load(readFileSync(path))).f64;
const rows = (file, name) => {
  const found = readFileSync(new URL(`../../tests/data/${file}`, import.meta.url), "utf8")
    .split("\n").filter((l) => l && !l.startsWith("#")).map((l) => l.split("\t")).filter((c) => c[0] === name);
  assert.ok(found.length > 0, name);
  return found;
};
const list = (s) => (s === "-" || s === "" ? [] : s.split(",").map(Number));
const num = Number;
const close = (got, want, tol, label) => {
  assert.equal(got.length, want.length, label);
  got.forEach((v, i) => assert.ok(Math.abs(v - want[i]) <= tol, `${label}[${i}]: ${v} ${want[i]}`));
};
const near = (got, want, tol, label) => assert.ok(Math.abs(got - want) <= tol * (1 + Math.abs(want)), `${label}: ${got} ${want}`);
const opt = (v) => (Number.isNaN(v) ? undefined : v);

test("baseline rows", () => {
  const f = "baseline.tsv";
  for (const c of rows(f, "baseline_two_ranges")) close(m.baselineTwoRanges(list(c[6]), list(c[7]), [num(c[2]), num(c[3])], [num(c[4]), num(c[5])]).baseline, list(c[8]), 1e-12, c[1]);
  for (const c of rows(f, "baseline_polynomial")) close(m.baselinePolynomial(list(c[6]), list(c[7]), num(c[2]), num(c[3])).baseline, list(c[8]), 1e-8, c[1]);
  for (const c of rows(f, "baseline_asls")) {
    const r = m.baselineAsls(list(c[7]), num(c[2]), num(c[3]), num(c[4]), num(c[5]));
    assert.ok(r.iterations >= 2 && r.iterations < 200, c[1]);
    close(r.baseline, list(c[8]), 1e-8, c[1]);
  }
  for (const c of rows(f, "baseline_asls_work_len")) assert.equal(m.baselineAslsWorkLen(num(c[2])), list(c[8])[0]);
  for (const c of rows(f, "baseline_blank")) close(m.baselineBlank(list(c[7]), list(c[6]), num(c[2])).corrected, list(c[8]), 1e-12, c[1]);
  for (const c of rows(f, "baseline_blank_u")) close(m.baselineBlankU(list(c[7]), list(c[6]), num(c[2]), num(c[3]), num(c[4])).stdDev, list(c[8]), 1e-12, c[1]);
});

test("peak rows", () => {
  const f = "peaks.tsv";
  for (const c of rows(f, "find_peaks")) {
    const x = list(c[6]);
    const y = list(c[7]);
    const want = list(c[8]);
    const got = m.findPeaks(x, y, { widthFraction: num(c[2]), minProminence: opt(num(c[3])), minDistance: opt(num(c[4])), minHeight: opt(num(c[5])) });
    if (c[1] === "gauss") {
      const p = got[0];
      assert.ok(Math.abs(p.position - want[0]) < 1e-4 && Math.abs(p.fitHeight - want[1]) < 1e-5 && Math.abs(p.width - want[2]) < 3e-3, c[1]);
      assert.ok(Math.abs(m.peakArea(x, y, x[0], x[x.length - 1]) - want[3]) < 1e-8, "gauss area");
      continue;
    }
    assert.equal(got.length * 10, want.length, c[1]);
    got.forEach((p, i) => {
      const w = want.slice(10 * i, 10 * i + 10);
      assert.equal(p.index, w[0]);
      assert.equal(p.leftBase, w[5]);
      assert.equal(p.rightBase, w[6]);
      [p.position, p.height, p.fitHeight, p.prominence, p.width, p.leftX, p.rightX].forEach((v, k) => near(v, [w[1], w[2], w[3], w[4], w[7], w[8], w[9]][k], 1e-12, c[1]));
    });
  }
  for (const c of rows(f, "find_peaks_work_len")) assert.equal(m.findPeaksWorkLen(num(c[2])), list(c[8])[0]);
  for (const c of rows(f, "peak_area")) near(m.peakArea(list(c[6]), list(c[7]), num(c[2]), num(c[3])), list(c[8])[0], 1e-12, c[1]);
  for (const c of rows(f, "peak_area_baseline")) near(m.peakAreaBaseline(list(c[6]), list(c[7]), num(c[2]), num(c[3])), list(c[8])[0], 1e-12, c[1]);
  for (const [name, fn] of [["peak_area_u", "peakAreaU"], ["peak_area_baseline_u", "peakAreaBaselineU"]]) {
    for (const c of rows(f, name)) {
      const r = m[fn](list(c[6]), list(c[7]), num(c[4]), num(c[2]), num(c[3]));
      near(r.value, list(c[8])[0], 1e-12, c[1]);
      near(r.stdDev, list(c[8])[1], 1e-12, c[1]);
    }
  }
  for (const c of rows(f, "peak_resolution")) near(m.peakResolution({ position: num(c[2]), width: num(c[3]) }, { position: num(c[4]), width: num(c[5]) }), list(c[8])[0], 1e-12, c[1]);
  for (const c of rows(f, "peak_resolution_u")) {
    const r = m.peakResolutionU({ position: num(c[2]), width: num(c[3]) }, { position: num(c[4]), width: num(c[5]) }, list(c[6]), list(c[7]));
    near(r.value, list(c[8])[0], 1e-12, c[1]);
    near(r.stdDev, list(c[8])[1], 1e-12, c[1]);
  }
  for (const c of rows(f, "noise_std")) near(m.noiseStd(list(c[7])), list(c[8])[0], 1e-12, c[1]);
  for (const c of rows(f, "peak_snr")) near(m.peakSnr({ prominence: num(c[2]) }, num(c[3])), list(c[8])[0], 1e-12, c[1]);
  for (const c of rows(f, "peak_snr_u")) {
    const r = m.peakSnrU({ prominence: num(c[2]) }, num(c[3]), num(c[4]), num(c[5]));
    near(r.value, list(c[8])[0], 1e-12, c[1]);
    near(r.stdDev, list(c[8])[1], 1e-12, c[1]);
  }
});

test("invalid input names the argument", () => {
  const fails = (fn, input) => assert.throws(fn, (e) => e instanceof ConvError && e.input === input, input);
  const x = [0, 1, 2, 3, 4];
  const y = [1, 2, 3, 4, 5];
  fails(() => m.baselineTwoRanges(x, y.slice(0, 4), [0, 1], [3, 4]), "y");
  fails(() => m.baselinePolynomial(x, y, 9, 0), "degree");
  fails(() => m.baselineAsls(y, -1, 0.1, 5, 1e-6), "lambda");
  fails(() => m.baselineBlank(y, y.slice(0, 3), 1), "blank");
  fails(() => m.findPeaks(x, y, { widthFraction: 0 }), "width_fraction");
  fails(() => m.peakArea(x, y, 1, 9), "hi");
  fails(() => m.peakSnr({ prominence: 1 }, 0), "noise");
  fails(() => m.noiseStd([1]), "y");
  assert.throws(() => m.baselineAsls([0, 0, 20, 0, 0, 0], 100, 0.01, 1, 1e-12), (e) => e instanceof ConvError && e.code === "no_value");
});
