// Checks the names of wasm/js/conv.d.ts against wasm/js/conv.js and the loaded module.
// Usage: node check-types.mjs <module.wasm>   (standard library only)
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error("usage: node check-types.mjs <module.wasm>");
  process.exit(2);
}
const js = (name) => fileURLToPath(new URL(`../js/${name}`, import.meta.url));
const errors = [];
const sorted = (set) => [...set].sort();
/** @param {string} what @param {Iterable<string>} a @param {Iterable<string>} b */
const equal = (what, a, b) => {
  const [x, y] = [new Set(a), new Set(b)];
  for (const n of sorted(x)) if (!y.has(n)) errors.push(`${what}: ${n} only in the first list`);
  for (const n of sorted(y)) if (!x.has(n)) errors.push(`${what}: ${n} only in the second list`);
};

const source = readFileSync(js("conv.js"), "utf8");
const decl = readFileSync(js("conv.d.ts"), "utf8");
if (/^export\s*\{/m.test(source) || /^export\s+default\b/m.test(source)) {
  errors.push("conv.js uses `export {` or `export default`");
}
const valuePattern = /^export\s+(?:async\s+)?(?:const|let|var|function\*?|class)\s+([A-Za-z_$][\w$]*)/gm;
const declared = (text) => [...text.matchAll(valuePattern)].map((x) => x[1]);
const names = Object.keys(await import(new URL("../js/conv.js", import.meta.url).href));
equal("value exports of conv.js and Object.keys of the import", declared(source), names);
equal("value exports of conv.js and value declarations of conv.d.ts", declared(source), declared(decl));

const body = /export interface Functions extends NumberForms \{([\s\S]*?)\n\}/.exec(decl);
if (body === null) errors.push("conv.d.ts has no interface Functions");
else {
  const forms = readFileSync(js("number-forms.d.ts"), "utf8");
  const members = [...(body[1] + forms).matchAll(/^\s+([A-Za-z_$][\w$]*)\s*\(/gm)].map((x) => x[1]);
  const { load } = await import(new URL("../js/conv.js", import.meta.url).href);
  const m = await load(readFileSync(wasmPath));
  equal("Functions of conv.d.ts and Object.keys(m.f64)", members, Object.keys(m.f64));
  equal("Object.keys(m.f64) and Object.keys(m.f32)", Object.keys(m.f64), Object.keys(m.f32));
}

const pkg = JSON.parse(readFileSync(js("package.json"), "utf8"));
if ("private" in pkg) errors.push("package.json has a private field");
for (const key of ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"]) {
  if (key in pkg) errors.push(`package.json has ${key}`);
}

if (errors.length > 0) {
  console.error(`types check: ${errors.length} problems`);
  for (const e of errors.slice(0, 20)) console.error(e);
  process.exit(1);
}
console.log(`types check: ${names.length} value exports and the Functions members agree`);
