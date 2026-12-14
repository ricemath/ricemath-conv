// Run worksheet formulas from standard input and print each cell result.
// Usage: node --experimental-strip-types excel/examples/formulas.ts <module.wasm> < formulas.txt
// Each output line is the cell value, or the error code, a tab and the hover message.
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/conv.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

type Cell = number | string;
type Callable = (...args: Cell[] | Cell[][][]) => number | number[][];

/** Print one number with 12 significant digits, the same rule as printf %.12g. */
function digits(value: number): string {
  if (!Number.isFinite(value)) return String(value);
  const text = value.toPrecision(12);
  const marker = /e/i.exec(text);
  const trim = (body: string): string => body.replace(/(\.\d*?)0+$/u, "$1").replace(/\.$/u, "");
  if (!marker) return trim(text);
  return `${trim(text.slice(0, marker.index))}${text.slice(marker.index)}`;
}

/** Turn the argument text of a formula into values; {1,2;3,4} is a 2 by 2 range. */
function parse(text: string): unknown[] {
  const json = text.replace(/\{([^}]*)\}/gu, (_all, body: string) => {
    const rows = body.split(";").map((row) => `[${row}]`);
    return `[${rows.join(",")}]`;
  });
  return JSON.parse(`[${json}]`) as unknown[];
}

function run(formula: string): string {
  const found = /^=CONV\.([A-Z0-9_]+)\((.*)\)$/u.exec(formula);
  const name = found?.[1];
  const args = found?.[2];
  if (name === undefined || args === undefined) throw new Error(`not a CONV formula: ${formula}`);
  const table = functions as unknown as Record<string, Callable>;
  const target = table[name.toLowerCase()];
  if (target === undefined) throw new Error(`unknown function: ${name}`);
  try {
    const value = (target as (...rest: unknown[]) => number | number[][])(...parse(args));
    const flat = typeof value === "number" ? [value] : value.flat();
    return flat.map((item) => digits(item)).join(", ");
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    const parts = /^(#[A-Z/]+!): (.*)$/u.exec(error.message);
    const code = parts?.[1];
    const message = parts?.[2];
    if (code === undefined || message === undefined) throw error;
    return `${code}\t${message}`;
  }
}

const wasm = process.argv[2];
if (wasm === undefined) throw new Error("usage: formulas.ts <module.wasm> < formulas.txt");
setEngine(await load(readFileSync(wasm)));
for (const line of readFileSync(0, "utf8").split("\n")) {
  if (line.trim() !== "") process.stdout.write(`${run(line.trim())}\n`);
}
