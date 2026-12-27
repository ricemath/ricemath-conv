import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/conv.js";
import { setEngine } from "../src/engine.ts";
import { replayFormula } from "./page-formulas.ts";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const exampleUrl = new URL("../examples/example.ts", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string, after = ""): string {
  const start = document.indexOf(after);
  assert.notEqual(start, -1, `Missing marker: ${after}`);
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)```").exec(document.slice(start));
  assert.ok(match, `Missing ${language} block after ${after}`);
  return match[1] ?? "";
}

function compareOutput(document: string, actual: string): void {
  const expected = block(document, "text", marker);
  const expectedLines = expected.split("\n");
  const actualLines = actual.split("\n");
  const before = document.slice(0, document.indexOf(expected)).split("\n").length;
  for (let i = 0; i < Math.max(expectedLines.length, actualLines.length); i++) {
    assert.equal(actualLines[i], expectedLines[i], `docs/excel.md line ${String(before + i)}`);
  }
}

await test("Given the document, the example source is reproduced exactly", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  assert.equal(block(document, "ts"), await readFile(exampleUrl, "utf8"));
});

function runExample(): string {
  const wasm = process.env.RICEMATH_CONV_WASM;
  assert.ok(wasm, "RICEMATH_CONV_WASM must name the module used by the Excel gate");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", fileURLToPath(exampleUrl), wasm],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.error, undefined);
  return result.stdout;
}

await test("Given the wasm module, the example matches the document", async (): Promise<void> => {
  compareOutput(await readFile(documentUrl, "utf8"), runExample());
});

await test("Given example output, changing any documented line names it", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const output = runExample();
  compareOutput(document, output);
  const expected = block(document, "text", marker);
  const lines = expected.trimEnd().split("\n");
  for (const [index, line] of lines.entries()) {
    const changed = [...lines];
    changed[index] = `${line} changed`;
    const altered = document.replace(expected, `${changed.join("\n")}\n`);
    const lineNumber = document.slice(0, document.indexOf(expected)).split("\n").length + index;
    assert.throws(
      (): void => {
        compareOutput(altered, output);
      },
      {
        message: new RegExp(`docs/excel\\.md line ${String(lineNumber)}\\b`),
      },
    );
  }
  assert.throws((): void => {
    compareOutput(document.replace(marker, ""), output);
  }, /Missing marker/);
});

await test("Given metadata, every function has an Excel name and Rust target", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) {
    assert.ok(document.includes(`| \`CONV.${id}\` |`), id);
    const name = id.toLowerCase();
    const heading = `### \`${name}\`\n`;
    assert.equal(document.split(heading).length, 2, `${id} has one section`);
    const section = document.split(heading)[1]?.split("\n### ")[0] ?? "";
    for (const label of [
      "In plain words",
      "Call",
      "Inputs",
      "Result",
      "Errors",
      "Example",
      "Method",
    ]) {
      assert.ok(section.includes(`**${label}:**`), `${id}: ${label}`);
    }
    assert.ok(section.includes(`=CONV.${id}(`), `${id} worksheet call`);
    assert.ok(document.includes(`](#${name})`), `${id} index link`);
  }
});

await test("Given the document, install steps and required sections are present", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  for (const heading of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ])
    assert.ok(document.includes(`## ${heading}\n`), heading);
  assert.doesNotMatch(document, /TODO/);
  assert.match(document, /Build from a checkout/);
  assert.match(document, /a check that you can run with the required tools and network access/);
  assert.match(document, /office-addin-manifest validate/);
  const readme = await readFile(new URL("../../README.md", import.meta.url), "utf8");
  assert.equal(
    readme.split("[Excel](https://github.com/ricemath/ricemath-conv/blob/main/docs/excel.md)")
      .length - 1,
    1,
  );
});

await test("Given page formulas, when replayed, then every printed result agrees", async (): Promise<void> => {
  const path = process.env.RICEMATH_CONV_WASM;
  assert.ok(path);
  setEngine(await load(await readFile(path)));
  const document = await readFile(documentUrl, "utf8");
  const pairs = [...document.matchAll(/```excel\n([^`]+)```\n\nPrinted:\n\n```text\n([^`]+)```/gu)];
  assert.equal(pairs.length, 93, "91 functions and two quick start formulas");
  for (const pair of pairs) {
    assert.equal(`${replayFormula(pair[1] ?? "")}\n`, pair[2], pair[1]);
  }
  assert.notEqual(replayFormula("=CONV.FFT_LEN(4,2)"), "999");
  assert.throws(() => replayFormula("=CONV.UNKNOWN(1)"));
});
