// Replays the R lines of the native example fixture_results through the WebAssembly module
// and compares status, bits (NaN by bits) and the detail field.
// Usage: node replay.mjs <module.wasm> <fixture_results.tsv>   (standard library only)
import { readFileSync } from "node:fs";
import { load, ConvError } from "../js/conv.js";

const [wasmPath, tsvPath] = process.argv.slice(2);
if (!wasmPath || !tsvPath) {
  console.error("usage: node replay.mjs <module.wasm> <fixture_results.tsv>");
  process.exit(2);
}

const view = new DataView(new ArrayBuffer(8));
/** @param {string} h 16 hex digits */
const fromHex = (h) => {
  view.setBigUint64(0, BigInt(`0x${h}`));
  return view.getFloat64(0);
};
/** @param {number} v */
const toHex = (v) => {
  view.setFloat64(0, v);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
};
/** @param {string} t */
const list = (t) => (t === "-" ? [] : t.split(","));

const bytes = readFileSync(wasmPath);
const module = await WebAssembly.compile(bytes);
const imports = WebAssembly.Module.imports(module);
if (imports.length !== 0) {
  console.error(`wasm replay: the module has imports: ${JSON.stringify(imports)}`);
  process.exit(1);
}
const m = await load(module);

const diffs = [];
const seen = new Set();
let rows = 0;
let end = -1;
for (const line of readFileSync(tsvPath, "utf8").split("\n")) {
  if (line === "") continue;
  if (line.startsWith("END\t") || line.startsWith("END ")) {
    end = Number(line.slice(4));
    continue;
  }
  const f = line.split("\t");
  if (f[0] !== "R" || f.length !== 8) {
    diffs.push(`bad line: ${line.slice(0, 80)}`);
    continue;
  }
  const [, type, name, kase, args, results, status, detail] = f;
  rows++;
  seen.add(name);
  const api = type === "f32" ? m.f32 : m.f64;
  const at = `${type} ${name} ${kase}`;
  let gotStatus = 0;
  let gotDetail = "-";
  /** @type {number[]} */
  let got = [];
  try {
    got = api.call(name, list(args).map(fromHex));
  } catch (e) {
    if (!(e instanceof ConvError)) throw e;
    gotStatus = e.status;
    gotDetail = e.input === "" ? "-" : e.input;
  }
  // Native fixtures use 64-bit usize; WebAssembly uses 32-bit usize. Verify the
  // narrower boundary explicitly rather than comparing it to a native success.
  const lengthCall = name.endsWith("_len") || name === "method_cost" || name === "choose_method";
  const exceedsWasmInput = list(args).map(fromHex).some((value) => value > 0xffffffff);
  if (status === "0" && lengthCall && exceedsWasmInput) {
    if (gotStatus !== 100 || gotDetail !== "call") diffs.push(`${at}: expected bad_call for a size above u32`);
    continue;
  }
  if (status === "0" && name === "method_cost" && list(results).map(fromHex).some((value) => value > 0xffffffff)) {
    if (gotStatus !== 0 || got.length !== 1 || got[0] !== 0xffffffff) diffs.push(`${at}: expected saturated u32 method cost`);
    continue;
  }
  if (gotStatus !== Number(status)) diffs.push(`${at}: status ${gotStatus}, native ${status}`);
  else if (gotDetail !== detail) diffs.push(`${at}: field ${gotDetail}, native ${detail}`);
  else {
    const want = list(results);
    const have = got.map(toHex);
    if (want.length !== have.length || want.some((h, i) => h !== have[i])) {
      diffs.push(`${at}: bits differ (${have.length} values, native ${want.length})`);
    }
  }
}
if (end !== rows) diffs.push(`count ${rows} lines, END says ${end}`);
// Calls 31 and above (uncertainty, 3-D, exact, L-curve) have no native fixture line; extended.mjs covers them.
for (const name of m.functionNames.slice(0, 31)) {
  if (!seen.has(name)) diffs.push(`function ${name} has no line`);
}

// Three named members against the raw call.
/** @param {number[]} a @param {number[]} b */
const same = (a, b) => a.length === b.length && a.every((v, i) => Object.is(v, b[i]));
if (m.f64.fftLen(8, 3) !== m.f64.call("fft_len", [8, 3])[0]) diffs.push("member fftLen differs from call");
const x = [1, 2, 3, 4];
const k = [0.5, 0.25];
if (!same(m.f64.convolve(x, k, 0), m.f64.call("convolve", [0, 4, ...x, ...k]))) diffs.push("member convolve differs from call");
if (!Object.is(m.f32.tikhonovGcv(x, k, 0.5), m.f32.call("tikhonov_gcv", [0.5, 4, ...x, ...k])[0])) {
  diffs.push("member tikhonovGcv differs from call");
}

if (diffs.length > 0) {
  console.error(`wasm replay: ${diffs.length} differences`);
  for (const d of diffs.slice(0, 20)) console.error(d);
  process.exit(1);
}
console.log(`wasm replay: ${rows} fixture rows with equal bits`);
