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
];

/** @param {string} reason @returns {never} */
function bad(reason) {
  throw new ConvError(STATUS.BAD_CALL, "bad_call", "call", reason);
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
  /** @param {string} entry @returns {import('./conv.d.ts').Functions} */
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
          if (["x", "y", "k", "lens", "nsr"].includes(key)) {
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
        return slices.length === 0 || name === "tikhonov_gcv" ? result[0] : result;
      };
    }
    return /** @type {import('./conv.d.ts').Functions} */ (/** @type {unknown} */ (Object.freeze(functions)));
  };
  return { version, exports, functionNames, f64: precision("call"), f32: precision("call_f32") };
}
