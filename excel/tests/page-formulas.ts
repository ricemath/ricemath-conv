import assert from "node:assert/strict";
import * as functions from "../src/functions.ts";

/** Replay numeric worksheet literals through the same functions Excel registers. */
export function replayFormula(formula: string): string {
  const match = /^=CONV\.([A-Z_0-9]+)\((.*)\)$/u.exec(formula.trim());
  assert.ok(match, `Unsupported formula: ${formula}`);
  const name = match[1]?.toLowerCase();
  assert.ok(name !== undefined && Object.hasOwn(functions, name), formula);
  const args = (match[2]?.match(/\{[^}]*\}|"[^"]*"|[^,]+/gu) ?? []).map((value) => {
    if (value.startsWith("{")) {
      return value
        .slice(1, -1)
        .split(";")
        .map((row) => row.split(",").map(Number));
    }
    if (value.startsWith('"')) return value.slice(1, -1);
    const number = Number(value);
    assert.ok(Number.isFinite(number), `Expected numeric literal: ${value}`);
    return number;
  });
  const fn = functions[name as keyof typeof functions] as (
    ...args: (number | number[][] | string)[]
  ) => number | number[][];
  try {
    const result = fn(...args);
    const values = typeof result === "number" ? [result] : result.flat();
    return values.map((value) => String(Number(value.toPrecision(12)))).join(", ");
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    const found = /^(#[A-Z/]+!): (.*)$/u.exec(error.message);
    if (!found) throw error;
    return `${found[1] ?? ""}\t${found[2] ?? ""}`;
  }
}
