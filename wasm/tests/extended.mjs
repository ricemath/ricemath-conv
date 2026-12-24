// Checks of the uncertainty, 3-D, exact and L-curve members (wasm calls 31 to 51).
// Usage: node --test wasm/tests/extended.mjs <module.wasm>   or   RICEMATH_CONV_WASM=<module.wasm>
// Scenarios: javascript_header_coverage, javascript_uncertainty_parity, javascript_invalid_uncertainty,
// javascript_propagation_references, javascript_documented_api.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { load, ConvError, amplitudePhase } from "../js/conv.js";

const path = process.env.RICEMATH_CONV_WASM ?? process.argv.find((a) => a.endsWith(".wasm"));
assert.ok(path, "set RICEMATH_CONV_WASM to the module");
const m = await load(readFileSync(path));
const x = [1, 2, 3, 4, 5, 6, 7, 8];
const k = [0.5, 0.25, 0.125];
const bits = (v) => v.map((a) => Buffer.from(new Float64Array([a]).buffer).toString("hex"));

test("javascript_header_coverage: every header function has a member or is internal", () => {
  const header = readFileSync(new URL("../../capi/include/ricemath_conv.h", import.meta.url), "utf8");
  const names = [...new Set([...header.matchAll(/int32_t rm_conv_([a-z0-9_]+?)(?:_f32)?\(/g)].map((r) => r[1]))];
  const camel = (s) => s.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase()).replace(/(\d)d$/, "$1d");
  // Internal: the C helpers that only size C buffers or are C-only entry points.
  // Not yet in JavaScript: the resampling and smoothing functions wait for their own language row.
  const internal = new Set([
    "error_kind", "error_kind_name", "version",
    "upfirdn_len", "resample_poly_len", "kaiser_filter_len", "upfirdn", "upfirdn_u",
    "kaiser_lowpass", "resample_poly", "resample_poly_u", "resample_poly_kaiser",
    "resample_fourier", "resample_fourier_u", "savgol_coeffs_work_len", "savgol_filter_work_len",
    "gaussian_kernel_len", "savgol_coeffs", "savgol_filter", "savgol_filter_u", "gaussian_kernel",
    "gaussian_filter_1d", "gaussian_filter_1d_u", "gaussian_filter_2d", "gaussian_filter_3d",
  ]);
  const missing = names.filter((n) => !internal.has(n) && typeof m.f64[camel(n)] !== "function" && !m.functionNames.includes(n));
  assert.deepEqual(missing, []);
  for (const name of ["exact_scratch_len", "output_len_3d", "u_work_len", "u3_work_len"]) {
    assert.ok(typeof m.f64[camel(name)] === "function", name);
  }
});

test("javascript_uncertainty_parity: values equal the plain call; zero in, zero out", () => {
  for (const api of [m.f64, m.f32]) {
    for (const name of ["convolve", "correlate", "fftconvolve", "fftcorrelate", "oaconvolve", "oacorrelate"]) {
      const plain = api[name](x, k, 0);
      const u = api[name](x, k, 0, { stdDev: 0.1, stdDevK: [0, 0.01, 0] });
      assert.deepEqual(bits(u.value), bits(plain), name);
      assert.equal(u.stdDev.length, plain.length);
      assert.ok(u.stdDev.every((s) => Number.isFinite(s) && s >= 0));
      const zero = api[name](x, k, 0, { stdDev: 0 });
      assert.ok(zero.stdDev.every((s) => s === 0), name);
    }
    for (const name of ["circularConvolve", "circularCorrelate"]) {
      const u = api[name](x, k, { stdDev: x.map(() => 0.1) });
      assert.deepEqual(bits(u.value), bits(api[name](x, k)));
    }
    const w = api.wienerDeconvolve(x, k, 100, { stdDev: 0.1 });
    assert.deepEqual(bits(w.value), bits(api.wienerDeconvolve(x, k, 100)));
    const nsr = x.map(() => 0.01);
    const n = api.wienerDeconvolveNsr(x, k, nsr, { stdDev: 0.1 });
    assert.deepEqual(bits(n.value), bits(api.wienerDeconvolveNsr(x, k, nsr)));
    const g = api.tikhonovGcv(x, k, 0.5, { stdDev: 0.1 });
    assert.equal(g.value, api.tikhonovGcv(x, k, 0.5));
    const ys = Array.from({ length: 64 }, (_, i) => Math.sin(i / 5) + 0.05 * Math.sin(i * 2.7));
    const l = api.tikhonovLcurve(ys, k, { stdDev: 0.1 });
    assert.deepEqual(bits(l.value), bits(api.tikhonovLcurve(ys, k).value));
    const shape = [2, 2, 2];
    const kShape = [1, 1, 3];
    const v3 = api.convolve3d(x, shape, k, kShape, 0, { stdDev: 0.1 });
    assert.deepEqual(bits(v3.value), bits(api.convolve3d(x, shape, k, kShape, 0)));
    assert.equal(api.outputLen3d(shape, kShape, 0), v3.value.length);
    assert.ok(api.u3WorkLen(shape, kShape, 0) > 0 && api.uWorkLen(8, 3, 0) > 0);
    assert.equal(api.circularConvolve3d(x, shape, [1], [1, 1, 1]).length, 8);
  }
});

test("javascript_invalid_uncertainty: bad std_dev names std_dev", () => {
  for (const bad of [-1, NaN, Infinity, [0.1, 0.2], [0.1, -0.1, 0, 0, 0, 0, 0, 0]]) {
    assert.throws(() => m.f64.convolve(x, k, 0, { stdDev: bad }), (e) => e instanceof ConvError && e.input.includes("std_dev"));
    assert.throws(() => m.f64.wienerDeconvolve(x, k, 100, { stdDev: bad }), (e) => e instanceof ConvError && e.input.includes("std_dev"));
  }
  assert.throws(() => m.f64.convolve(x, k, 0, { stdDevK: [0.1, 0.1] }), (e) => e instanceof ConvError && e.input === "std_dev_k");
});

test("javascript_propagation_references: linear variance is exact; nonlinear is within tolerance", () => {
  // Linear: var(out[i]) = sum_j k[i-j]^2 sx^2 + x[i-j]^2 sk^2 (independent errors).
  const sx = 0.1;
  const sk = 0.02;
  const u = m.f64.convolve(x, k, 0, { stdDev: sx, stdDevK: sk });
  for (let i = 0; i < u.value.length; i++) {
    let v = 0;
    for (let j = 0; j < k.length; j++) {
      const xi = i - j;
      // Variance of a product of independent values: (a sb)^2 + (b sa)^2 + (sa sb)^2.
      if (xi >= 0 && xi < x.length) v += k[j] ** 2 * sx ** 2 + x[xi] ** 2 * sk ** 2 + sx ** 2 * sk ** 2;
    }
    assert.ok(Math.abs(u.stdDev[i] - Math.sqrt(v)) <= 1e-12 * Math.sqrt(v), `sample ${i}`);
  }
  // Nonlinear: fixed-seed Monte Carlo of the Wiener output against the first-derivative result.
  let seed = 12345;
  const rand = () => { seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0; return seed / 4294967296; };
  const gauss = () => Math.sqrt(-2 * Math.log(rand() + 1e-300)) * Math.cos(2 * Math.PI * rand());
  const y = [1, 2, 3, 4, 3, 2, 1, 0];
  const sy = 0.01;
  const ref = m.f64.wienerDeconvolve(y, k, 100, { stdDev: sy });
  const runs = 4000;
  const sum = new Array(y.length).fill(0);
  const sum2 = new Array(y.length).fill(0);
  for (let r = 0; r < runs; r++) {
    const o = m.f64.wienerDeconvolve(y.map((v) => v + sy * gauss()), k, 100);
    o.forEach((v, i) => { sum[i] += v; sum2[i] += v * v; });
  }
  ref.stdDev.forEach((s, i) => {
    const mean = sum[i] / runs;
    const sd = Math.sqrt(sum2[i] / runs - mean * mean);
    assert.ok(Math.abs(sd - s) <= 0.1 * s, `sample ${i}: monte carlo ${sd}, propagated ${s}`);
  });
  // Complex: amplitude/phase with covariance; a value indistinguishable from zero is rejected.
  const a = amplitudePhase(3, 4, 0.1, 0.1, 0.005);
  assert.ok(Math.abs(a.amplitude - 5) < 1e-12 && Number.isFinite(a.phaseStdDev));
  assert.ok(Math.abs(a.amplitudeStdDev ** 2 - (9 * 0.01 + 16 * 0.01 + 24 * 0.005) / 25) < 1e-12);
  assert.throws(() => amplitudePhase(0, 0, 0.1, 0.1), (e) => e instanceof ConvError);
  assert.throws(() => amplitudePhase(1e-15, 0, 0.1, 0.1), (e) => e instanceof ConvError);
});

test("exact convolution is exact beyond 2^53 products", () => {
  assert.deepEqual(m.f64.convolveExact([1, 2, 3], [4, -5]), [4n, 3n, 2n, -15n]);
  const big = 2 ** 52;
  assert.deepEqual(m.f64.convolveExact([big], [big]), [BigInt(big) * BigInt(big)]);
  assert.ok(m.f64.exactScratchLen(3, 2) >= 0);
});
