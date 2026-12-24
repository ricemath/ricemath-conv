// Replay of tests/data/resample.tsv and tests/data/smoothing.tsv through the module (calls 52 to 73),
// with the tolerance of the Rust tests, and one invalid input for each family.
// Usage: RICEMATH_CONV_WASM=<module.wasm> node --test wasm/tests/smoothing.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { load, ConvError } from "../js/conv.js";

const path = process.env.RICEMATH_CONV_WASM ?? process.argv.find((a) => a.endsWith(".wasm"));
assert.ok(path, "set RICEMATH_CONV_WASM to the module");
const m = (await load(readFileSync(path))).f64;
const rows = (file, name) => readFileSync(new URL(`../../tests/data/${file}`, import.meta.url), "utf8")
  .split("\n").filter((l) => l && !l.startsWith("#")).map((l) => l.split("\t")).filter((c) => c[0] === name);
const list = (s) => (s === "-" ? [] : s.split(",").map(Number));
const num = Number;
const close = (got, want, tol, label) => {
  assert.equal(got.length, want.length, label);
  got.forEach((v, i) => assert.ok(Math.abs(v - want[i]) <= tol, `${label}[${i}]: ${v} ${want[i]}`));
};
const EDGE = { reflect: 0, nearest: 1, constant: 2, periodic: 3 };
const has = (file, name) => { const r = rows(file, name); assert.ok(r.length > 0, name); return r; };

test("resampling rows", () => {
  for (const c of has("resample.tsv", "upfirdn")) close(m.upfirdn(list(c[5]), list(c[6]), num(c[2]), num(c[3])), list(c[7]), 0, c[1]);
  for (const c of has("resample.tsv", "upfirdn_len")) { const [nx, nh] = c[4].split(",").map(Number); assert.equal(m.upfirdnLen(nx, nh, num(c[2]), num(c[3])), num(c[7])); }
  for (const c of has("resample.tsv", "resample_poly_len")) assert.equal(m.resamplePolyLen(num(c[4]), num(c[2]), num(c[3])), num(c[7]));
  for (const c of has("resample.tsv", "kaiser_filter_len")) assert.equal(m.kaiserFilterLen(num(c[2]), num(c[3]), num(c[4])), num(c[7]));
  for (const c of has("resample.tsv", "kaiser_lowpass")) { const [h, b] = c[4].split(",").map(Number); close(m.kaiserLowpass(num(c[2]), num(c[3]), h, b), list(c[7]), 1e-14, c[1]); }
  for (const c of has("resample.tsv", "resample_poly")) close(m.resamplePoly(list(c[5]), list(c[6]), num(c[2]), num(c[3])), list(c[7]), 1e-13 * num(c[8]), c[1]);
  for (const c of has("resample.tsv", "resample_poly_kaiser")) { const [h, b] = c[4].split(",").map(Number); close(m.resamplePolyKaiser(list(c[5]), num(c[2]), num(c[3]), h, b), list(c[7]), 1e-13 * num(c[8]), c[1]); }
  for (const c of has("resample.tsv", "resample_fourier")) close(m.resampleFourier(list(c[5]), list(c[7]).length), list(c[7]), 1e-13 * Math.max(num(c[8]), 1), c[1]);
  for (const c of has("resample.tsv", "upfirdn_u")) close(m.upfirdnU(list(c[5]), list(c[6]), list(c[4]), num(c[2]), num(c[3])).stdDev, list(c[7]), 1e-13, c[1]);
  for (const c of has("resample.tsv", "resample_poly_u")) close(m.resamplePolyU(list(c[5]), list(c[6]), list(c[4]), num(c[2]), num(c[3])).stdDev, list(c[7]), 1e-14, c[1]);
  for (const c of has("resample.tsv", "resample_fourier_u")) close(m.resampleFourierU(list(c[5]), list(c[4]), list(c[7]).length).stdDev, list(c[7]), 1e-13, c[1]);
});

test("smoothing rows", () => {
  const f = "smoothing.tsv";
  for (const c of has(f, "savgol_coeffs")) close(m.savgolCoeffs(num(c[2]), num(c[3]), num(c[4]), num(c[5])), list(c[9]), 1e-13, c[1]);
  for (const c of has(f, "savgol_coeffs_work_len")) assert.equal(m.savgolCoeffsWorkLen(num(c[2]), num(c[3])), num(c[9]));
  for (const c of has(f, "savgol_filter_work_len")) assert.equal(m.savgolFilterWorkLen(num(c[2]), num(c[3])), num(c[9]));
  for (const c of has(f, "savgol_filter")) close(m.savgolFilter(list(c[7]), num(c[2]), num(c[3]), num(c[4]), num(c[5]), EDGE[c[6]], 0), list(c[9]), 1e-12, c[1]);
  for (const c of has(f, "savgol_filter_u")) close(m.savgolFilterU(list(c[7]), list(c[8]), num(c[2]), num(c[3]), num(c[4]), num(c[5]), EDGE[c[6]], 0).stdDev, list(c[9]), 1e-13, c[1]);
  for (const c of has(f, "gaussian_kernel")) close(m.gaussianKernel(num(c[2]), num(c[3]), num(c[4])), list(c[9]), 1e-14, c[1]);
  for (const c of has(f, "gaussian_kernel_len")) assert.equal(m.gaussianKernelLen(num(c[2]), num(c[4])), num(c[9]));
  for (const c of has(f, "gaussian_filter_1d")) close(m.gaussianFilter1d(list(c[7]), num(c[2]), num(c[3]), num(c[4]), EDGE[c[6]], 0), list(c[9]), 1e-13, c[1]);
  for (const c of has(f, "gaussian_filter_1d_u")) close(m.gaussianFilter1dU(list(c[7]), list(c[8]), num(c[2]), num(c[3]), num(c[4]), EDGE[c[6]], 0).stdDev, list(c[9]), 1e-13, c[1]);
  for (const c of [...has(f, "gaussian_filter_2d"), ...has(f, "gaussian_filter_3d")]) {
    const [shape, sigma, order, trunc] = c[8].split("|");
    const sh = list(shape), sg = list(sigma), od = list(order);
    const got = sh.length === 2
      ? m.gaussianFilter2d(list(c[7]), sh[0], sh[1], sg[0], sg[1], od[0], od[1], num(trunc), EDGE[c[6]], 0)
      : m.gaussianFilter3d(list(c[7]), sh[0], sh[1], sh[2], sg[0], sg[1], sg[2], od[0], od[1], od[2], num(trunc), EDGE[c[6]], 0);
    close(got, list(c[9]), 1e-13, c[1]);
  }
});

test("invalid input names the argument", () => {
  const fails = (fn, input) => assert.throws(fn, (e) => e instanceof ConvError && e.input === input, input);
  fails(() => m.upfirdn([1], [1], 0, 1), "up");
  fails(() => m.resamplePoly([1, 2], [1, 1], 1, 1), "h");
  fails(() => m.kaiserLowpass(2, 1, 4, 101), "beta");
  fails(() => m.savgolFilter([1, 2], 6, 3, 0, 1, 0, 0), "window");
  fails(() => m.gaussianKernel(0, 0, 3), "sigma");
  fails(() => m.gaussianFilter1d([1, 2], 1, 0, 3, 4, 0), "edge");
});
