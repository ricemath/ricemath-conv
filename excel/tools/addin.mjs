import * as fs from "node:fs";
import { dirname, resolve, join } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const excel = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const repo = resolve(excel, "..");
const read = (path) => fs.readFileSync(join(excel, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const shape = (type) => {
  if (!["number", "Range", "number[][]"].includes(type.trim())) fail(`Unsupported type ${type}`);
  return { type: "number", dimensionality: type.trim() === "number" ? "scalar" : "matrix" };
};
function metadata() {
  const functions = [];
  for (const file of fs
    .readdirSync(join(excel, "src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`src/${file}`);
    const blocks =
      /\/\*\*([\s\S]*?)\*\/\s*export\s+(?:function\s+(\w+)\s*\(([^)]*)\)\s*:\s*([^\s{]+)|const\s+(\w+)\s*=\s*\(([^)]*)\)\s*:\s*([^\s=]+)|const\s+(\w+)\s*=\s*(linear|along)\()/g;
    for (const match of source.matchAll(blocks)) {
      const doc = match[1]
        .split("\n")
        .map((l) => l.replace(/^\s*\*?\s?/, ""))
        .join("\n")
        .trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim();
      if (!description) fail(`${id}: missing description`);
      // Factory exports inherit the call signature declared by their helper.
      const factory =
        match[9] === "linear"
          ? /\(\(([^)]*)\) => (\w+)\)/.exec(source)
          : /type Axis = \(([^)]*)\) => (\w+)/.exec(source);
      const params = match[3] ?? match[6] ?? factory?.[1];
      if (params === undefined) fail(`${id}: missing call signature`);
      const parameters = params
        .split(",")
        .filter((p) => p.trim())
        .map((p) => {
          const [name, type] = p.trim().split(/\s*:\s*/);
          const text = new RegExp(`@param\\s+${name}([^\\n]*)`).exec(doc)?.[1]?.trim();
          if (!text) fail(`${id}: @param ${name} missing text`);
          return { name, description: text, ...shape(type) };
        });
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({
        id,
        name: id,
        description,
        parameters,
        result: shape(match[4] ?? match[7] ?? factory?.[2]),
      });
    }
  }
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const text = `${JSON.stringify(data, null, 2)}\n`;
  const path = join(excel, "generated/functions.json");
  if (check) {
    const old = fs.existsSync(path) ? fs.readFileSync(path, "utf8") : "";
    if (text !== old) {
      const lines = text.split("\n"),
        previous = old.split("\n");
      const line = lines.findIndex((value, i) => value !== previous[i]);
      const id =
        [...lines.slice(0, line + 1)].reverse().find((l) => /"id":/.test(l)) ?? "functions";
      fail(`functions.json differs at line ${line + 1} (${id.trim()})`);
    }
  } else {
    fs.mkdirSync(dirname(path), { recursive: true });
    fs.writeFileSync(path, text);
  }
}
// Validate the restricted XML vocabulary used by this manifest without an XML dependency.
function xmlTags(xml) {
  const stack = [],
    tags = [];
  let roots = 0;
  const clean = xml.replace(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>/g, "");
  if (/&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(clean))
    fail("Malformed XML entity");
  for (const part of clean.split(/(<[^>]*>)/).filter(Boolean)) {
    if (!part.startsWith("<")) {
      if (!stack.length && part.trim()) fail("Malformed XML text");
      continue;
    }
    const match = /^<(\/?)([\w:.-]+)((?:\s+[\w:.-]+="[^"<>]*")*)\s*(\/?)>$/.exec(part);
    if (!match) fail("Malformed XML tag");
    const [, closing, name, attrs, empty] = match;
    if (closing) {
      if (attrs || empty || stack.pop() !== name) fail("Malformed XML closing tag");
    } else {
      if (!stack.length) roots++;
      const pairs = [...attrs.matchAll(/([\w:.-]+)="([^"]*)"/g)];
      if (new Set(pairs.map((p) => p[1])).size !== pairs.length) fail("Duplicate XML attribute");
      tags.push({ name, attrs: Object.fromEntries(pairs.map((p) => [p[1], p[2]])) });
      if (!empty) stack.push(name);
    }
  }
  if (stack.length || roots !== 1) fail("Malformed XML document");
  return tags;
}
const assets = {
  "excel/src/functions.html": "src/functions.html",
  "excel/src/register.js": "src/register.ts",
  "excel/generated/functions.json": "generated/functions.json",
};
function checkManifest() {
  const xml = read("manifest.xml"),
    tags = xmlTags(xml);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml))
    fail("Manifest Id must be a GUID");
  const version = JSON.parse(read("package.json")).version;
  if (!xml.includes(`<Version>${version}.0</Version>`)) fail("Manifest Version mismatch");
  if (!/<Namespace\s+resid="([^"]+)"\s*\/>/.test(xml)) fail("Manifest Namespace missing");
  const resid = /<Namespace\s+resid="([^"]+)"/.exec(xml)[1];
  if (
    !tags.some(
      (t) => t.name === "bt:String" && t.attrs.id === resid && t.attrs.DefaultValue === "CONV",
    )
  )
    fail("Manifest namespace must be CONV");
  for (const tag of tags) {
    for (const ref of [tag.attrs.resid].filter(Boolean)) {
      if (!tags.some((t) => t.attrs.id === ref)) fail(`Missing manifest resource ${ref}`);
    }
    const url = tag.attrs.DefaultValue ?? tag.attrs.DefaultSourceLocation;
    if (!url || !["bt:Url", "SourceLocation"].includes(tag.name)) continue;
    const path = url.replace(/^https:\/\/localhost:3000\//, "");
    if (!assets[path] || !fs.existsSync(join(excel, assets[path])))
      fail(`Missing manifest file ${url}`);
  }
}
function build(out) {
  checkManifest();
  functionsJson(true);
  const dest = resolve(out);
  const result = spawnSync(
    "tsc",
    ["-p", join(excel, "tsconfig.json"), "--rootDir", repo, "--outDir", dest],
    { stdio: "inherit" },
  );
  if (result.error || result.status !== 0) fail("tsc failed");
  const files = { ...assets, "manifest.xml": "manifest.xml" };
  for (const [target, source] of Object.entries(files)) {
    if (target.endsWith(".js")) continue;
    const output = join(dest, target);
    fs.mkdirSync(dirname(output), { recursive: true });
    fs.copyFileSync(join(excel, source), output);
  }
  fs.mkdirSync(join(dest, "wasm/js"), { recursive: true });
  for (const file of ["conv.js", "number-forms.js"]) {
    fs.copyFileSync(join(repo, "wasm/js", file), join(dest, "wasm/js", file));
  }
  fs.writeFileSync(join(dest, "package.json"), '{"type":"module"}\n');
  const wasm = join(repo, "target/wasm/ricemath_conv_wasm.wasm");
  if (fs.existsSync(wasm)) fs.copyFileSync(wasm, join(dest, "excel/src/ricemath_conv_wasm.wasm"));
  else console.log("SKIPPED: ricemath_conv_wasm.wasm is not built");
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build" && arg) build(arg);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
