// npm package test: packs wasm/js with npm pack, installs the tarball offline into a temporary
// folder, imports @ricemath/conv from there and checks load() with no argument and load(bytes)
// against the recorded fixture results.
// Usage: wasm/build-npm.sh && node --test wasm/tests/package.mjs
// RICEMATH_CONV_RESULTS may name a fixture_results.tsv; else the test runs the fixture_results example.
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const jsDir = join(root, "wasm", "js");
const pkg = JSON.parse(readFileSync(join(jsDir, "package.json"), "utf8"));

const view = new DataView(new ArrayBuffer(8));
/** @param {string} h 16 hex digits */
const fromHex = (h) => {
  view.setBigUint64(0, BigInt(`0x${h}`));
  return view.getFloat64(0);
};
/** @param {number} v */
const toHex = (v) => {
  view.setFloat64(0, v);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
};
/** @param {string} t */
const list = (t) => (t === "-" ? [] : t.split(","));

/** The first f64 fixture line with status 0 and at least one result value. */
function fixtureLine() {
  const path = process.env.RICEMATH_CONV_RESULTS;
  const text = path
    ? readFileSync(path, "utf8")
    : execFileSync("cargo", ["run", "--offline", "--locked", "--quiet", "-p", "ricemath-conv-wasm", "--example", "fixture_results"], { cwd: root, encoding: "utf8", maxBuffer: 1 << 28 });
  for (const line of text.split("\n")) {
    const f = line.split("\t");
    if (f.length === 8 && f[0] === "R" && f[1] === "f64" && f[6] === "0" && f[5] !== "-") {
      return { name: f[2], args: list(f[4]).map(fromHex), results: list(f[5]) };
    }
  }
  throw new Error("no f64 fixture line with status 0");
}

const workDir = mkdtempSync(join(tmpdir(), "ricemath-conv-npm-"));
process.on("exit", () => rmSync(workDir, { recursive: true, force: true }));
const npmEnv = { ...process.env, npm_config_cache: join(workDir, "npm-cache"), npm_config_update_notifier: "false" };

test("wasm/build-npm.sh output is in wasm/js", () => {
  for (const f of ["conv.wasm", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.ok(existsSync(join(jsDir, f)), `wasm/js/${f} is missing: run wasm/build-npm.sh first`);
  }
  const wasm = readFileSync(join(jsDir, "conv.wasm"));
  assert.deepEqual([...wasm.subarray(0, 4)], [0x00, 0x61, 0x73, 0x6d], "conv.wasm is not a WebAssembly module");
  assert.equal(readFileSync(join(jsDir, "NOTICE"), "utf8"), readFileSync(join(root, "NOTICE"), "utf8"));
});

test("package.json is publishable and its version equals the root Cargo.toml version", () => {
  assert.equal("private" in pkg, false);
  assert.equal(pkg.name, "@ricemath/conv");
  const cargo = readFileSync(join(root, "Cargo.toml"), "utf8");
  const version = /^version\s*=\s*"([^"]+)"/m.exec(cargo);
  assert.ok(version, "no version in Cargo.toml");
  assert.equal(pkg.version, version[1]);
  assert.deepEqual([...pkg.files].sort(), ["LICENSE-APACHE", "LICENSE-MIT", "NOTICE", "README.md", "conv.d.ts", "conv.js", "number-forms.d.ts", "number-forms.js", "conv.wasm"]);
  assert.deepEqual(pkg.publishConfig, { access: "public" });
  assert.equal(pkg.engines.node, ">=22");
  assert.equal(pkg.repository.directory, "wasm/js");
});

/** The repository URL of the root Cargo.toml, the first `repository` line of the file. */
const cargoRepository = () => {
  const cargo = readFileSync(join(root, "Cargo.toml"), "utf8");
  const m = /^repository\s*=\s*"([^"]+)"/m.exec(cargo);
  assert.ok(m, "no repository in the root Cargo.toml");
  return m[1];
};

/**
 * The problems of the repository fields of a package.json object.
 * Each problem names the field. An empty list means the fields are right.
 * @param {any} p parsed package.json
 * @param {string} repo the repository URL of the root Cargo.toml
 * @returns {string[]}
 */
function repositoryProblems(p, repo) {
  const problems = [];
  if (p?.repository?.url !== `git+${repo}.git`) {
    problems.push(`repository.url must be "git+${repo}.git"`);
  }
  if (typeof p?.homepage !== "string" || !p.homepage.startsWith(repo)) {
    problems.push(`homepage must start with "${repo}"`);
  }
  if (typeof p?.bugs?.url !== "string" || !p.bugs.url.startsWith(repo)) {
    problems.push(`bugs.url must start with "${repo}"`);
  }
  if (!Array.isArray(p?.keywords) || !p.keywords.includes("webassembly") || !p.keywords.includes("wasm")) {
    problems.push(`keywords must include "webassembly" and "wasm"`);
  }
  return problems;
}

test("package.json names the root repository in repository.url, homepage and bugs.url", () => {
  const repo = cargoRepository();
  assert.deepEqual(repositoryProblems(pkg, repo), []);
  assert.equal(pkg.repository.url, `git+${repo}.git`, "repository.url");
  assert.equal(pkg.version, /^version\s*=\s*"([^"]+)"/m.exec(readFileSync(join(root, "Cargo.toml"), "utf8"))?.[1], "version differs from the root Cargo.toml");
});

test("repositoryProblems names repository.url when the URL names ricemath-conv-rust", () => {
  const repo = cargoRepository();
  const bad = structuredClone(pkg);
  bad.repository.url = "git+https://github.com/ricemath/ricemath-conv-rust.git";
  const problems = repositoryProblems(bad, repo);
  assert.ok(problems.some((x) => x.includes("repository.url")), `no problem names repository.url: ${problems}`);
});

test("npm pack tarball installs offline; load() and load(bytes) give the fixture value", async () => {
  const packed = JSON.parse(execFileSync("npm", ["pack", "--json", "--pack-destination", workDir], { cwd: jsDir, env: npmEnv, encoding: "utf8" }));
  const entry = packed[0];
  const listed = entry.files.map((/** @type {{ path: string }} */ f) => f.path).sort();
  assert.ok(listed.includes("conv.wasm"), "the tarball has no conv.wasm");
  const allowed = new Set([...pkg.files, "package.json"]);
  for (const p of listed) assert.ok(allowed.has(p), `file outside the "files" list: ${p}`);
  assert.deepEqual(listed, [...allowed].sort());

  const extracted = join(workDir, "extracted");
  mkdirSync(extracted);
  execFileSync("tar", ["-xzf", join(workDir, entry.filename), "-C", extracted], { encoding: "utf8" });
  for (const p of listed) {
    const text = readFileSync(join(extracted, "package", p), "latin1");
    assert.ok(!text.includes("ricemath-conv-rust"), `the tarball file ${p} names ricemath-conv-rust`);
  }

  const app = join(workDir, "app");
  mkdirSync(app);
  writeFileSync(join(app, "package.json"), JSON.stringify({ name: "app", private: true, type: "module" }));
  execFileSync("npm", ["install", "--offline", "--no-audit", "--no-fund", "--no-package-lock", join(workDir, entry.filename)], { cwd: app, env: npmEnv, encoding: "utf8" });
  const installed = join(app, "node_modules", "@ricemath", "conv");
  assert.ok(existsSync(join(installed, "conv.wasm")));

  const probe = join(app, "probe.mjs");
  writeFileSync(probe, 'export { load } from "@ricemath/conv";\n');
  /** @type {{ load: typeof import("../js/conv.js").load }} */
  const conv = await import(pathToFileURL(probe).href);

  const line = fixtureLine();
  const fromPackage = await conv.load();
  assert.deepEqual(fromPackage.f64.call(line.name, line.args).map(toHex), line.results, `load(): ${line.name}`);
  const fromBytes = await conv.load(readFileSync(join(installed, "conv.wasm")));
  assert.deepEqual(fromBytes.f64.call(line.name, line.args).map(toHex), line.results, `load(bytes): ${line.name}`);
  assert.equal(fromPackage.version, fromBytes.version);
});
