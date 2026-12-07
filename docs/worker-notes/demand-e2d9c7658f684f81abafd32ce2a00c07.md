# demand-e2d9c7658f684f81abafd32ce2a00c07 (CONV-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB)

Plan: make wasm/js an npm package (package.json files/version/publishConfig), load() with no argument reads conv.wasm next to conv.js,
wasm/build-npm.sh builds and copies wasm + licences (git-ignored), README, .github/workflows/npm.yml (OIDC, pinned shas),
and wasm/tests/package.mjs (node --test: npm pack, install offline, load(), fixture value). Why: owner order 2026-12-07.

- read package.json, conv.js, gate.sh, ci.yml; start editing.
- package.mjs passes (3 tests, 8 s); README and npm.yml written; next: replay check, lint checks, commit
- replay.mjs has 19 pre-existing differences at base 91942db (not in gate); left it out of npm.yml with a comment. Running gate.
