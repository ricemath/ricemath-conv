import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { cp, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = new URL("../", import.meta.url);
async function sandbox(): Promise<string> {
  const dir = await mkdtemp(join(tmpdir(), "conv-addin-"));
  await cp(root, join(dir, "excel"), { recursive: true });
  return join(dir, "excel");
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(dir, "tools/addin.mjs"), ...args], {
    encoding: "utf8",
    timeout: 15000,
  });
}
await test("Head metadata and registrations", async (): Promise<void> => {
  const dir = await sandbox();
  assert.equal(run(dir, "functions-json", "--check").status, 0);
  const json = JSON.parse(await readFile(join(dir, "generated/functions.json"), "utf8")) as {
    functions: { id: string; parameters: { dimensionality: string }[] }[];
  };
  assert.equal(json.functions.length, 91);
  assert.equal(
    json.functions.find((f) => f.id === "CONVOLVE")?.parameters[0]?.dimensionality,
    "matrix",
  );
  const source = await readFile(join(dir, "src/register.ts"), "utf8");
  const ids = [...source.matchAll(/^  ([A-Z_0-9]+): functions\./gm)].map((m) => m[1]);
  assert.deepEqual(ids.sort(), json.functions.map((f) => f.id).sort());
});
await test("Changed or missing JSDoc names the function", async (): Promise<void> => {
  const dir = await sandbox();
  const file = join(dir, "src/functions.ts");
  const source = await readFile(file, "utf8");
  for (const replacement of ["nx Changed description.", "nx"]) {
    await writeFile(
      file,
      source.replace("nx Signal length in samples, integer 1..4294967295.", replacement),
    );
    const result = run(dir, "functions-json", "--check");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /OUTPUT_LEN/);
  }
  await writeFile(
    file,
    source.replace("Return the output length for the selected convolution mode.", ""),
  );
  assert.match(String(run(dir, "functions-json").stderr), /OUTPUT_LEN/);
});
await test("Manifest accepts valid input and rejects invalid input", async (): Promise<void> => {
  const dir = await sandbox();
  assert.equal(run(dir, "check-manifest").status, 0);
  const file = join(dir, "manifest.xml");
  const source = await readFile(file, "utf8");
  for (const changed of [
    source.replace('DefaultValue="CONV"', 'DefaultValue="WRONG"'),
    source.replace("excel/src/functions.html", "absent.html"),
    source.replace("</OfficeApp>", "</Broken>"),
    source.replace("0.1.2.0", "0.2.1.0"),
  ]) {
    await writeFile(file, changed);
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
await test("Build preserves imports and manifest resources", async (): Promise<void> => {
  const out = join(tmpdir(), `conv-build-${String(process.pid)}`);
  const result = run(fileURLToPath(root), "build", out);
  assert.equal(result.status, 0, String(result.stderr));
  for (const file of [
    "excel/src/register.js",
    "excel/src/engine.js",
    "excel/src/functions.js",
    "wasm/js/conv.js",
    "wasm/js/number-forms.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "manifest.xml",
  ]) {
    assert.ok(existsSync(join(out, file)), file);
  }
  if (process.env.RICEMATH_CONV_WASM)
    assert.ok(existsSync(join(out, "excel/src/ricemath_conv_wasm.wasm")));
  const wrapper: unknown = await import(pathToFileURL(join(out, "wasm/js/conv.js")).href);
  assert.ok(wrapper && typeof wrapper === "object" && "load" in wrapper);
});
await test(
  "Office readiness loads wasm before associating functions",
  { skip: !process.env.RICEMATH_CONV_WASM },
  async (): Promise<void> => {
    let ready: Promise<void> | undefined;
    const associated = new Map<string, (...args: number[]) => number>();
    const bytes = await readFile(process.env.RICEMATH_CONV_WASM ?? "");
    const originalFetch = globalThis.fetch;
    Object.assign(globalThis, {
      Office: {
        onReady(callback: () => Promise<void>): void {
          ready = callback();
        },
      },
      CustomFunctions: {
        associate(id: string, fn: (...args: number[]) => number): void {
          associated.set(id, fn);
        },
        Error,
        ErrorCode: { invalidNumber: "NUM", notAvailable: "NA", invalidValue: "VALUE" },
      },
    });
    globalThis.fetch = (url): Promise<Response> => {
      assert.ok(url instanceof URL);
      assert.match(url.href, /\/excel\/src\/ricemath_conv_wasm.wasm$/);
      return Promise.resolve(new Response(bytes));
    };
    try {
      await import("../src/register.ts");
      await ready;
      assert.equal(associated.size, 91);
      assert.equal(associated.get("FFT_LEN")?.(3, 2), 4);
      assert.throws(() => associated.get("FFT_LEN")?.(0, 1), /NUM/);
    } finally {
      globalThis.fetch = originalFetch;
    }
  },
);
