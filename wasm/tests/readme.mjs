// README test: runs each js example block of wasm/js/README.md that has a text block after it, on the
// built package, compares its output with that text block, checks the section order, the function
// sections and the links.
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
  "# @ricemath/conv, for JavaScript and TypeScript",
  "## Install",
  "## Quick start",
  "## Functions",
  "## Errors",
  "## Number types",
  "## Accuracy",
  "## Release notes",
  "## Help",
  "## Technical notes",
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
    else if (!fence && /^#{1,2} /.test(line)) headings.push(line);
    if (line.includes("ricemath-conv-rust")) problems.push(`line ${i + 1} names ricemath-conv-rust`);
    for (const m of line.matchAll(/\]\(([^)\s]*)\)/g)) {
      if (!m[1].startsWith("https://") && !m[1].startsWith("#")) {
        problems.push(`line ${i + 1} link ${m[1]} does not start with https://`);
      }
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
 * Runs one program in a folder that holds the built package and gives its output.
 * @param {string} dir
 * @param {string} code
 */
function runProgram(dir, code) {
  writeFileSync(join(dir, "example.mjs"), code + "\n");
  return execFileSync(process.execPath, ["example.mjs"], { cwd: dir, encoding: "utf8" }).trimEnd();
}

test("README sections are in order and links start with https://", () => {
  assert.deepEqual(readmeProblems(readFileSync(readmePath, "utf8")), []);
});

test("readmeProblems names a line that names ricemath-conv-rust", () => {
  const bad = readFileSync(readmePath, "utf8").replace("## Help\n", "## Help\nSee https://github.com/ricemath/ricemath-conv-rust\n");
  const problems = readmeProblems(bad);
  assert.ok(problems.some((p) => /^line \d+ names ricemath-conv-rust$/.test(p)), problems.join("\n"));
});

test("readmeProblems finds a link that is not https and a wrong section order", () => {
  const text = readFileSync(readmePath, "utf8");
  assert.ok(readmeProblems(text + "\n[a](docs/wasm.md)\n").some((p) => p.includes("does not start with https://")));
  assert.ok(readmeProblems(text.replace("## Errors", "## Faults")).some((p) => p.startsWith("sections are")));
});

test("each function of conv.d.ts has its own section with the parts of the page form", () => {
  const text = readFileSync(readmePath, "utf8");
  const names = [...readFileSync(join(jsDir, "conv.d.ts"), "utf8").matchAll(/^ {2}(\w+)\(/gm)].map((m) => m[1]).filter((n) => n !== "constructor");
  assert.ok(names.length >= 30, `${names.length} names`);
  for (const name of [...names, "load"]) {
    const start = text.indexOf(`\n### \`${name}\`\n`);
    assert.ok(start >= 0, `no section for ${name}`);
    const end = text.indexOf("\n### ", start + 5);
    const part = text.slice(start, end < 0 ? undefined : end);
    for (const label of ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"]) {
      assert.ok(part.includes(`**${label}:**`), `${name} has no ${label}`);
    }
  }
});

test("each js example with a text block after it runs on the built package and prints that text", () => {
  const text = readFileSync(readmePath, "utf8");
  const pairs = [...text.matchAll(/```js\n((?:(?!```)[\s\S])*?)\n```\n\n```text\n((?:(?!```)[\s\S])*?)\n```/g)];
  assert.ok(pairs.length >= 30, `${pairs.length} examples`);
  const wasmSource = [join(jsDir, "conv.wasm"), join(root, "target", "wasm32-unknown-unknown", "release", "ricemath_conv_wasm.wasm")].find(existsSync);
  assert.ok(wasmSource, "no built module: build ricemath-conv-wasm for wasm32-unknown-unknown first");

  const dir = mkdtempSync(join(tmpdir(), "ricemath-conv-readme-"));
  try {
    const pkgDir = join(dir, "node_modules", "@ricemath", "conv");
    mkdirSync(pkgDir, { recursive: true });
    for (const f of ["package.json", "conv.js", "conv.d.ts", "number-forms.js", "number-forms.d.ts"]) copyFileSync(join(jsDir, f), join(pkgDir, f));
    copyFileSync(wasmSource, join(pkgDir, "conv.wasm"));
    writeFileSync(join(dir, "package.json"), '{"type":"module"}\n');
    const prelude = 'import { load } from "@ricemath/conv";\n\nconst m = await load();\n';
    for (const [, code, expected] of pairs) {
      const program = code.includes("import ") ? code : prelude + code;
      assert.equal(runProgram(dir, program), expected, code);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
