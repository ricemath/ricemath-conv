// README test: runs the first "## Example (Node)" block of wasm/js/README.md on the built package,
// compares its output with the comments, checks the section order and the links.
// Usage: cargo build --release -p ricemath-conv-wasm --target wasm32-unknown-unknown && node --test wasm/tests/readme.mjs
// The built module is wasm/js/conv.wasm (wasm/build-npm.sh) or the target folder file.
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const jsDir = join(root, "wasm", "js");
const readmePath = join(jsDir, "README.md");

const SECTIONS = [
  "# @ricemath/conv",
  "## Install",
  "## Example (Node)",
  "## Example (browser)",
  "## Functions",
  "## Errors",
  "## Numbers and accuracy",
  "## Documentation",
  "## Licence",
];

/**
 * The problems of a README text: section order, links, old repository name.
 * @param {string} text
 * @returns {string[]}
 */
export function readmeProblems(text) {
  const problems = [];
  const lines = text.split("\n");
  let fence = false;
  const headings = [];
  lines.forEach((line, i) => {
    if (line.startsWith("```")) fence = !fence;
    else if (!fence && line.startsWith("#")) headings.push(line);
    if (line.includes("ricemath-conv-rust")) problems.push(`line ${i + 1} names ricemath-conv-rust`);
    for (const m of line.matchAll(/\]\(([^)\s]*)\)/g)) {
      if (!m[1].startsWith("https://")) problems.push(`line ${i + 1} link ${m[1]} does not start with https://`);
    }
    for (const m of line.matchAll(/(?:href|src)="([^"]*)"/g)) {
      if (!m[1].startsWith("https://")) problems.push(`line ${i + 1} link ${m[1]} does not start with https://`);
    }
  });
  if (JSON.stringify(headings) !== JSON.stringify(SECTIONS)) {
    problems.push(`sections are [${headings.join(" | ")}], need [${SECTIONS.join(" | ")}]`);
  }
  return problems;
}

/**
 * The first code block after a heading.
 * @param {string} text
 * @param {string} heading
 */
function firstBlock(text, heading) {
  const start = text.indexOf(`\n${heading}\n`);
  assert.ok(start >= 0, `no section ${heading}`);
  const m = /```js\n([\s\S]*?)\n```/.exec(text.slice(start));
  assert.ok(m, `no js block in ${heading}`);
  return m[1];
}

test("README sections are in order and links start with https://", () => {
  assert.deepEqual(readmeProblems(readFileSync(readmePath, "utf8")), []);
});

test("readmeProblems names a line that names ricemath-conv-rust", () => {
  const bad = readFileSync(readmePath, "utf8").replace("## Licence\n", "## Licence\nSee https://github.com/ricemath/ricemath-conv-rust\n");
  const problems = readmeProblems(bad);
  assert.ok(problems.some((p) => /^line \d+ names ricemath-conv-rust$/.test(p)), problems.join("\n"));
});

test("readmeProblems finds a link that is not https and a wrong section order", () => {
  const text = readFileSync(readmePath, "utf8");
  assert.ok(readmeProblems(text + "\n[a](docs/wasm.md)\n").some((p) => p.includes("does not start with https://")));
  assert.ok(readmeProblems(text.replace("## Errors", "## Faults")).some((p) => p.startsWith("sections are")));
});

test("the first Node example runs on the built package and prints the output of its comments", () => {
  const text = readFileSync(readmePath, "utf8");
  const code = firstBlock(text, "## Example (Node)");
  const expected = [];
  for (const line of code.split("\n")) {
    const m = /\/\/ (.+)$/.exec(line);
    if (m) expected.push(m[1]);
  }
  assert.ok(expected.length >= 2, "the example needs expected output in comments");

  const wasmSource = [join(jsDir, "conv.wasm"), join(root, "target", "wasm32-unknown-unknown", "release", "ricemath_conv_wasm.wasm")].find(existsSync);
  assert.ok(wasmSource, "no built module: build ricemath-conv-wasm for wasm32-unknown-unknown first");

  const dir = mkdtempSync(join(tmpdir(), "ricemath-conv-readme-"));
  try {
    const pkgDir = join(dir, "node_modules", "@ricemath", "conv");
    mkdirSync(pkgDir, { recursive: true });
    for (const f of ["package.json", "conv.js", "conv.d.ts"]) copyFileSync(join(jsDir, f), join(pkgDir, f));
    copyFileSync(wasmSource, join(pkgDir, "conv.wasm"));
    writeFileSync(join(dir, "package.json"), '{"type":"module"}\n');
    writeFileSync(join(dir, "example.mjs"), code + "\n");
    const out = execFileSync(process.execPath, ["example.mjs"], { cwd: dir, encoding: "utf8" });
    assert.deepEqual(out.trimEnd().split("\n"), expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
