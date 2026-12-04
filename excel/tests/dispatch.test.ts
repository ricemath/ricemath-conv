import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { ConvError, load, STATUS } from "../../wasm/js/conv.js";
import type { ConvModule } from "../../wasm/js/conv.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { output_len, fft_len, fft_scratch_len, oa_block_len } from "../src/functions.ts";

await test("engine must be set before use", (): void => {
  assert.throws((): ConvModule => engine(), /engine/i);
});
const path = process.env.RICEMATH_CONV_WASM;
assert.ok(path, "RICEMATH_CONV_WASM must name the wasm module");
const module = await load(await readFile(path));
setEngine(module);

await test("four length functions equal f64 wrapper results bit for bit", (): void => {
  for (const [nx, nk] of [
    [1, 1],
    [10, 4],
    [1500, 100],
    [3, 7],
  ] as const) {
    for (const mode of [0, 1, 2]) {
      if (mode === 2 && nk > nx) continue;
      assert.ok(Object.is(output_len(nx, nk, mode), module.f64.outputLen(nx, nk, mode)));
    }
    assert.ok(Object.is(fft_len(nx, nk), module.f64.fftLen(nx, nk)));
    assert.ok(Object.is(fft_scratch_len(nx, nk), module.f64.fftScratchLen(nx, nk)));
    assert.ok(Object.is(oa_block_len(nx, nk), module.f64.oaBlockLen(nx, nk)));
  }
});

await test("invalid lengths and modes report NUM with the input name", (): void => {
  for (const fn of [fft_len, fft_scratch_len, oa_block_len]) {
    for (const invalid of [0, -1, 1.5, NaN, Infinity, 2 ** 32]) {
      assert.throws((): number => fn(invalid, 1), /#NUM!.*nx/);
      assert.throws((): number => fn(1, invalid), /#NUM!.*nk/);
    }
  }
  for (const invalid of [-1, 0.5, NaN, Infinity, 3]) {
    assert.throws((): number => output_len(1, 1, invalid), /#NUM!.*mode/);
  }
  assert.ok(Object.is(output_len(2 ** 32 - 1, 1, 1), module.f64.outputLen(2 ** 32 - 1, 1, 1)));
  assert.throws((): number => fft_len(2 ** 31 + 1, 1), /#NUM!/);
  assert.throws((): number => output_len(1, 2, 2), /#NUM!.*nk/);
  assert.throws((): number => output_len(1, 1, 3), /#NUM!.*mode/);
  assert.throws((): number => fft_len(1, 0), /#NUM!.*nk/);
});

await test("ConvError mapping and injected Excel error factory", (): void => {
  for (const [status, code] of [
    [STATUS.INVALID_INPUT, "#NUM!"],
    [STATUS.NO_VALUE, "#NUM!"],
    [STATUS.PANIC, "#VALUE!"],
  ] as const) {
    assert.throws(
      (): never =>
        call((): never => {
          throw new ConvError(status, "failure", "nx", "bad");
        }),
      new RegExp(`${code}.*nx`),
    );
  }
  const other = new Error("unrelated");
  assert.throws(
    (): never =>
      call((): never => {
        throw other;
      }),
    (error: unknown): boolean => error === other,
  );
  const custom = new Error("Excel factory");
  setErrorFactory((code: string, message: string): Error => {
    assert.equal(code, "#NUM!");
    assert.match(message, /nx/);
    return custom;
  });
  assert.throws(
    (): number => fft_len(0, 1),
    (error: unknown): boolean => error === custom,
  );
});
