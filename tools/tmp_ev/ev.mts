import { readFileSync } from "node:fs";
import { load } from "/home/kevin/.cache/skybuild-keeper-runs/run-159240-cbcaaa1bc0b5437bb99bf5d3d36ef4bd/demand-feff112bb70e4a4aa1293dececfa36b5-20261224-200736/work/wasm/js/conv.js";
import { setEngine } from "../../excel/src/engine.ts";
import { replayFormula } from "../../excel/tests/page-formulas.ts";
setEngine(await load(readFileSync(process.env.RICEMATH_CONV_WASM!)));
const F = JSON.parse(readFileSync("/tmp/formulas.json", "utf8"));
const out: Record<string,string> = {};
for (const [k, f] of Object.entries(F)) out[k] = replayFormula(f as string);
console.log(JSON.stringify(out));
