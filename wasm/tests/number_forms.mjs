// Given inventory forms, named wrappers must exist and preserve the plain results.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { load, ConvError } from "../js/conv.js";
const path = process.env.RICEMATH_CONV_WASM;
assert.ok(path, "set RICEMATH_CONV_WASM");
const m = await load(readFileSync(path));
const rows = readFileSync(new URL("../../docs/number-forms.tsv", import.meta.url), "utf8").trimEnd().split("\n").slice(1).map(l => l.split("\t"));
const page = readFileSync(new URL("../js/README.md", import.meta.url), "utf8");
const camel = n => n.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const examples = {
  baseline_two_ranges: [[0,1,2,3,4], [1,2,3,2,1], [0,1], [3,4]],
  baseline_polynomial: [[0,1,2,3,4], [1,2,3,2,1], 1, 0],
  baseline_asls: [[1,2,3,2,1], 100, 0.01, 10, 0.000001],
  baseline_blank: [[1,2,3], [0.5,0.5,0.5], 1],
  find_peaks: [[0,1,2,3,4,5,6], [0,1,0,2,0,3,0], {widthFraction:0.5}],
  peak_area: [[0,1,2,3], [1,2,3,4], 0, 3],
  peak_area_baseline: [[0,1,2,3], [1,2,3,4], 0, 3],
  peak_resolution: [{}, {}],
  noise_std: [[1,3]],
  peak_snr: [{}, 2],
  upfirdn: [[1,2,3], [1,1], 2, 1],
  kaiser_lowpass: [2,1,4,5],
  resample_poly: [[1,2,3,4], [0.5,1,0.5], 2, 1],
  resample_poly_kaiser: [[1,2,3,4], 2,1,4,5],
  resample_fourier: [[1,2,3,4], 8],
  savgol_coeffs: [5,2,0,1],
  savgol_filter: [[1,2,3,4,5,6], 3,1,0,1,1,0],
  gaussian_kernel_len: [2,4],
  gaussian_kernel: [1,0,2],
  gaussian_filter_1d: [[1,2,3,4,5], 1,0,2,1,0],
  gaussian_filter_2d: [[1,1,1,1,1,1], 2,3,1,1,0,0,2,1,0],
  gaussian_filter_3d: [[1,1,1,1,1,1,1,1], 2,2,2,1,1,1,0,0,0,2,1,0],
};
function sameCall(actual, expected) {
  let want;
  try { want = expected(); }
  catch (e) { assert.throws(actual, err => err instanceof ConvError && err.status === e.status && err.input === e.input); return; }
  assert.deepEqual(actual(), want);
}
const round = v => typeof v === "number" ? Math.fround(v) : Array.isArray(v) || ArrayBuffer.isView(v) ? Array.from(v, round) : v && typeof v === "object" ? Object.fromEntries(Object.entries(v).map(([k,x]) => [k, round(x)])) : v;
for (const row of rows) {
  const name = camel(row[1]);
  for (const [column, suffix] of [[3,"F32"], [5,"Ratio"], [6,"I64"]]) {
    if (row[column] === "-") {
      test(`Given ${row[1]} has no ${suffix} entry, the named form is absent`, () => {
        assert.equal(m.f64[name + suffix], undefined);
        assert.equal(m.f32[name + suffix], undefined);
      });
      continue;
    }
    test(`Given ${row[1]} ${suffix}, inventory coverage and example`, () => {
      const fn = m.f64[name + suffix];
      if (!fn) { assert.ok(page.includes(`\`${row[1]}_${suffix.toLowerCase()}\``), `missing ${name + suffix} or page reason`); return; }
      assert.ok(examples[row[1]], `missing example: ${row[1]}`);
      const args = examples[row[1]];
      if (suffix === "F32") sameCall(() => fn(...args), () => round(m.f32[name](...args.map(round))));
      else {
        const convert = v => typeof v === "number" ? (Number.isInteger(v) ? BigInt(v) : {num:BigInt(Math.round(v * 2)), den:2n}) : Array.isArray(v) ? v.map(convert) : v;
        sameCall(() => fn(...args.map(convert)), () => m.f64[name](...args));
      }
      assert.equal(typeof m.f32[name + suffix], "function");
    });
  }
}
test("Given rounded ratios, unsafe integers and invalid denominators fail", () => {
  for (const v of [2n**53n+1n, 2n**63n, -(2n**63n)-1n, {num:1n,den:0n}, {num:2n**53n+1n,den:1n}, {num:1n,den:2n**63n}]) {
    assert.throws(() => m.f64.gaussianKernelLenRatio(v, 4n), ConvError);
  }
  assert.equal(m.f64.gaussianKernelLenRatio({num:4n,den:2n}, 4n), 17);
  assert.equal(m.f64.gaussianKernelLenRatio(2n, {num:-4n,den:-1n}), 17);
  assert.throws(() => m.f64.gaussianKernelLenI64(2n**53n+1n, 4n), ConvError);
});
test("Given f32 overflow, rounding reaches the existing input checks", () => {
  assert.throws(() => m.f64.gaussianKernelLenF32(1e40, 4), ConvError);
  assert.throws(() => m.f64.baselineBlankF32([1e40], [0], 1), ConvError);
});
test("Given optional peak limits, F32 keeps the existing optional call", () => {
  assert.deepEqual(m.f64.findPeaksF32([0,1,2], [0,1,0]), m.f32.findPeaks([0,1,2], [0,1,0]));
});
test("Given fractional real inputs, F32 rounds both inputs and results", () => {
  const x = new Float64Array([0.1, 0.2, 0.3]);
  const y = new Float64Array([0.3, 0.7, 0.9]);
  assert.deepEqual(m.f64.baselineBlankF32(y, x, 0.1), round(m.f32.baselineBlank(round(y), round(x), Math.fround(0.1))));
  assert.deepEqual([...x], [0.1,0.2,0.3]);
});
test("Given mixed ratio arrays, rounded results agree and invalid samples fail", () => {
  assert.equal(m.f64.peakAreaRatio([0n, {num:2n,den:2n}], [{num:1n,den:2n}, 1n], 0n, 1n), m.f64.peakArea([0,1], [0.5,1], 0,1));
  for (const name of ["noiseStdRatio", "noiseStdI64"]) {
    for (const bad of [2n**53n+1n, 2n**63n, -(2n**63n)-1n]) {
      assert.throws(() => m.f64[name]([1n, bad]), ConvError);
    }
    assert.throws(() => m.f64[name](null), ConvError);
  }
  assert.throws(() => m.f64.noiseStdRatio([1n, {num:1n,den:0n}]), ConvError);
  assert.throws(() => m.f64.gaussianKernelLenI64({num:2n,den:1n}, 4n), ConvError);
  assert.throws(() => m.f64.gaussianKernelLenRatio(2, 4n), ConvError);
});
