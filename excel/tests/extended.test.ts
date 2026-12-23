import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/conv.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { EXTENDED_RAW } from "./lib/extended.ts";
import { bits, fields } from "./lib/fixtures.ts";

const wasm = process.env.RICEMATH_CONV_WASM;
assert.ok(wasm, "RICEMATH_CONV_WASM must name the wasm module");
const results = process.env.RICEMATH_CONV_RESULTS;
assert.ok(results, "RICEMATH_CONV_RESULTS must name the native fixture results");
const module = await load(await readFile(wasm));
setEngine(module);
const docs = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
const bindings: Record<string, unknown> = functions;
const js = module.f64;
interface Pair {
  value: number[];
  stdDev: number[];
}
const col = (v: number[]): number[][] => v.map((n) => [n]);
const same = (a: unknown, b: unknown, at: string): void => {
  const left = [a].flat(2).map((v) => bits(Number(v)));
  const right = [b].flat(2).map((v) => bits(Number(v)));
  assert.deepEqual(left, right, at);
};
const x = [1, -2, 3.5, 0.25, 4, -1, 2, 0.5];
const k = [0.5, 1, -0.25];
const nsr = x.map((_, i) => 0.01 * (i + 1));
const sdx = x.map((_, i) => 0.1 * (i + 1));
const sdk = [0.01, 0.02, 0.03];
const interleave = (r: Pair): number[] => r.value.flatMap((v, i) => [v, r.stdDev[i] ?? NaN]);

await test("Given each header function, the Excel package has a documented function or an account", async () => {
  const rows = await fields(results);
  const native = new Set(rows.filter((r) => r[0] === "R").map((r) => r[2]));
  const names: readonly string[] = module.functionNames;
  for (const name of EXTENDED_RAW) {
    assert.ok(names.includes(name), `not a wasm function: ${name}`);
    assert.equal(native.has(name), false, `native fixture line exists: ${name}`);
    assert.equal(typeof bindings[name], "function", `missing custom function: ${name}`);
    assert.equal(docs.split(`@customfunction ${name.toUpperCase()}\n`).length, 2, name);
  }
  for (const name of names.filter((n) => !native.has(n))) {
    assert.ok(
      EXTENDED_RAW.has(name),
      `wasm function without native line or Excel account: ${name}`,
    );
  }
});

await test("Given std_dev values, uncertainty functions agree with the JavaScript package and keep value bits", () => {
  const linear = [
    ["convolve", functions.convolve_u, functions.convolve],
    ["correlate", functions.correlate_u, functions.correlate],
    ["fftconvolve", functions.fftconvolve_u, functions.fftconvolve],
    ["fftcorrelate", functions.fftcorrelate_u, functions.fftcorrelate],
    ["oaconvolve", functions.oaconvolve_u, functions.oaconvolve],
    ["oacorrelate", functions.oacorrelate_u, functions.oacorrelate],
  ] as const;
  for (const [name, u, plain] of linear) {
    for (const mode of [0, 1, 2]) {
      const got = u(col(x), col(k), mode, col(sdx), col(sdk));
      const want = js[name](x, k, mode, { stdDev: sdx, stdDevK: sdk });
      same(got, interleave(want), `${name} ${String(mode)}`);
      same(
        got.map((r) => r[0]),
        plain(col(x), col(k), mode),
        `${name} value bits ${String(mode)}`,
      );
      const zero = u(col(x), col(k), mode, [[0]], [[0]]);
      assert.ok(
        zero.every((r) => r[1] === 0),
        `${name} zero uncertainty`,
      );
    }
  }
  const circular = [
    ["circularConvolve", functions.circular_convolve_u, functions.circular_convolve],
    ["circularCorrelate", functions.circular_correlate_u, functions.circular_correlate],
  ] as const;
  for (const [name, u, plain] of circular) {
    const got = u(col(x), col(k), col(sdx), col(sdk));
    const want = js[name](x, k, { stdDev: sdx, stdDevK: sdk });
    same(got, interleave(want), name);
    same(
      got.map((r) => r[0]),
      plain(col(x), col(k)),
      `${name} value bits`,
    );
  }
  const wn = functions.wiener_deconvolve_u(col(x), col(k), 10, col(sdx));
  same(wn, interleave(js.wienerDeconvolve(x, k, 10, { stdDev: sdx })), "wiener");
  same(
    wn.map((r) => r[0]),
    functions.wiener_deconvolve(col(x), col(k), 10),
    "wiener bits",
  );
  const nn = functions.wiener_deconvolve_nsr_u(col(x), col(k), col(nsr), col(sdx));
  same(
    nn.map((r) => r[0]),
    functions.wiener_deconvolve_nsr(col(x), col(k), col(nsr)),
    "nsr bits",
  );
  const g = functions.tikhonov_gcv_u(col(x), col(k), 0.1, col(sdx));
  const gs = js.tikhonovGcv(x, k, 0.1, { stdDev: sdx });
  same(g, [gs.value, gs.stdDev], "gcv");
  same(g[0]?.[0], functions.tikhonov_gcv(col(x), col(k), 0.1), "gcv bits");
  const ys = Array.from({ length: 64 }, (_, i) => Math.sin(i / 5) + 0.05 * Math.sin(i * 2.7));
  const l = functions.tikhonov_lcurve(col(ys), col(k));
  const ls = js.tikhonovLcurve(ys, k);
  same(l, [ls.lambda, ...ls.value], "lcurve");
  const lu = functions.tikhonov_lcurve_u(col(ys), col(k), [[0.1]]);
  same(
    lu.slice(1).map((r) => r[0]),
    l.slice(1),
    "lcurve u value bits",
  );
  assert.equal(lu[0]?.[1], 0);
});

await test("Given 3-D, exact and helper functions, results agree with the JavaScript package", () => {
  const shape = [[2, 2, 2]];
  const kshape = [[1, 2, 1]];
  const kk = [1, -1];
  for (const mode of [0, 1, 2]) {
    const got = functions.convolve_3d(col(x), shape, col(kk), kshape, mode);
    same(got, js.convolve3d(x, [2, 2, 2], kk, [1, 2, 1], mode), `3d ${String(mode)}`);
    const u = functions.convolve_3d_u(col(x), shape, col(kk), kshape, mode, [[0.1]], [[0.2]]);
    same(
      u.map((r) => r[0]),
      got,
      "3d u value bits",
    );
    const want = js.convolve3d(x, [2, 2, 2], kk, [1, 2, 1], mode, { stdDev: 0.1, stdDevK: 0.2 });
    same(u, interleave(want), "3d u");
    assert.equal(
      functions.output_len_3d(shape, kshape, mode),
      js.outputLen3d([2, 2, 2], [1, 2, 1], mode),
    );
    assert.equal(
      functions.u3_work_len(shape, kshape, mode),
      js.u3WorkLen([2, 2, 2], [1, 2, 1], mode),
    );
    assert.equal(functions.u_work_len(8, 3, mode), js.uWorkLen(8, 3, mode));
  }
  same(
    functions.circular_convolve_3d(col(x), shape, col(kk), kshape),
    js.circularConvolve3d(x, [2, 2, 2], kk, [1, 2, 1]),
    "circular 3d",
  );
  assert.equal(functions.exact_scratch_len(8, 3), js.exactScratchLen(8, 3));
  const exact = functions.convolve_exact(col([3, -7]), col([5, 2]));
  assert.deepEqual(exact, [[15], [-29], [-14]]);
  const big = col([9007199254740991, 2]);
  assert.throws(() => functions.convolve_exact(big, big), /#NUM!/);
});

await test("Given a negative, non-finite or wrongly sized std_dev, the error names std_dev", () => {
  const bad: number[][][] = [[[-1]], [[NaN]], [[Infinity]], [[0.1], [0.2]]];
  for (const sd of bad) {
    assert.throws(() => functions.convolve_u(col(x), col(k), 0, sd, [[0]]), /#NUM!.*std_dev/);
    assert.throws(() => functions.convolve_u(col(x), col(k), 0, [[0]], [[1], [2]]), /std_dev_k/);
    assert.throws(() => functions.circular_convolve_u(col(x), col(k), sd, [[0]]), /std_dev/);
    assert.throws(() => functions.wiener_deconvolve_u(col(x), col(k), 10, sd), /std_dev/);
    assert.throws(() => functions.wiener_deconvolve_nsr_u(col(x), col(k), col(nsr), sd), /std_dev/);
    assert.throws(() => functions.tikhonov_gcv_u(col(x), col(k), 0.1, sd), /std_dev/);
    assert.throws(() => functions.tikhonov_lcurve_u(col(x), col(k), sd), /std_dev/);
    const three = [[2, 2, 2]];
    assert.throws(
      () => functions.convolve_3d_u(col(x), three, col([1, 1]), [[1, 2, 1]], 0, sd, [[0]]),
      /std_dev/,
    );
  }
});

await test("Given linear propagation, the variance equals the direct sum", () => {
  const r = functions.convolve_u(col(x), col(k), 0, col(sdx), [[0]]);
  r.forEach((row, n) => {
    let variance = 0;
    x.forEach((_, i) => {
      const j = n - i;
      if (j >= 0 && j < k.length) variance += ((k[j] ?? 0) * (sdx[i] ?? 0)) ** 2;
    });
    assert.ok(
      Math.abs((row[1] ?? NaN) ** 2 - variance) <= 1e-12 * (variance + 1),
      `n ${String(n)}`,
    );
  });
});
