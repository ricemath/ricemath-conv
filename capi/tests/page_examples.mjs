// Page test: builds and runs each c example block of docs/c-api.md that has a text block after it and
// compares the program output with that text block. A block with no include line runs inside main.
// Usage: cargo build --release -p ricemath-conv-capi && node --test capi/tests/page_examples.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const page = readFileSync(join(root, "docs", "c-api.md"), "utf8");
const library = join(root, "target", "release", "libricemath_conv_capi.a");

/**
 * Wraps a body of lines in a main function that has the two include lines.
 * @param {string} body
 */
function wrap(body) {
  const lines = body.split("\n").map((line) => `    ${line}`).join("\n");
  return `#include <stdio.h>\n#include "ricemath_conv.h"\n\nint main(void)\n{\n${lines}\n    return 0;\n}\n`;
}

test("each function of the header has its own section with the parts of the page form", () => {
  const header = readFileSync(join(root, "capi", "include", "ricemath_conv.h"), "utf8");
  const names = [...header.matchAll(/^int32_t rm_conv_(\w+?)\(/gm)].map((m) => m[1]).filter((n) => !n.endsWith("_f32") && n !== "error_kind");
  // Number forms share the plain section and the Number types section.
  const plainNames = names.filter((n) => !/_(ratio|i64)$/.test(n) || !names.includes(n.replace(/_(ratio|i64)$/, "")));
  assert.ok(names.length >= 30, `${names.length} names`);
  for (const name of [...plainNames, "rm_conv_error_kind", "rm_conv_error_kind_name", "rm_conv_version"]) {
    const start = page.indexOf(`\n### \`${name}\`\n`);
    assert.ok(start >= 0, `no section for ${name}`);
    const end = page.indexOf("\n### ", start + 5);
    const part = page.slice(start, end < 0 ? undefined : end);
    for (const label of ["In plain words", "Call", "Inputs", "Result", "Example", "Method"]) {
      assert.ok(part.includes(`**${label}:**`), `${name} has no ${label}`);
    }
    assert.ok(part.includes("**Errors:**") || part.includes("**It fails when:**"), `${name} has no Errors`);
  }
});

test("each c example with a text block after it prints that text", () => {
  assert.ok(existsSync(library), "build ricemath-conv-capi in release mode first");
  const pairs = [...page.matchAll(/^```c\n((?:(?!```)[\s\S])*?)\n```\n\n```text\n((?:(?!```)[\s\S])*?)\n```/gm)];
  assert.ok(pairs.length >= 30, `${pairs.length} examples`);
  const dir = mkdtempSync(join(tmpdir(), "ricemath-conv-c-page-"));
  try {
    for (const [, code, expected] of pairs) {
      const source = code.includes("#include") ? `${code}\n` : wrap(code);
      writeFileSync(join(dir, "p.c"), source);
      execFileSync("cc", ["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I", join(root, "capi", "include"),
        join(dir, "p.c"), library, "-ldl", "-lpthread", "-lm", "-o", join(dir, "p")]);
      assert.equal(execFileSync(join(dir, "p"), { encoding: "utf8" }).trimEnd(), expected, code);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
