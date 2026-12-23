import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/conv.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, oversized as check, fields, fixtureKeys, inputs, numbers } from "./lib/fixtures.ts";
import { PENDING_EXCEL } from "./lib/pending.ts";
const pending = new Set<string>(PENDING_EXCEL);
const path = process.env.RICEMATH_CONV_RESULTS;
assert.ok(path, "RICEMATH_CONV_RESULTS must name the native fixture results");
const wasm = process.env.RICEMATH_CONV_WASM;
assert.ok(wasm, "RICEMATH_CONV_WASM must name the wasm module");
const module = await load(await readFile(wasm));
setEngine(module);
const source = await readFile(new URL("../../wasm/js/conv.js", import.meta.url), "utf8");
const members = [...source.matchAll(/\["(\w+)", "(\w+)", "([\w ]+)"\]/g)];
const bindings: Record<string, unknown> = functions;
const docs = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
await test("method_cost rejects counts above u32 instead of saturating", () => {
  assert.equal(functions.method_cost(0, 2147483647, 1, 0), 4294967294);
  for (const method of [0, 1, 2]) {
    assert.throws(() => functions.method_cost(method, 2 ** 30, 1, 1), /#NUM!/);
  }
  for (const invalid of [2 ** 32, Infinity, NaN, 1.5, -1, 0]) {
    assert.throws(() => functions.method_cost(0, invalid, 1, 0), /#NUM!.*nx/);
    assert.throws(() => functions.method_cost(0, 1, invalid, 0), /#NUM!.*nk/);
  }
});
await test("only successful native rows with oversized integer sizes are excluded", () => {
  const max = 4294967295;
  assert.equal(check(["nx", "nk"], [max, 1], [max], "0"), false);
  assert.equal(check(["nx", "nk"], [max + 1, 1], [max + 1], "0"), true);
  assert.equal(check(["nx", "nk"], [max + 1, 1], [], "1"), false);
  assert.equal(check(["nx", "nk"], [65537, 65537], [2 * 65537 ** 2], "0"), true);
  assert.equal(check(["x", "k"], [1, max + 1, 1], [max + 1], "0"), false);
  assert.equal(check(["y", "k", "lambda"], [max + 1, 1, 1, 1], [max + 1], "0"), false);
});
await test("every named f64 member has an Excel custom function", () => {
  for (const member of Object.keys(module.f64).filter((m) => m !== "call" && !pending.has(m))) {
    const row = members.find((m) => m[1] === member);
    assert.ok(row, `missing signature: ${member}`);
    assert.equal(typeof bindings[String(row[2])], "function", `missing custom function: ${member}`);
    assert.equal(docs.split(`@customfunction ${String(row[2]).toUpperCase()}\n`).length, 2, member);
  }
});
await test("every f64 fixture result replays through its custom function with equal bits", async () => {
  const known = await fixtureKeys();
  const rows = await fields(path);
  const all = rows.filter((r) => r[0] === "R");
  assert.equal(Number(rows.at(-1)?.[0]?.split(" ")[1]), all.length, "complete native results");
  let replayed = 0;
  let unbound = 0;
  let excluded = 0;
  const seen = new Set<string>();
  for (const row of all.filter((r) => r[1] === "f64")) {
    const [, , name, caseName, packed, result, status] = row;
    assert.ok(name && caseName && packed && result && status);
    const at = `${name}:${caseName}`;
    assert.ok(known.has(at), `unknown fixture: ${at}`);
    if (pending.has(name)) continue;
    const member = members.find((m) => m[2] === name);
    const fn = bindings[name];
    if (!member || typeof fn !== "function") {
      unbound++;
      continue;
    }
    const keys = String(member[3]).split(" ");
    const args = inputs(keys, numbers(packed));
    if (check(keys, numbers(packed), numbers(result), status)) {
      assert.throws(() => Reflect.apply(fn, undefined, args), /#NUM!/, at);
      excluded++;
      continue;
    }
    const invoke = (): unknown => Reflect.apply(fn, undefined, args);
    if (status !== "0") {
      assert.throws(invoke, Number(status) <= 2 ? /#NUM!/ : /#VALUE!/, at);
    } else {
      const values = [invoke()].flat(2);
      assert.equal(values.map((v) => bits(Number(v))).join(",") || "-", result, at);
    }
    replayed++;
    seen.add(name);
  }
  console.log(`Excel replay: ${String(replayed)} f64 lines; ${String(unbound)} unbound lines`);
  console.log(`Excel replay: ${String(excluded)} native successes exceed u32 sizes`);
  for (const name of module.functionNames.filter((n) => !pending.has(n))) {
    assert.ok(seen.has(name), `no replay: ${name}`);
  }
  assert.equal(unbound, 0);
});
await test("PENDING_EXCEL names are exact, are JavaScript members and have no Excel function yet", () => {
  assert.equal(new Set(PENDING_EXCEL).size, PENDING_EXCEL.length, "no duplicate names");
  const names: readonly string[] = module.functionNames;
  const keys = Object.keys(module.f64);
  for (const name of PENDING_EXCEL) {
    assert.match(name, /^[A-Za-z0-9_]+$/, `exact name, no pattern: ${name}`);
    assert.ok(keys.includes(name) || names.includes(name), `not a JavaScript member: ${name}`);
    const row = members.find((m) => m[1] === name || m[2] === name);
    assert.equal(
      row === undefined ? undefined : typeof bindings[String(row[2])],
      undefined,
      `Excel function exists: ${name}`,
    );
    assert.equal(bindings[name], undefined, `Excel function exists: ${name}`);
    assert.equal(
      docs.includes(`@customfunction ${name.toUpperCase()}\n`),
      false,
      `Excel function exists: ${name}`,
    );
  }
});
