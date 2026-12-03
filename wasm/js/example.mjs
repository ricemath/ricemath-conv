// Example of docs/wasm.md. Usage: node example.mjs <module.wasm>
import { readFileSync } from "node:fs";
import { load, ConvError } from "./conv.js";

const m = await load(readFileSync(process.argv[2]));
const show = (name, value) => console.log(`${name}: ${JSON.stringify(value)}`);

show("version", m.version);
show("f64.fftLen(3, 2)", m.f64.fftLen(3, 2));
show("f32.convolve([1, 2, 3], [1, 2], full)", m.f32.convolve([1, 2, 3], [1, 2], 0));
show("f64.correlate([1, 2, 3], [0, 1], same)", m.f64.correlate([1, 2, 3], [0, 1], 1));
show("f64.circularConvolve([1, 2, 3, 4], [1, 1])", m.f64.circularConvolve([1, 2, 3, 4], [1, 1]));
show("f64.outputLen(5, 3, valid)", m.f64.outputLen(5, 3, 2));
try {
  m.f64.fftLen(0, 2);
} catch (error) {
  if (!(error instanceof ConvError)) throw error;
  console.log(`error: ${error.status} ${error.code} ${error.input} ${error.reason}`);
}
