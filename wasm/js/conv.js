import { installNumberForms } from "./number-forms.js";

/** C status kinds and wrapper call errors. */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NULL_POINTER: 3,
  PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100,
});

/** A failed core or wrapper call, with the C argument name and reason. */
export class ConvError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}: ${input}: ${reason}`);
    this.name = "ConvError";
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/** @type {ReadonlyArray<readonly [string, string, string]>} */
const MEMBERS = [
  ["fftLen", "fft_len", "nx nk"],
  ["fftScratchLen", "fft_scratch_len", "nx nk"],
  ["oaBlockLen", "oa_block_len", "nx nk"],
  ["oaScratchLen", "oa_scratch_len", "nx nk"],
  ["streamScratchLen", "stream_scratch_len", "nk block"],
  ["wienerScratchLen", "wiener_scratch_len", "ny"],
  ["circularConvolve", "circular_convolve", "x k"],
  ["circularCorrelate", "circular_correlate", "x k"],
  ["circularConvolve2d", "circular_convolve_2d", "x rows k k_rows"],
  ["circularCorrelate2d", "circular_correlate_2d", "x rows k k_rows"],
  ["convolve", "convolve", "x k mode"],
  ["correlate", "correlate", "x k mode"],
  ["fftconvolve", "fftconvolve", "x k mode"],
  ["fftcorrelate", "fftcorrelate", "x k mode"],
  ["outputLen", "output_len", "nx nk mode"],
  ["methodCost", "method_cost", "method nx nk complex"],
  ["chooseMethod", "choose_method", "nx nk complex finite"],
  ["oaconvolve", "oaconvolve", "x k mode"],
  ["oacorrelate", "oacorrelate", "x k mode"],
  ["convolveAuto", "convolve_auto", "x k mode"],
  ["correlateAuto", "correlate_auto", "x k mode"],
  ["convolveBatch", "convolve_batch", "x lens k mode"],
  ["correlateBatch", "correlate_batch", "x lens k mode"],
  ["convolveAxis", "convolve_axis", "x rows cols axis k mode"],
  ["correlateAxis", "correlate_axis", "x rows cols axis k mode"],
  ["overlapSave", "overlap_save", "x k block"],
  ["directFir", "direct_fir", "x k"],
  ["wienerDeconvolve", "wiener_deconvolve", "y k snr"],
  ["wienerDeconvolveNsr", "wiener_deconvolve_nsr", "y k nsr"],
  ["tikhonovGcv", "tikhonov_gcv", "y k lambda"],
  ["richardsonLucy", "richardson_lucy", "y k iterations"],
  ["upfirdnLen", "upfirdn_len", "nx nh up down"],
  ["upfirdn", "upfirdn", "x h up down"],
  ["upfirdnU", "upfirdn_u", "x h sd up down"],
  ["resamplePolyLen", "resample_poly_len", "nx up down"],
  ["kaiserFilterLen", "kaiser_filter_len", "up down halfWidth"],
  ["kaiserLowpass", "kaiser_lowpass", "up down halfWidth beta"],
  ["resamplePoly", "resample_poly", "x h up down"],
  ["resamplePolyU", "resample_poly_u", "x h sd up down"],
  ["resamplePolyKaiser", "resample_poly_kaiser", "x up down halfWidth beta"],
  ["resampleFourier", "resample_fourier", "x m"],
  ["resampleFourierU", "resample_fourier_u", "x sd m"],
  ["savgolCoeffsWorkLen", "savgol_coeffs_work_len", "window degree"],
  ["savgolFilterWorkLen", "savgol_filter_work_len", "window degree"],
  ["savgolCoeffs", "savgol_coeffs", "window degree deriv delta"],
  ["savgolFilter", "savgol_filter", "x window degree deriv delta edge cval"],
  ["savgolFilterU", "savgol_filter_u", "x sd window degree deriv delta edge cval"],
  ["gaussianKernelLen", "gaussian_kernel_len", "sigma truncate"],
  ["gaussianKernel", "gaussian_kernel", "sigma order truncate"],
  ["gaussianFilter1d", "gaussian_filter_1d", "x sigma order truncate edge cval"],
  ["gaussianFilter1dU", "gaussian_filter_1d_u", "x sd sigma order truncate edge cval"],
  ["gaussianFilter2d", "gaussian_filter_2d", "x rows cols sigma0 sigma1 order0 order1 truncate edge cval"],
  ["gaussianFilter3d", "gaussian_filter_3d", "x d0 d1 d2 sigma0 sigma1 sigma2 order0 order1 order2 truncate edge cval"],
];

/** @param {string} reason @returns {never} */
function bad(reason) {
  throw new ConvError(STATUS.BAD_CALL, "bad_call", "call", reason);
}

/** @param {string} name @param {string} reason @returns {ConvError} */
const invalid = (name, reason) => new ConvError(STATUS.INVALID_INPUT, "invalid_input", name, reason);

/** @param {string} key @param {unknown} v @returns {ArrayLike<number>} */
function arrayArg(key, v) {
  if (typeof v !== "object" || v === null || !("length" in v)) bad(`expected array: ${key}`);
  const list = /** @type {ArrayLike<number>} */ (v);
  if (!Number.isInteger(list.length) || list.length < 0 || list.length > 16777216) bad(`bad array length: ${key}`);
  return list;
}

/** @param {string} key @param {unknown} v @returns {number} */
function numberArg(key, v) {
  if (typeof v !== "number") bad(`expected number: ${key}`);
  return v;
}

/**
 * A standard uncertainty: one number for all samples, or one per sample. Each value is finite and >= 0.
 * @param {string} name C argument name (std_dev or std_dev_k) @param {unknown} v @param {number} n
 * @returns {number[]}
 */
function stdList(name, v, n) {
  const list = typeof v === "number" ? [v] : Array.from(arrayArg(name, v));
  if (list.length !== 1 && list.length !== n) throw invalid(name, `length ${list.length}, expected 1 or ${n}`);
  for (const s of list) {
    if (typeof s !== "number" || !Number.isFinite(s) || s < 0) throw invalid(name, "must be finite and not negative");
  }
  return list;
}

/** @param {number[]} into @param {ArrayLike<number>} from */
function append(into, from) {
  for (let i = 0; i < from.length; i++) into.push(from[i]);
}

/** @param {number[]} r @returns {{ value: number[], stdDev: number[] }} */
function halves(r) {
  const n = r.length / 2;
  return { value: r.slice(0, n), stdDev: r.slice(n) };
}

/**
 * Add the uncertainty options, the 3-D, exact and L-curve members to the function table.
 * An options object `{ stdDev, stdDevK }` as the last argument selects the uncertainty variant and
 * the result `{ value, stdDev }`; sample errors are independent, uncertainties are standard
 * uncertainties in sample units.
 * @param {Record<string, unknown>} functions
 * @param {(name: string, args: ArrayLike<number>) => number[]} call
 */
/**
 * Baseline correction and peak functions (calls 74 to 90).
 * @param {Record<string, unknown>} functions
 * @param {(name: string, args: ArrayLike<number>) => number[]} call
 */
function extendPeaks(functions, call) {
  /** @param {string} key @param {unknown} v @returns {number[]} */
  const pair = (key, v) => {
    const list = Array.from(arrayArg(key, v));
    if (list.length !== 2) throw invalid(key, "must hold 2 numbers");
    return list;
  };
  /** @param {string} key @param {unknown} p @returns {{ position: number, width: number, prominence: number }} */
  const peakArg = (key, p) => {
    if (typeof p !== "object" || p === null) bad(`expected peak: ${key}`);
    const o = /** @type {{ position?: number, width?: number, prominence?: number }} */ (p);
    return { position: o.position ?? 0, width: o.width ?? 0, prominence: o.prominence ?? 0 };
  };
  /** @param {unknown[]} parts @returns {number[]} */
  const flat = (...parts) => {
    /** @type {number[]} */
    const args = [];
    for (const part of parts) {
      if (typeof part === "number") args.push(part);
      else append(args, /** @type {ArrayLike<number>} */ (part));
    }
    return args;
  };
  /** @param {number[]} r @param {number} n @returns {{ baseline: number[], corrected: number[] }} */
  const two = (r, n) => ({ baseline: r.slice(0, n), corrected: r.slice(n, 2 * n) });
  functions.baselineTwoRanges = (/** @type {unknown} */ x, /** @type {unknown} */ y, /** @type {unknown} */ left, /** @type {unknown} */ right) => {
    const xs = arrayArg("x", x);
    return two(call("baseline_two_ranges", flat(...pair("left", left), ...pair("right", right), xs.length, xs, arrayArg("y", y))), xs.length);
  };
  functions.baselinePolynomial = (/** @type {unknown} */ x, /** @type {unknown} */ y, /** @type {unknown} */ degree, /** @type {unknown} */ clips) => {
    const xs = arrayArg("x", x);
    return two(call("baseline_polynomial", flat(numberArg("degree", degree), numberArg("clips", clips), xs.length, xs, arrayArg("y", y))), xs.length);
  };
  functions.baselineAslsWorkLen = (/** @type {unknown} */ n) => call("baseline_asls_work_len", [numberArg("n", n)])[0];
  functions.baselineAsls = (/** @type {unknown} */ y, /** @type {unknown} */ lambda, /** @type {unknown} */ p, /** @type {unknown} */ maxIter, /** @type {unknown} */ tol) => {
    const ys = arrayArg("y", y);
    const r = call("baseline_asls", flat(numberArg("lambda", lambda), numberArg("p", p), numberArg("maxIter", maxIter), numberArg("tol", tol), ys));
    return { iterations: r[0], ...two(r.slice(1), ys.length) };
  };
  functions.baselineBlank = (/** @type {unknown} */ y, /** @type {unknown} */ blank, /** @type {unknown} */ scale) => {
    const ys = arrayArg("y", y);
    return two(call("baseline_blank", flat(numberArg("scale", scale), ys.length, ys, arrayArg("blank", blank))), ys.length);
  };
  functions.baselineBlankU = (/** @type {unknown} */ y, /** @type {unknown} */ blank, /** @type {unknown} */ scale, /** @type {unknown} */ sdY, /** @type {unknown} */ sdBlank) => {
    const ys = arrayArg("y", y);
    const bs = arrayArg("blank", blank);
    const sy = stdList("std_y", sdY, ys.length);
    const sb = stdList("std_blank", sdBlank, ys.length);
    const r = call("baseline_blank_u", flat(numberArg("scale", scale), ys.length, bs.length, sy.length, ys, bs, sy, sb));
    return { ...two(r, ys.length), stdDev: r.slice(2 * ys.length) };
  };
  functions.findPeaksWorkLen = (/** @type {unknown} */ n) => call("find_peaks_work_len", [numberArg("n", n)])[0];
  functions.findPeaks = (/** @type {unknown} */ x, /** @type {unknown} */ y, /** @type {unknown} */ limits) => {
    const xs = arrayArg("x", x);
    const l = /** @type {Record<string, number | undefined>} */ (limits ?? {});
    const lim = (/** @type {string} */ k) => l[k] ?? Number.NaN;
    const r = call("find_peaks", flat(lim("minHeight"), lim("minProminence"), lim("minDistance"), lim("minWidth"), l.widthFraction ?? 0.5, xs.length, xs, arrayArg("y", y)));
    const keys = ["index", "position", "height", "fitHeight", "prominence", "leftBase", "rightBase", "width", "leftX", "rightX"];
    return Array.from({ length: r[0] }, (_, i) => Object.fromEntries(keys.map((k, j) => [k, r[1 + 10 * i + j]])));
  };
  for (const [member, name] of [["peakArea", "peak_area"], ["peakAreaBaseline", "peak_area_baseline"]]) {
    functions[member] = (/** @type {unknown} */ x, /** @type {unknown} */ y, /** @type {unknown} */ lo, /** @type {unknown} */ hi) => {
      const xs = arrayArg("x", x);
      return call(name, flat(numberArg("lo", lo), numberArg("hi", hi), xs.length, xs, arrayArg("y", y)))[0];
    };
  }
  for (const [member, name] of [["peakAreaU", "peak_area_u"], ["peakAreaBaselineU", "peak_area_baseline_u"]]) {
    functions[member] = (/** @type {unknown} */ x, /** @type {unknown} */ y, /** @type {unknown} */ sd, /** @type {unknown} */ lo, /** @type {unknown} */ hi) => {
      const xs = arrayArg("x", x);
      const ys = arrayArg("y", y);
      const r = call(name, flat(numberArg("lo", lo), numberArg("hi", hi), xs.length, ys.length, xs, ys, stdList("std_y", sd, xs.length)));
      return { value: r[0], stdDev: r[1] };
    };
  }
  functions.peakResolution = (/** @type {unknown} */ a, /** @type {unknown} */ b) => {
    const [pa, pb] = [peakArg("a", a), peakArg("b", b)];
    return call("peak_resolution", [pa.position, pa.width, pb.position, pb.width])[0];
  };
  functions.peakResolutionU = (/** @type {unknown} */ a, /** @type {unknown} */ b, /** @type {unknown} */ stdPosition, /** @type {unknown} */ stdWidth) => {
    const [pa, pb] = [peakArg("a", a), peakArg("b", b)];
    const r = call("peak_resolution_u", flat(pa.position, pa.width, pb.position, pb.width, ...pair("std_position", stdPosition), ...pair("std_width", stdWidth)));
    return { value: r[0], stdDev: r[1] };
  };
  functions.noiseStd = (/** @type {unknown} */ y) => call("noise_std", flat(arrayArg("y", y)))[0];
  functions.peakSnr = (/** @type {unknown} */ peak, /** @type {unknown} */ noise) =>
    call("peak_snr", [peakArg("peak", peak).prominence, numberArg("noise", noise)])[0];
  functions.peakSnrU = (/** @type {unknown} */ peak, /** @type {unknown} */ noise, /** @type {unknown} */ stdProminence, /** @type {unknown} */ stdNoise) => {
    const r = call("peak_snr_u", [peakArg("peak", peak).prominence, numberArg("noise", noise), numberArg("stdProminence", stdProminence), numberArg("stdNoise", stdNoise)]);
    return { value: r[0], stdDev: r[1] };
  };
}

/** @param {Record<string, unknown>} functions @param {(name: string, args: ArrayLike<number>) => number[]} call */
function extend(functions, call) {
  /** @param {unknown} o @returns {{ stdDev?: unknown, stdDevK?: unknown } | null} */
  const opts = (o) => {
    if (o === undefined || o === null) return null;
    if (typeof o !== "object") bad("expected options object");
    const given = /** @type {{ stdDev?: unknown, stdDevK?: unknown }} */ (o);
    return given.stdDev === undefined && given.stdDevK === undefined ? null : given;
  };
  /** @param {{ stdDev?: unknown, stdDevK?: unknown }} o @param {number} n @param {number} nk */
  const sds = (o, n, nk) => [
    stdList("std_dev", o.stdDev === undefined ? 0 : o.stdDev, n),
    stdList("std_dev_k", o.stdDevK === undefined ? 0 : o.stdDevK, nk),
  ];
  /** @param {string} member @param {number} base @param {(...v: unknown[]) => unknown} uncertain */
  const optional = (member, base, uncertain) => {
    const plain = /** @type {(...v: unknown[]) => unknown} */ (functions[member]);
    /** @param {...unknown} values */
    functions[member] = (...values) => {
      if (values.length === base) return plain(...values);
      if (values.length !== base + 1) bad(`wrong argument count: ${member}`);
      return opts(values[base]) === null ? plain(...values.slice(0, base)) : uncertain(...values);
    };
  };
  for (const [member, name, circular] of [
    ["convolve", "convolve_u", false], ["correlate", "correlate_u", false],
    ["fftconvolve", "fftconvolve_u", false], ["fftcorrelate", "fftcorrelate_u", false],
    ["oaconvolve", "oaconvolve_u", false], ["oacorrelate", "oacorrelate_u", false],
    ["circularConvolve", "circular_convolve_u", true], ["circularCorrelate", "circular_correlate_u", true],
  ]) {
    const base = circular ? 2 : 3;
    optional(String(member), base, (...v) => {
      const x = arrayArg("x", v[0]);
      const k = arrayArg("k", v[1]);
      const [sd, sdk] = sds(/** @type {{ stdDev?: unknown }} */ (v[base]), x.length, k.length);
      /** @type {number[]} */
      const args = circular ? [] : [numberArg("mode", v[2])];
      args.push(x.length, k.length, sd.length, sdk.length);
      for (const part of [x, k, sd, sdk]) append(args, part);
      return halves(call(String(name), args));
    });
  }
  optional("wienerDeconvolve", 3, (y, k, snr, o) => {
    const ys = arrayArg("y", y);
    const ks = arrayArg("k", k);
    const [sd] = sds(/** @type {{ stdDev?: unknown }} */ (o), ys.length, 1);
    /** @type {number[]} */
    const args = [numberArg("snr", snr), ys.length, ks.length, sd.length];
    for (const part of [ys, ks, sd]) append(args, part);
    return halves(call("wiener_deconvolve_u", args));
  });
  optional("wienerDeconvolveNsr", 3, (y, k, nsr, o) => {
    const ys = arrayArg("y", y);
    const ks = arrayArg("k", k);
    const ns = arrayArg("nsr", nsr);
    const [sd] = sds(/** @type {{ stdDev?: unknown }} */ (o), ys.length, 1);
    /** @type {number[]} */
    const args = [ys.length, ks.length, ns.length, sd.length];
    for (const part of [ys, ks, ns, sd]) append(args, part);
    return halves(call("wiener_deconvolve_nsr_u", args));
  });
  optional("tikhonovGcv", 3, (y, k, lambda, o) => {
    const ys = arrayArg("y", y);
    const ks = arrayArg("k", k);
    const [sd] = sds(/** @type {{ stdDev?: unknown }} */ (o), ys.length, 1);
    /** @type {number[]} */
    const args = [numberArg("lambda", lambda), ys.length, ks.length, sd.length];
    for (const part of [ys, ks, sd]) append(args, part);
    const [value, stdDev] = call("tikhonov_gcv_u", args);
    return { value, stdDev };
  });
  /** Choose lambda by the L-curve; returns `{ lambda, value }` and `stdDev` when options are given. */
  functions.tikhonovLcurve = (/** @type {unknown} */ y, /** @type {unknown} */ k, /** @type {unknown} */ o) => {
    const ys = arrayArg("y", y);
    const ks = arrayArg("k", k);
    const given = opts(o);
    /** @type {number[]} */
    const args = [ys.length, ks.length];
    if (given === null) {
      for (const part of [ys, ks]) append(args, part);
      const [lambda, ...value] = call("tikhonov_lcurve", args);
      return { lambda, value };
    }
    const [sd] = sds(given, ys.length, 1);
    args.push(sd.length);
    for (const part of [ys, ks, sd]) append(args, part);
    const [lambda, ...rest] = call("tikhonov_lcurve_u", args);
    return { lambda, ...halves(rest) };
  };
  /** @param {string} key @param {unknown} v @returns {number[]} */
  const shape3 = (key, v) => {
    const s = Array.from(arrayArg(key, v));
    if (s.length !== 3) bad(`expected three dimensions: ${key}`);
    return s;
  };
  functions.convolve3d = (/** @type {unknown[]} */ ...v) => {
    if (v.length < 5 || v.length > 6) bad("wrong argument count: convolve3d");
    const [x, shape, k, kShape, mode] = [arrayArg("x", v[0]), shape3("shape", v[1]), arrayArg("k", v[2]), shape3("k_shape", v[3]), numberArg("mode", v[4])];
    const given = opts(v[5]);
    /** @type {number[]} */
    const args = [mode, ...shape, ...kShape];
    if (given === null) {
      for (const part of [x, k]) append(args, part);
      return call("convolve_3d", args);
    }
    const [sd, sdk] = sds(given, x.length, k.length);
    args.push(sd.length, sdk.length);
    for (const part of [x, k, sd, sdk]) append(args, part);
    return halves(call("convolve_3d_u", args));
  };
  functions.circularConvolve3d = (/** @type {unknown} */ x, /** @type {unknown} */ shape, /** @type {unknown} */ k, /** @type {unknown} */ kShape) => {
    /** @type {number[]} */
    const args = [...shape3("shape", shape), ...shape3("k_shape", kShape)];
    for (const part of [arrayArg("x", x), arrayArg("k", k)]) append(args, part);
    return call("circular_convolve_3d", args);
  };
  functions.outputLen3d = (/** @type {unknown} */ shape, /** @type {unknown} */ kShape, /** @type {unknown} */ mode) =>
    call("output_len_3d", [...shape3("shape", shape), ...shape3("k_shape", kShape), numberArg("mode", mode)])[0];
  functions.u3WorkLen = (/** @type {unknown} */ shape, /** @type {unknown} */ kShape, /** @type {unknown} */ mode) =>
    call("u3_work_len", [...shape3("shape", shape), ...shape3("k_shape", kShape), numberArg("mode", mode)])[0];
  functions.uWorkLen = (/** @type {unknown} */ nx, /** @type {unknown} */ nk, /** @type {unknown} */ mode) =>
    call("u_work_len", [numberArg("nx", nx), numberArg("nk", nk), numberArg("mode", mode)])[0];
  functions.exactScratchLen = (/** @type {unknown} */ nx, /** @type {unknown} */ nk) =>
    call("exact_scratch_len", [numberArg("nx", nx), numberArg("nk", nk)])[0];
  /** Exact integer convolution; integers up to 2^53 in magnitude (numbers or bigint); returns bigint values. */
  functions.convolveExact = (/** @type {unknown} */ x, /** @type {unknown} */ k) => {
    const xs = arrayArg("x", x);
    const ks = arrayArg("k", k);
    /** @type {number[]} */
    const args = [xs.length];
    for (const part of [xs, ks]) {
      for (let i = 0; i < part.length; i++) {
        const v = /** @type {unknown} */ (part[i]);
        if (typeof v !== "number" && typeof v !== "bigint") bad("expected integer: x");
        args.push(Number(v));
      }
    }
    const limbs = call("convolve_exact", args);
    /** @type {bigint[]} */
    const out = [];
    for (let i = 0; i < limbs.length; i += 4) {
      let v = 0n;
      for (let j = 3; j >= 0; j--) v = (v << 32n) | BigInt(limbs[i + j]);
      out.push(BigInt.asIntN(128, v));
    }
    return out;
  };
}

/**
 * Amplitude and phase with their standard uncertainties from a complex value and its component
 * uncertainties (first-derivative propagation). `cov` is the covariance of re and im (default 0).
 * An amplitude indistinguishable from zero (amplitude <= 1e-12 * max(sdRe, sdIm), or both zero) has no
 * defined phase: the function throws ConvError (input `value`).
 * @param {number} re @param {number} im @param {number} sdRe @param {number} sdIm @param {number} [cov]
 * @returns {{ amplitude: number, phase: number, amplitudeStdDev: number, phaseStdDev: number }}
 */
export function amplitudePhase(re, im, sdRe, sdIm, cov = 0) {
  for (const v of [re, im, sdRe, sdIm, cov]) if (!Number.isFinite(v)) throw invalid("std_dev", "not finite");
  if (sdRe < 0 || sdIm < 0) throw invalid("std_dev", "must be finite and not negative");
  if (Math.abs(cov) > sdRe * sdIm * (1 + 1e-12)) throw invalid("cov", "exceeds sd_re * sd_im");
  const amplitude = Math.hypot(re, im);
  if (amplitude <= 1e-12 * Math.max(sdRe, sdIm, Number.MIN_VALUE)) {
    throw invalid("value", "amplitude indistinguishable from zero: the phase is undefined");
  }
  const a2 = amplitude * amplitude;
  const amplitudeVar = (re * re * sdRe * sdRe + im * im * sdIm * sdIm + 2 * re * im * cov) / a2;
  const phaseVar = (im * im * sdRe * sdRe + re * re * sdIm * sdIm - 2 * re * im * cov) / (a2 * a2);
  return {
    amplitude, phase: Math.atan2(im, re),
    amplitudeStdDev: Math.sqrt(Math.max(amplitudeVar, 0)), phaseStdDev: Math.sqrt(Math.max(phaseVar, 0)),
  };
}

/** File name of the module that wasm/build-npm.sh packages next to this file. */
const PACKAGED_WASM = "conv.wasm";

/**
 * Read the packaged module: node:fs/promises for a file: URL (Node), fetch otherwise (browser).
 * @returns {Promise<ArrayBuffer | Uint8Array>}
 */
async function packagedBytes() {
  const url = new URL(PACKAGED_WASM, import.meta.url);
  if (url.protocol === "file:") {
    // Specifiers in variables: the wrapper type-checks without the Node type declarations.
    const fsName = "node:fs/promises";
    const urlName = "node:url";
    /** @type {{ readFile(path: string): Promise<Uint8Array> }} */
    const fs = await import(fsName);
    /** @type {{ fileURLToPath(url: URL): string }} */
    const nodeUrl = await import(urlName);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) bad(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate caller-supplied bytes or a compiled module, without imports.
 * With no argument, read the conv.wasm file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<import('./conv.d.ts').ConvModule>}
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const bytes = ArrayBuffer.isView(source)
    ? new Uint8Array(source.buffer, source.byteOffset, source.byteLength) : source;
  const module = bytes instanceof WebAssembly.Module ? bytes : await WebAssembly.compile(bytes);
  const instance = await WebAssembly.instantiate(module);
  const exports = instance.exports;
  const memory = /** @type {WebAssembly.Memory} */ (exports.memory);
  /** @param {string} name @param {number[]} args @returns {number} */
  const invoke = (name, ...args) => {
    const fn = /** @type {(...values: number[]) => number} */ (exports[`rm_conv_wasm_${name}`]);
    return fn(...args);
  };
  /** @param {number} ptr @returns {string} */
  const text = (ptr) => {
    const bytes = new Uint8Array(memory.buffer);
    let end = ptr;
    while (end < bytes.length && bytes[end] !== 0) end++;
    return new TextDecoder().decode(bytes.subarray(ptr, end));
  };
  const count = invoke("function_count");
  const functionNames = Object.freeze(Array.from({ length: count }, (_, i) => text(invoke("function_name", i))));
  const version = text(invoke("version"));
  /** @param {string} entry @returns {Record<string, unknown>} */
  const precision = (entry) => {
    /** @param {string} name @param {ArrayLike<number>} args @returns {number[]} */
    const call = (name, args) => {
      const index = functionNames.indexOf(name);
      if (index < 0) bad(`unknown function: ${name}`);
      if (!Number.isInteger(args.length) || args.length < 0 || args.length > 16777216) bad("bad argument count");
      // Copy inputs before an export can detach a caller's view of this memory.
      const values = Array.from(args);
      const ptr = invoke("args", values.length);
      if (ptr === 0 && values.length !== 0) bad("argument buffer unavailable");
      new Float64Array(memory.buffer, ptr, values.length).set(values);
      const status = invoke(entry, index);
      if (status !== STATUS.OK) {
        const code = text(invoke("status_name", status));
        const detail = invoke("error_ptr");
        const input = text(detail + 48);
        const reason = text(detail + 80);
        throw new ConvError(status, code, input, reason);
      }
      const length = invoke("result_len");
      const result = invoke("result_ptr");
      return Array.from(new Float64Array(memory.buffer, result, length));
    };
    /** @type {Record<string, unknown>} */
    const functions = { call };
    for (const [member, name, names] of MEMBERS) {
      const keys = names.split(" ");
      /** @param {...(number | ArrayLike<number>)} values */
      functions[member] = (...values) => {
        if (values.length !== keys.length) bad(`wrong argument count: ${member}`);
        /** @type {number[]} */
        const scalars = [];
        /** @type {ArrayLike<number>[]} */
        const slices = [];
        for (const [i, key] of keys.entries()) {
          const value = values[i];
          if (["x", "y", "k", "lens", "nsr", "h", "sd"].includes(key)) {
            if (typeof value !== "object" || value === null || !("length" in value)) bad(`expected array: ${key}`);
            if (!Number.isInteger(value.length) || value.length < 0 || value.length > 16777216) bad(`bad array length: ${key}`);
            slices.push(value);
          } else {
            if (typeof value !== "number") bad(`expected number: ${key}`);
            scalars.push(value);
          }
        }
        const args = [...scalars, ...slices.slice(0, -1).map(s => s.length)];
        if (args.length + slices.reduce((n, s) => n + s.length, 0) > 16777216) bad("bad argument count");
        for (const slice of slices) for (let i = 0; i < slice.length; i++) args.push(slice[i]);
        const result = call(name, args);
        if (name.endsWith("_u") && name !== "tikhonov_gcv_u") return halves(result);
        const designs = ["kaiser_lowpass", "savgol_coeffs", "gaussian_kernel"];
        return (slices.length === 0 && !designs.includes(name)) || name === "tikhonov_gcv" ? result[0] : result;
      };
    }
    extend(functions, call);
    extendPeaks(functions, call);
    return functions;
  };
  const f64 = precision("call");
  const f32 = precision("call_f32");
  installNumberForms(f64, f32, bad);
  installNumberForms(f32, f32, bad);
  return { version, exports, functionNames,
    f64: /** @type {import('./conv.d.ts').Functions} */ (/** @type {unknown} */ (Object.freeze(f64))),
    f32: /** @type {import('./conv.d.ts').Functions} */ (/** @type {unknown} */ (Object.freeze(f32))),
  };
}
